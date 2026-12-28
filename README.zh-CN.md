# LumaView

[English](README.md) · 简体中文 · [贡献指南](CONTRIBUTING.md) · [安全政策](SECURITY.md) · [下载 v1.0.0-beta.1](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1)

**LumaView 是一款用 Rust 和 GPUI 开发的轻量原生图片查看器。**

本地、离线、只读的桌面图片查看器。v1.0.0-beta.1 支持命令行、文件和目录选择、拖放、自然排序与循环浏览。读图在后台进行，损坏或超限文件显示错误。可查看 JPEG（含 .jfif 和 .jpe）、PNG、WebP、BMP、GIF、TIFF、ICO、静态 AVIF 和 SVG，支持 GIF、动画 WebP 与 8 位 APNG 的播放、暂停和逐帧查看。

![LumaView 查看照片与像素信息](docs/screenshots/viewer.png)

[欢迎页、图片对比、右键菜单、设置及截图来源](docs/screenshots/README.md)

[v0.5.7 审查](docs/REVIEW-0.5.7.md) · [v1.0.0 成品实测](docs/validation/1.0.0/f0e4943.md) · [高 DPI 预览](TESTING.md#v095) · [万图持续浏览](TESTING.md#万图持续浏览) · [原生验证方法](TESTING.md#v070)

## 测试版本

`main` 上的新开发构建使用 `1.0.0-beta.2` 版本号，尚未发布。公开测试版可从下方下载，或按[对应的源码标签](https://github.com/wudi341/LumaView/tree/v1.0.0-beta.1)编译。

开发版放大符合[布局要求](ARCHITECTURE.md)的 RGB8、RGB16 TIFF 时，只需读取与细节区域相交的条带或图块。[8K 分块测试](docs/validation/1.0.0-beta.2/2e3b820/TILES.md)覆盖 16 位颜色、平移和 LZW 兼容性修复，另见[三端成品对照](docs/validation/1.0.0-beta.2/2e3b820/README.md)。[TIFF 与 PNG 实测](docs/validation/1.0.0-beta.2/64de5b3/STRIPS.md)记录切图、原始细节、首图时间和内存。大幅 JPEG 的预载与切换见[混合目录实测](docs/validation/1.0.0-beta.2/fe64528/README.md)。

[最新三端成品与 2× 万图反向浏览](docs/validation/1.0.0-beta.2/33433e5/README.md)记录了磁盘镜像、Windows 安装器、跨平台验收图库的校验结果与 Linux 每一步切换耗时。

**[v1.0.0-beta.1](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1) 已开放测试。** 升级前请退出所有旧版窗口。下载后按[校验方法](packaging/README.md#校验下载文件)核对 [SHA256SUMS.txt](https://github.com/wudi341/LumaView/releases/download/v1.0.0-beta.1/SHA256SUMS.txt)。

**请停用包含 zbus 5.19.0 的旧 Linux 测试包。** 该版本受 [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html) 影响。当前 [Linux 桌面服务](platform/linux/README.md) 已统一使用 zbus 6.9.0。

| 平台 | 下载 | 系统与安装 |
| --- | --- | --- |
| macOS Apple Silicon | [DMG](https://github.com/wudi341/LumaView/releases/download/v1.0.0-beta.1/LumaView-1.0.0-beta.1-macos-arm64.dmg) · [应用 ZIP](https://github.com/wudi341/LumaView/releases/download/v1.0.0-beta.1/LumaView-1.0.0-beta.1-macos-arm64.app.zip) | 目标 macOS 12 起。仅有临时签名，未经开发者签名和公证。 |
| Windows x64 | [安装器](https://github.com/wudi341/LumaView/releases/download/v1.0.0-beta.1/LumaView-1.0.0-beta.1-windows-x86_64-setup.exe) · [便携 ZIP](https://github.com/wudi341/LumaView/releases/download/v1.0.0-beta.1/LumaView-1.0.0-beta.1-windows-x86_64-portable.zip) | 需要 Direct3D 11 和系统 ICU。程序与安装器未签名，安装时保留默认打开方式。 |
| Linux x86-64 | [tar.gz](https://github.com/wudi341/LumaView/releases/download/v1.0.0-beta.1/LumaView-1.0.0-beta.1-linux-x86_64.tar.gz) | 需要 glibc 2.39 或更新版本，以及兼容的桌面库和图形驱动。解压后运行 `./bin/lumaview`。 |

[成品校验与实测](docs/validation/1.0.0-beta.1/8528d7d/README.md) · [三端原生构建](https://github.com/wudi341/LumaView/actions/workflows/native.yml) · [安全复核](docs/SECURITY-REVIEW.md)

[Linux 持续浏览实测](docs/validation/1.0.0-beta.1/linux-x86_64/8528d7d/README.md)记录了软件渲染环境下的 30,000 次切换、启动与首图耗时和内存使用。

请按[快速指南](QUICKSTART.md)运行，保留系统安全策略。可选 HEIC 解码需自行核实适用条件并在源码构建时增加 `--features heic`。此前的 v1.0.0 为内部验收版本号，正式版仍需[实体设备验收](docs/ACCEPTANCE.md)。原创部分采用 [MIT](LICENSE)，参见[第三方软件与素材](THIRD_PARTY.md)。

## 从源码构建

安装 Rust Stable，使用系统原生编译工具链。macOS 需要 Xcode 与 Metal 编译支持，Windows 需要 MSVC C++ 构建工具和 Windows SDK。Linux 需要可用的 X11 或 Wayland 会话、Vulkan 驱动和系统开发库。Debian / Ubuntu 可先安装以下依赖。

```sh
sudo apt-get install build-essential pkg-config libfontconfig1-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libxcb1-dev libx11-dev libvulkan1
```

在仓库根目录执行以下命令。macOS 缺少离线 Metal 编译器时，可在 `--` 前添加 `--features runtime-shaders`。

```sh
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

清空或切换历史开关后，配置文件会保留最近一次重置的时间，供其他进程丢弃过期写入。窗口重新获得焦点后，会在后台核对最近记录再显示文件名。各张图片的打开时间仅在内存中处理。升级前请关闭所有旧版本，旧进程可能在清空后重新显示或写入路径。

[社区行为准则](CODE_OF_CONDUCT.md) · [架构](ARCHITECTURE.md) · [路线](ROADMAP.md) · [验收](TESTING.md) · [变更](CHANGELOG.md)

## 性能和边界

以下性能数字来自此前的私有验收构建。在相应平台的同一台测试机上与 v0.5.7 交替运行，8192×5462 JPEG 的首图帧回调中位数从 330 降至 226 ms（macOS），从 420 降至 375 ms（Windows），从 432 降至 229 ms（Linux）。此组保留文件和驱动缓存。

不同尺寸的改善不一致。Windows 4K 扩样复测中，每版 64 次的首图中位数从 207 变为 209 ms，进程峰值中位数从 64.25 降至 56.86 MiB。[4K 固定归档复测](docs/validation/1.0.0/f0e4943.md#4k-扩样复测) · [万图内存曲线](docs/validation/1.0.0/memory-f0e4943.svg) · [实体设备待验项目](docs/validation/1.0.0/f0e4943.md#验收边界)

独立的 Linux 软件渲染测试中，1080p JPEG 和程序临时副本均无驻留页、着色器缓存为空时，首次可见像素从 1148 降至 947 ms。980×680 的窗口以 100 ms 停留时间连续查看 96 张 8K JPEG，切换中位数从 265 降至 20 ms。详见[测量边界、尾延迟和原始数据](docs/validation/1.0.0/f0e4943.md)。

连续快速翻看大 JPEG 时，大窗口会先显示较小的预览，停下后自动补足适应窗口所需的清晰度。暂停后再沿同一方向翻页，会尝试使用已预取的图片。继续慢速单步时恢复常规浏览。直接打开、原始尺寸起始模式和双图对比不采用此优化。详见[高 DPI 连续切换对照](TESTING.md#v095)和[暂停后继续浏览](TESTING.md#暂停后继续翻看-8k-jpeg)。

按窗口物理像素生成预览。已有像素不足时，缩放停止后再补充细节。大 JPEG 和非隔行静态 PNG 可按视口读取原始像素，开发版还支持符合[条带布局要求](ARCHITECTURE.md)的 TIFF，缩放和平移时保留低分辨率预览。大 JPEG 采用流式读取，快速同向浏览时根据可用处理器、图像类型和缓存上限预取前方图片。目录变更使用文件系统通知。新配置默认解码缓存 64 MiB，按所有帧的像素字节计费。暂停浏览约五秒后，保留最近四项并释放超过容量四分之一的较早缓存。恢复切图时仍可使用全部预算。进程另有当前图像、解码器和图形驱动开销。超出安全范围的文件会提示错误。[可复现的性能数据](TESTING.md#v100) · [设备验收清单](docs/ACCEPTANCE.md)

当前单文件上限 256 MiB，原图上限约 1 亿像素，动画上限 2000 帧且帧缓冲合计最多 128 MiB。16 位 APNG 读取静态默认图。AVIF 和可选的 HEIC、HEIF 当前读取静态主图。SVG 支持独立矢量内容与本机字体，禁止脚本、DTD、外部文件和内嵌栅格图像。信息面板按需读取 EXIF 中的拍摄信息和方向。带常见 RGB 矩阵型 ICC 配置的图片会转换到 sRGB。信息面板会标注已转换或未应用的 ICC。取色和复制图像使用显示缓冲。AVIF 和可选 HEIC 由解码器处理色彩。不同厂商的变体、打印用 CMYK、HDR 和显示器校色仍需单独验证。


## 参与项目

欢迎使用中文或英文提交问题与改进。请先阅读[贡献指南](CONTRIBUTING.md)、[行为准则](CODE_OF_CONDUCT.md)和[安全政策](SECURITY.md)。报告问题时请使用可再分发的最小样本，删除私人路径、照片和拍摄位置。查看[预发布审查](docs/SECURITY-REVIEW.md)和[设备记录表](docs/DEVICE-REPORT.md)。

LumaView 的交互理念参考 [qView](https://github.com/jurplel/qView)。代码、图标和界面独立实现。原有组件各自保留其许可证。
