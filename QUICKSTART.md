# LumaView 1.0.0-beta.2

**Development build · 开发测试构建**
[Project / 项目](https://github.com/wudi341/LumaView) · [License / 许可](LICENSE) · [Third parties / 第三方声明](THIRD_PARTY.md)

## English

Verify the SHA-256 for the downloaded file before opening it. Checksums help detect a damaged or mismatched download. They do not establish a signing identity. This beta has not completed physical-device acceptance.

- **macOS on Apple Silicon** targets macOS 12 or later. Drag LumaView from the disk image to Applications, or unzip the application. The bundle uses an ad hoc signature and has no Developer ID or notarization. Keep system security protections enabled.
- **Windows x64** needs Direct3D 11 and system ICU. Extract all files before running `LumaView.exe`, or install for your user. The unsigned installer adds Open With entries and leaves defaults alone. Removing the app keeps your settings.
- **Linux x86-64** needs a graphical session, glibc 2.39 or later, compatible graphics drivers and desktop libraries. Extract the archive and run `./bin/lumaview` inside the extracted folder. The file picker uses a desktop portal or an installed zenity/yad. On some Wayland desktops, copying images requires wl-copy.

Drop a file or folder, or use Ctrl+O. On Mac, use Command in place of Ctrl. Press ← or → to browse, scroll to zoom at the pointer and drag to pan. Double-click toggles fit and actual size. Press I for information, T for thumbnails, C to compare, P for animation playback or Ctrl+, for preferences. The app reads local files without modifying originals. Recent paths stay on this device and can be cleared or disabled. Still AVIF is enabled. The optional HEVC decoder is absent from this package.

Close older versions before upgrading so a delayed save cannot restore cleared paths. Clearing or toggling history stores one local reset time. The app does not save individual photo opening times.

## 简体中文

首次运行前，请核对下载文件的 SHA-256。校验值能帮助发现文件损坏或下载版本不符，不能证明签名者身份。此测试版仍待实体设备验收。

- **macOS Apple Silicon** 面向 macOS 12 及以上。挂载磁盘映像后将 LumaView 拖入“应用程序”，或解压应用 ZIP。应用仅有本地 ad hoc 签名，未经 Developer ID 签名和公证。请保留系统安全保护。
- **Windows x64** 需要 Direct3D 11 和系统 ICU。完整解压后运行 `LumaView.exe`，或使用当前用户安装器。安装器未签名，仅添加“打开方式”，不覆盖默认应用。卸载保留个人设置。
- **Linux x86-64** 需要图形桌面、glibc 2.39 或更新版本、兼容的图形驱动和桌面库。解压后在包内运行 `./bin/lumaview`。文件选择器使用桌面 Portal 或系统已有的 zenity、yad。部分 Wayland 桌面需 wl-copy 才能复制图片。

拖入图片或文件夹，或按 Ctrl+O 打开。Mac 上将 Ctrl 换成 ⌘。按 ← 或 → 浏览，在光标位置滚动缩放，按住左键拖动平移，双击切换适应窗口与原始大小。I 显示信息，T 显示缩略图，C 对比，P 播放或暂停动画，Ctrl+, 打开设置。应用离线读取本地文件，不改写原图。最近路径可在设置中清空或关闭。支持静态 AVIF，此包不含可选的 HEVC 解码器。

升级前请关闭旧版本，避免旧进程延迟写回已清空的路径。清空或切换历史记录时，本机只保留一个重置时间，不保存每张图片的打开时间。
