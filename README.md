# LumaView

A lightweight, native cross-platform image viewer built with Rust and GPUI.

本地、离线、只读的桌面图片查看器。v0.9.5 支持命令行、文件和目录选择、拖放、自然排序与循环浏览。读图在后台进行，损坏或超限文件显示错误。可查看 JPEG、PNG、WebP、BMP、GIF、TIFF、ICO、AVIF、HEIC、HEIF 和 SVG，支持 GIF、动画 WebP 与 8 位 APNG 的播放、暂停和逐帧查看。

![LumaView 查看照片与像素信息](docs/screenshots/viewer.png)

[欢迎页、图片对比、右键菜单、设置及截图来源](docs/screenshots/README.md)

[v0.5.7 审查](docs/REVIEW-0.5.7.md) · [启动对照](TESTING.md#v060) · [96 张大图实测](TESTING.md#v090) · [万图持续浏览](TESTING.md#万图持续浏览) · [原生验证方法](TESTING.md#v070)

## v0.5.7 已验收的私有测试包

| 系统 | 下载内容 |
| --- | --- |
| [macOS Apple Silicon](https://github.com/wudi341/LumaView/actions/runs/51994365114/artifacts/17930451396) | 应用 ZIP 和 DMG。挂载后可将应用拖入 Applications，目标 macOS 12.0 起 |
| [Windows x86_64](https://github.com/wudi341/LumaView/actions/runs/51994365114/artifacts/17929288810) | 便携 EXE 与当前用户安装器，均使用静态 VC 运行库的主程序 |
| [Linux x86_64](https://github.com/wudi341/LumaView/actions/runs/51994365114/artifacts/17929839938) | 解压 tar.gz 后运行 bin/lumaview，需要 glibc 2.39 和桌面图形库 |

[构建 fc56557](https://github.com/wudi341/LumaView/actions/runs/51994365114) 已通过，三个平台各 47 项测试。以上链接为该次运行的私有归档，预计于 2027 年 1 月 9 日 UTC 到期。[外层 ZIP 校验值](docs/builds/v0.5.7-SHA256SUMS.txt)使用 GitHub 原始归档名。

[全部构建](https://github.com/wudi341/LumaView/actions/workflows/native.yml) · [平台要求与打包](packaging/README.md) · [验收记录](TESTING.md)

下载需要登录有仓库权限的 GitHub 账号。解压外层 ZIP 后核对随包 SHA-256。测试包没有开发者证书签名或公证。归档过期后可在 Native desktop 工作流中选择通过的较新构建，或使用 Run workflow 重新构建。

## 运行

安装 Rust Stable，使用系统原生编译工具链。macOS 需要 Xcode 与 Metal 编译支持，Windows 需要 MSVC C++ 构建工具和 Windows SDK。Linux 需要可用的 X11 或 Wayland 会话、Vulkan 驱动和系统开发库。Debian / Ubuntu 可先安装以下依赖。

```sh
sudo apt-get install build-essential pkg-config libfontconfig1-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libxcb1-dev libx11-dev libvulkan1
cargo run --locked --release -- "/path/to/photo.jpg"
```

省略路径进入欢迎页。命令行、Finder 打开事件、拖入文件及支持多选的系统选图框每次最多处理 16 个本地路径，每张图使用独立窗口。拖放时第一张在当前窗口打开。对比选图与选择目录使用单选。关联文件的打开方式见[打包说明](packaging/README.md)。用 Ctrl+O 打开、F11 进入全屏、Esc 退出全屏、Ctrl+W 关闭窗口。macOS 以 ⌘ 代替 Ctrl。Linux 文件对话框使用 XDG Desktop Portal，服务异常时依次尝试已安装的 zenity 和 yad。Wayland 桌面若缺少原生剪贴板数据控制协议，复制图片需要系统提供 wl-clipboard。

## 查看操作

| 操作 | 默认键鼠 |
| --- | --- |
| 打开文件 / 目录 | Ctrl+O / Ctrl+Shift+O |
| 换图 / 首尾 | ←、→、空格 / Home、End |
| 缩放 / 平移 | 光标处滚轮、触控板捏合、+ 或 − / 按住左键拖动 |
| 适应窗口 / 原始尺寸 | 0 / O 或 1，双击切换 |
| 顺时针 / 逆时针 | ↑ / ↓ |
| 水平 / 垂直翻转 | F / Ctrl+F |
| 信息 / 重新打开 | I / F5 |
| 暂停或继续动画 / 前后帧 | P / B、N |
| 幻灯片 / 透明棋盘格 | S / G |
| 缩略图条 / 对比 | T / C |
| 复制图像 / 路径 | Ctrl+C / Ctrl+Shift+C |
| 在文件管理器中显示 | Ctrl+E |
| 新窗口 / 最近打开 | Ctrl+N / Ctrl+Shift+R |
| 右键菜单 | Shift+F10，方向键选择，Enter 确认 |
| 设置 | Ctrl+, |

按 C 固定左侧参考帧，右侧自动显示相邻图片。也可以再打开文件作为右图。两边同步缩放和平移，再按 C 退出。按 T 可点选底部的相邻缩略图。

在欢迎页、错误页和设置中，可用 Tab 或 Shift+Tab 切换焦点，用 Enter 或空格确认。移动指针显示工具栏，静置后自动隐藏。右键菜单提供常用操作。设置窗口可更改主题、语言、快捷键、循环浏览、窗口恢复、幻灯片间隔、预载和缓存上限。最近记录只存储在本机，最多 12 条，可一键清空或关闭。多进程保存时会先读取本机最新设置，已关闭的历史记录不会因旧窗口切图而重新写入。macOS 默认保存到 `~/Library/Application Support/LumaView`，Windows 为 `%APPDATA%\LumaView`，Linux 为 `$XDG_CONFIG_HOME/LumaView` 或 `~/.config/LumaView`。

[架构](ARCHITECTURE.md) · [路线](ROADMAP.md) · [验收](TESTING.md) · [变更](CHANGELOG.md)

## 性能和边界

连续快速翻看大 JPEG 时，大窗口会先显示较小的预览，停下后自动补足适应窗口所需的清晰度。直接打开、原始尺寸起始模式和双图对比不采用此优化。详见[高 DPI 连续切换对照](TESTING.md#v095)。

按窗口物理像素生成预览。已有像素不足时，缩放停止后再补充细节。大 JPEG 和非隔行静态 PNG 可按视口读取原始像素，缩放和平移时保留低分辨率预览。大 JPEG 采用流式读取，快速同向浏览时根据可用处理器、图像类型和缓存上限预取前方两张。目录变更使用文件系统通知。新配置默认解码缓存 64 MiB，按所有帧的像素字节计费。暂停浏览约五秒后，保留最近四项并释放超过容量四分之一的较早缓存。恢复切图时仍可使用全部预算。进程另有当前图像、解码器和图形驱动开销。超出安全范围的文件会提示错误。[可复现的 Linux 数据](TESTING.md#下载包实测) · [设备验收清单](docs/ACCEPTANCE.md)

当前单文件上限 256 MiB，原图上限约 1 亿像素，动画上限 2000 帧且帧缓冲合计最多 128 MiB。16 位 APNG 读取静态默认图。HEIC、HEIF 和 AVIF 当前读取静态主图。SVG 支持独立矢量内容与本机字体，禁止脚本、DTD、外部文件和内嵌栅格图像。信息面板按需读取 EXIF 中的拍摄信息和方向。带常见 RGB 矩阵型 ICC 配置的图片会转换到 sRGB。信息面板会标注已转换或未应用的 ICC。取色和复制图像使用显示缓冲。HEIC 和 AVIF 由解码器处理色彩。不同厂商的变体、打印用 CMYK、HDR 和显示器校色仍需单独验证。
