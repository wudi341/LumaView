# Desktop packages · 桌面测试包

[English](#build-locally) · [简体中文](#构建测试包) · [Quick start / 快速指南](../QUICKSTART.md) · [Notices / 许可](../THIRD_PARTY.md)

## Build locally

Use a fresh checkout, Python 3.9 or later, Rust Stable and the SDK for the host. Run the following from the repository root. On Windows use `python` instead of `python3`. The scripts only write local files.

```sh
cargo build --release --locked --bins --examples
python3 scripts/notices.py target/THIRD-PARTY-NOTICES.txt
python3 -m unittest discover -s scripts
```

| Host | Packaging command | Output in dist |
| --- | --- | --- |
| Apple Silicon | `bash scripts/package-macos.sh` | Application ZIP, DMG and checksums |
| Windows x64 | `pwsh -File scripts/package-windows.ps1` | Portable ZIP, installer, extracted files and checksums |
| Linux x86-64 | `bash scripts/package-linux.sh` | tar.gz with executable, desktop entry, icon, guide, licenses and checksum |

- On macOS, install Xcode. If the Metal compiler isn't available, pass `--features runtime-shaders` to both the Cargo build and the notice generator. The application is signed ad hoc after removing local symbols. CI verifies the signature, mounts the DMG read-only and checks its contents against the ZIP.
- The macOS script stages the app ZIP, DMG and checksums before moving them to `dist`. When `hdiutil verify` reports only `Resource temporarily unavailable`, it retries after 1, 2 and 4 seconds. A changed image, checksum error, timeout or persistent failure stops packaging. The subsequent read-only mount and file comparisons still run in CI.
- On Windows, use MSVC, the Windows SDK with rc.exe and fxc.exe, and Inno Setup 6. The package script inspects PE metadata and imported libraries. The installer registers Open With for the current user. CI uses a disposable desktop to check installation, file associations and removal.
- On Linux, install binutils, GNU tar, gzip, desktop-file-utils and [the build prerequisites](../README.md#build-from-source). Only the copy in the staging directory is stripped. CI runs the extracted binary on isolated X11 and Wayland sessions.

Linux archives use sorted names, numeric ownership, normalized modes and a common modification time. Set `SOURCE_DATE_EPOCH` to a non-negative Unix timestamp to choose it. The default is zero. gzip omits its source name and timestamp. Repacking identical payloads with the same tools and options should produce identical archive bytes. This does not guarantee that separate compilers, SDKs or independent builds produce the same executable.

The default package excludes the optional HEVC decoder and the native test harness. `scripts/check_build.py` checks the real executable and required notices before packaging. Never publish the contents of an existing dist folder wholesale. Only the named application archives and Windows installer are distribution units. Keep the portable Windows ZIP intact.

## Verify downloads

Compare the checksum of the exact file you downloaded with the same filename in the trusted `SHA256SUMS.txt`. The following commands read files without executing the software. For the other macOS or Windows format substitute its exact filename.

```sh
# macOS
shasum -a 256 LumaView-1.0.0-beta.1-macos-arm64.dmg
# Linux
sha256sum LumaView-1.0.0-beta.1-linux-x86_64.tar.gz
```

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\LumaView-1.0.0-beta.1-windows-x86_64-portable.zip
```

Actions adds an outer ZIP with its own GitHub artifact digest. Verify that wrapper first, then extract it and verify the inner files. Check the workflow commit as well. A matching hash detects a changed file, but cannot prove who produced it. Never disable platform protections to run a test build.

## 构建测试包

仓库中的打包脚本只在对应平台执行，不上传到发布服务。按照以下顺序生成本机产物。首次构建从 Cargo.lock 获取依赖。需要 Rust Stable、平台 SDK 和 Python 3.9 以上。在 macOS 使用 runtime-shaders 时也要将相同的 --features runtime-shaders 传给 notices.py。Windows 使用 MSVC 与 Windows SDK 的 rc.exe、fxc.exe 以及 Inno Setup 6。macOS 需要 Xcode，缺少 Metal 离线编译器时各 Cargo 命令可加 `--features runtime-shaders`。

```sh
cargo build --release --locked --bins --examples
python3 scripts/notices.py target/THIRD-PARTY-NOTICES.txt
```

| 平台 | 运行命令 | dist 内容 |
| --- | --- | --- |
| macOS arm64 | `bash scripts/package-macos.sh` | 应用包 ZIP、DMG、SHA-256 |
| Windows x86_64 | `pwsh -File scripts/package-windows.ps1` | 含声明的便携 ZIP、当前用户安装器、第三方声明、SHA-256 |
| Linux x86_64 | `bash scripts/package-linux.sh` | 含 bin 与 share 的 tar.gz、SHA-256 |

- macOS 构建面向 Apple Silicon，声明最低系统版本 12.0，CI 使用 macOS 15。macOS 使用本地 ad hoc 签名满足 Apple Silicon 加载要求。没有开发者证书、签名身份或公证。Finder 可通过“打开方式”选择应用。系统安全策略可能阻止首次运行。
- macOS 在临时目录生成应用 ZIP、DMG 和校验文件，验证成功后再移入 `dist`。仅当 `hdiutil verify` 的失败原因为资源暂时不可用时，依次等待 1、2、4 秒重试。镜像内容变化、校验错误、超时或重试耗尽都会中止。CI 仍会以只读方式挂载 DMG 并逐文件对照。
- Windows 目标为 x86_64，需系统 ICU、Direct3D 11 与系统窗口组件。构建时使用项目内的 MSVC 静态 C 运行库设置，打包通过 vswhere 和 dumpbin 检查导入表。Windows 测试可执行文件和安装器未签名。文件属性中的版本号来自 Cargo.toml。GPUI 窗口使用多尺寸图标组 1 和 PerMonitorV2 清单。安装器只向当前用户注册“打开方式”，不覆盖默认应用，不自动启动。卸载不删除个人设置。
- Linux 测试包在 Ubuntu 24.04 x86_64 构建，已观察到 GLIBC_2.39 符号依赖。运行时需要 libxkbcommon、libxkbcommon-x11、libxcb、图形驱动和桌面会话。较旧系统可从源码编译。解压后运行 `bin/lumaview`。将 bin 放入 PATH，按所在桌面的 XDG 规范安装 share 可用于文件关联。必须提供兼容的系统动态库和图形驱动。Linux 文件对话框后备程序 zenity、yad 及 Wayland 图片复制后备程序 wl-copy 使用用户系统已有的命令，不在压缩包内。
- 图标全部从 assets/lumaview.svg 通过 `cargo run --locked --example icons -- target/icons` 生成。仓库跟踪其中的 192 像素 PNG 和 Windows 多尺寸 ICO，macOS 在构建机生成 ICNS。
- `notices.py` 遍历本平台正常依赖，合并随包许可文本与 notices/index.json 中可核实的上游开源声明。旧版 objc2 系列按各自 crates.io 对应提交的 LICENSE.txt 收录。pathfinder_geometry 使用随包的源文件版权行及 MIT 条款。seahash 4.1.0 在 crates.io 上声明 MIT，未附单独的许可证。版权和条款取自 [Debian 同版本包](https://sources.debian.org/src/rust-seahash/4.1.0-1/debian/copyright/) 中的通用文件部分。已核对 Debian 的 librust-seahash-dev 4.1.0-1+b2 amd64 与 Cargo 包的 src 目录完全一致，前者 SHA-256 为 `84d7a84a4802198d9bf7336280feb1863c78adff1d1983fa2b11d3dff52b3bcd`。缺少必要许可时脚本停止。原创部分采用 [MIT](../LICENSE)，详见[第三方许可审查](../THIRD_PARTY.md)。默认测试包不含可选的 HEVC 解码器。

## 校验下载文件

Linux 打包使用 GNU tar 和 gzip。成员名称排序，统一归属信息和权限，修改时间由非负整数 `SOURCE_DATE_EPOCH` 指定，默认取零。gzip 不写入源文件名和时间戳。相同文件、工具和选项重复打包时应得到相同的归档字节。不同编译器、SDK 或独立编译产生的程序仍需另行核验。

macOS 打包时在签名前用 Xcode strip -x 移除副本中的局部符号。Linux 通过 binutils strip --strip-unneeded 精简归档内的程序。两者都保留 target/release 中的原始构建供本地诊断。Windows 检查静态 C 运行库、清单和多尺寸图标。便携版连同声明文件一起分发。打包前会直接检查程序的 --build-info，不接受包含 HEVC 解码器或 native-session 的分发构建。

从发布页直接下载单个文件时，使用[上方命令](#verify-downloads)计算 SHA-256，与可信校验表中同名文件逐字核对。通过 Actions 下载时，先验证 GitHub 外层 ZIP 的散列，再解压。macOS 在解压目录中运行 `shasum -a 256 -c *.sha256`。Linux 运行 `sha256sum -c *.sha256`。Windows 可用 PowerShell 校验便携 ZIP、程序、安装器和声明文件。

```powershell
foreach ($line in Get-Content -LiteralPath .\SHA256SUMS.txt) {
    $expected, $file = $line -split '\s+', 2
    if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $expected) {
        throw "Checksum mismatch for $file"
    }
    Write-Output "OK $file"
}
```

随包哈希可检查文件是否损坏。下载来源和 Actions 运行所用的提交也要核对。没有额外的签名服务。

## 安装包自动验证

在完成 Release 程序及示例构建后，使用 `python3 scripts/probe.py --binary 路径 --formats` 验证成品。脚本直接运行传入的二进制，检查绘制后的帧回调、应有的原图尺寸和损坏文件失败路径，临时素材由本平台的 measure 生成。需要图形会话。Mac 还会调用 Launch Services。Windows 请使用 python。

Native desktop 在临时托管环境中运行。macOS 只读挂载 DMG，校验装载后的签名、Applications 链接及应用内的程序、资源和第三方声明是否与 ZIP 内容相同。Windows 安装回归脚本限制在 GitHub 托管的临时 Windows 运行器上，若有既存的 LumaView 注册信息则停止。它使用含空格的新目录安装，比较程序与声明，检查开始菜单和打开方式，在已安装的程序中绘制 AVIF，另由 Windows Shell 显式选择 LumaView.Image 打开带中文、空格与井号的路径，核对进程及窗口标题后卸载，核对注册项及原默认处理器。Linux 使用专用的 X11 和 Wayland 会话运行解压文件，并在有 strace 时观察本地 AVIF 打开过程中的网络套接字。

验收结果见[版本记录](../TESTING.md)。桌面安全策略、实际显示器、输入设备和系统集成仍按[设备清单](../docs/ACCEPTANCE.md)分开记录。
