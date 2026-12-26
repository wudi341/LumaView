$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath (Join-Path $PSScriptRoot '..')
$Version = ((Get-Content -LiteralPath 'Cargo.toml' | Select-String '^version = "([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value)
if (-not $Version) { throw 'Missing package version' }
$Output = New-Item -ItemType Directory -Path 'dist' -Force
$Exe = Join-Path $Output.FullName 'LumaView.exe'
Copy-Item -LiteralPath 'target/release/lumaview.exe' -Destination $Exe
Copy-Item -LiteralPath 'target/THIRD-PARTY-NOTICES.txt' -Destination $Output.FullName
$Stream = [System.IO.File]::OpenRead($Exe)
try {
    $Reader = [System.IO.BinaryReader]::new($Stream)
    $Stream.Position = 0x3c
    $Header = $Reader.ReadInt32()
    $Stream.Position = $Header
    if ($Reader.ReadUInt32() -ne 0x4550 -or $Reader.ReadUInt16() -ne 0x8664) {
        throw 'Expected a PE x86_64 binary'
    }
} finally {
    $Stream.Dispose()
}
$Info = [System.Diagnostics.FileVersionInfo]::GetVersionInfo($Exe)
if ($Info.ProductName -ne 'LumaView' -or $Info.ProductVersion -ne $Version -or $Info.FileVersion -ne $Version) {
    throw "Incorrect PE version metadata in $Exe"
}
Write-Output "Verified $($Info.ProductName) version $($Info.ProductVersion) in the PE resources."
# Check the actual executable. Environment flags can override Cargo's
# project setting, even if the same source compiled statically elsewhere.
$VSWhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$Dumpbin = & $VSWhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -find 'VC\Tools\MSVC\*\bin\Hostx64\x64\dumpbin.exe' | Select-Object -First 1
if (-not $Dumpbin) { throw 'MSVC dumpbin.exe not found' }
$Dependencies = & $Dumpbin /nologo /dependents $Exe
if ($LASTEXITCODE -ne 0) { throw 'Could not inspect executable dependencies' }
$Dependencies | Write-Output
if ($Dependencies -match '(?i)^\s*(vcruntime|msvcp|concrt)\d+[^\s]*\.dll\s*$') {
    throw 'The portable executable depends on an external Visual C++ runtime'
}
Write-Output 'Verified no external Visual C++ runtime dependency.'
$Check = Start-Process -FilePath $Exe -ArgumentList '--version' -Wait -PassThru
if ($Check.ExitCode -ne 0) { throw 'Version smoke test failed' }
$Compiler = Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'
if (-not (Test-Path -LiteralPath $Compiler)) {
    $Compiler = (Get-Command 'ISCC.exe' -ErrorAction Stop).Source
}
& $Compiler "/DAppVersion=$Version" "/O$($Output.FullName)" 'packaging\windows\setup.iss'
if ($LASTEXITCODE -ne 0) { throw 'Installer compilation failed' }
$Installer = Join-Path $Output.FullName "LumaView-$Version-windows-x86_64-setup.exe"
if (-not (Test-Path -LiteralPath $Installer)) { throw 'Installer missing' }
Get-FileHash -Algorithm SHA256 -LiteralPath $Exe, $Installer | ForEach-Object {
    "$($_.Hash.ToLowerInvariant())  $(Split-Path $_.Path -Leaf)"
} | Set-Content -Encoding ascii -LiteralPath (Join-Path $Output.FullName 'SHA256SUMS.txt')
