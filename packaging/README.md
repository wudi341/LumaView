# 私有测试构建

仓库中的打包脚本只在对应平台执行，不上传到发布服务。按照以下顺序生成本机产物。首次构建从 Cargo.lock 获取依赖。需要 Rust Stable、平台 SDK 和 Python 3.9 以上。Windows 使用 MSVC 与 Windows SDK 的 rc.exe、fxc.exe 以及 Inno Setup 6。macOS 需要 Xcode，缺少 Metal 离线编译器时各 Cargo 命令可加 `--features runtime-shaders`。

```sh
cargo build --release --locked --bins --examples
python3 scripts/notices.py target/THIRD-PARTY-NOTICES.txt
```

| 平台 | 运行命令 | dist 内容 |
| --- | --- | --- |
| macOS arm64 | `bash scripts/package-macos.sh` | 应用包 ZIP、DMG、SHA-256 |
| Windows x86_64 | `pwsh -File scripts/package-windows.ps1` | 便携 EXE、当前用户安装器、第三方声明、SHA-256 |
| Linux x86_64 | `bash scripts/package-linux.sh` | 含 bin 与 share 的 tar.gz、SHA-256 |

- macOS 构建面向 Apple Silicon，声明最低系统版本 12.0，CI 使用 macOS 15。macOS 使用本地 ad hoc 签名满足 Apple Silicon 加载要求。没有开发者证书、签名身份或公证。Finder 可通过“打开方式”选择应用。系统安全策略可能阻止首次运行。
- Windows 目标为 x86_64，需系统 ICU、Direct3D 11 与系统窗口组件。构建时使用项目内的 MSVC 静态 C 运行库设置，打包通过 vswhere 和 dumpbin 检查导入表。Windows 测试可执行文件和安装器未签名。文件属性中的版本号来自 Cargo.toml。GPUI 窗口使用多尺寸图标组 1 和 PerMonitorV2 清单。安装器只向当前用户注册“打开方式”，不覆盖默认应用，不自动启动。卸载不删除个人设置。
- Linux 测试包在 Ubuntu 24.04 x86_64 构建，已观察到 GLIBC_2.39 符号依赖。运行时需要 libxkbcommon、libxkbcommon-x11、libxcb、图形驱动和桌面会话。较旧系统可从源码编译。解压后运行 `bin/lumaview`。将 bin 放入 PATH，按所在桌面的 XDG 规范安装 share 可用于文件关联。必须提供兼容的系统动态库和图形驱动。Linux 文件对话框后备程序 zenity、yad 及 Wayland 图片复制后备程序 wl-copy 使用用户系统已有的命令，不在压缩包内。
- 图标全部从 assets/lumaview.svg 通过 `cargo run --locked --example icons -- target/icons` 生成。仓库跟踪其中的 192 像素 PNG 和 Windows 多尺寸 ICO，macOS 在构建机生成 ICNS。
- `notices.py` 遍历本平台正常依赖，合并随包许可文本与 notices/index.json 中可核实的上游开源声明。旧版 objc2 系列按各自 crates.io 对应提交的 LICENSE.txt 收录。pathfinder_geometry 使用随包的源文件版权行及 MIT 条款。seahash 4.1.0 只有清单作者与 SPDX MIT 条款，其上游原始声明仍需复核。脚本会列出需复核的条目。公开分发前仍需完整许可审查，包括 HEVC 专利及 Apple SDK 相关条款。没有为本项目选择公开许可。

## 校验下载文件

先解压 GitHub 提供的外层 ZIP。macOS 在解压目录中运行 `shasum -a 256 -c *.sha256`。Linux 运行 `sha256sum -c *.sha256`。Windows 可用 PowerShell 校验便携程序与安装器。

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
