# 构建和验收记录

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

## v0.1.0

云端 Debian 13 x86_64、Rust 1.101.0，开发构建、格式、Clippy 和 2 个单元测试通过。测试覆盖 BGRA 通道顺序与透明度、损坏和未知格式。Xvfb 1440×960、Xfwm4、Mesa llvmpipe 25.0.7 上实际运行了 GPUI 窗口，检查了欢迎页、JPEG 命令行打开、F11/Esc、Ctrl+W、损坏文件错误提示。隔离环境的 XDG Portal 无法读取调用进程信息，已通过 Ctrl+O 和 GTK 后备对话框 yad 实际选择并显示 JPEG。

尚未验证原生门户成功路径、外部拖放、Wayland、硬件 GPU、macOS 和 Windows。未录入性能数字。虚拟显示测试不代表硬件加速性能。

## v0.2.0

- 同一 Linux 云端环境，fmt、Clippy（所有目标，警告视为错误）、13 个默认测试、12 个无桌面测试、release 构建通过。v0.1.0 的 release 构建也已完成。
- 七种格式分别编码后通过实际文件系统读取，比较解码前后原文件字节。验证超限输入、GIF 延时、非 ASCII 名称、自然排序、首尾边界、视口锚点、变换组合和文件 URL。
- 用三张可区分的 PNG/GIF 测试图验证 1、2、10 自然顺序、循环、快速连续 22 次切图后的标题和可见画面。X11 实测顺时针与垂直翻转、滚轮、拖动、双击、信息显示，采样三帧 GIF 的屏幕像素验证播放、暂停、逐帧。键盘操作后从 Thunar 拖入带空格的中文文件名也已成功显示。
- 尚未验证触摸屏、触控板、Finder 关联、Windows 关联、Wayland 和高 DPI 真机。当前静态输出最长边 4096，GIF 限 128 MiB 帧缓冲与 2000 帧。超限会提示失败。

## v0.3.0

22 个默认测试与 20 个无桌面测试通过，fmt、Clippy 和 release 均通过。大图细节测试比较完整解码与局部像素，覆盖旋转和反射。缓存测试验证同一缓冲复用、清晰度提升、文件替换、淘汰和计数溢出。实测在运行中向目录插入、改名和替换图片，序号与像素同步更新。

### 复现

使用独立 X11 虚拟显示器与 EWMH 窗口管理器，24 位色、XTEST、可用 Vulkan 驱动、Python 3 与 python-xlib 0.33。仅在专用测试会话中运行，脚本会发送键盘事件。临时 fixture 使用 Rust 生成的可辨别图案与实际 JPEG 编解码，结果从原生窗口与 Linux 进程读取。

```sh
cargo build --release --locked --bins --examples
python3 scripts/bench_x11.py
```

[原始测量](docs/benchmarks/v0.3.0-linux-x11.json) 来自 Debian 13 x86_64、Rust 1.101、4 核 CPU 配额、16 GiB 容器、Xvfb 1440×960、Xfwm4、Mesa llvmpipe 25.0.7。980×680 窗口。约 1 ms 一次检查像素，包含 X11 读取和调度开销。

| 项目 | 实测 |
| --- | --- |
| 新进程启动到窗口可见，7 次 | 中位 112.3 ms，首次 152.4 ms |
| 新进程到首张 1920×1080 JPEG 中央标记可见，7 次 | 中位 182.7 ms，首次 1092.0 ms |
| 连续切图，24 张 1080p JPEG，每次可见后停留 200 ms | 中位 13.0 ms，P95 31.0 ms |
| 浏览完 24 张后静置 5 秒 | RSS 211.46 MiB，CPU 占用 0.6% 单核 |
| 8192×5462 JPEG，单次独立进程 | 首个可见标记 467.2 ms，适应窗口时 VmHWM 159.21 MiB |
| 同一进程切换 1:1，检测到交替像素细线 | 261.6 ms，VmHWM 160.53 MiB |
| 10,000 张有效 JPEG，同级过滤与自然排序，11 次 | 中位 10.12 ms |

每次测试套件使用独立 Mesa 着色器目录，首次为空。未清空主机文件系统页缓存，未量测重启系统后的冷盘启动。窗口可见按 X11 映射状态计算，首图按目标像素计算。VmHWM 指进程生命周期峰值常驻集，软件光栅化占用主存。数据不代表独显、macOS、Windows 或真实摄影图库表现。

## v0.4.0

同一 X11 虚拟环境，25 个默认测试，23 个无桌面测试，fmt、严格 Clippy 和 release 构建通过。测试涵盖设置缺省和范围、损坏配置保护、最近记录、快捷键重复和冲突。

- 实际切换中英、深浅、停用最近记录，检查两窗口即时同步与本地 TOML。把打开改为 Ctrl+K 后成功打开 GTK 后备选择器，重置快捷键可用。
- 文件夹选择器选中万图目录，验证 1/10000、10000/10000、循环返回。检查 380×320 小窗口、悬浮工具栏、右键菜单、最近记录重开、GIF、幻灯片与信息面板。
- X11 外部程序 xclip 回读中文路径和旋转后的 PNG，核对尺寸 360×640 与两个角的颜色。Ctrl+E 打开 Thunar 所在目录。窗口重开后 xwininfo 返回与 TOML 相同的客户区坐标和尺寸。
- XDG Portal 成功路径、Wayland 剪贴板与定位、其他平台的剪贴板和窗口管理仍需单独验证。

## v0.4.1

Linux 28 个默认、26 个无桌面测试，fmt、严格 Clippy 和 release 构建通过。测试读取 [x265 与 AOM 独立编码样本](tests/fixtures/README.md)，核对两个预览尺寸、颜色、格式和原文件内容。X11 窗口中实际切换 HEIC 与 AVIF，另用 release 构建检查项目 SVG 图标的透明度和缩放。自动测试验证 EXIF 方向、SVG 无外部文件访问、错误 XML 与损坏 HEIF。未覆盖所有相机变体、HDR、HEIF 序列或复杂 SVG 效果。

## v0.4.2

29 个默认测试、27 个无桌面测试、fmt、严格 Clippy、Linux release 构建通过。X11 实测按 C 固定左侧，滚轮放大后两栏独立裁剪。点击缩略图使右图切到 GIF，左图保持，验证暂停与退出。再次以 release 打开 10,000 张小 JPEG 的目录，从 5000 连续发送 100 次右方向键，最终标题与选中项为 5100。该次运行进程 VmHWM 128,784 KiB。跳到末尾并点击首个可见缩略图后选中 9988，符合 13 项上限。此项检查只针对 16×16 目录测试样本。

## v0.5.0

云端 Linux 已通过 cargo fmt、严格 Clippy、29 个默认测试、release 程序和示例构建。已运行 desktop-file-validate，校验生成的 SHA-256，在新目录解压 tar.gz，运行内部二进制检查版本并实际打开 AVIF。检查了 PNG 图标、ICO 的 8 档尺寸和 Info.plist 结构。通过 Apple Silicon 依赖树确认 GPUI macOS 启用了 font-kit。跨平台构建记录与系统图形验收分开更新。

[首次三平台构建](https://github.com/wudi341/LumaView/actions/runs/51980560472) 使用提交 f5ccf4e。macOS 15 arm64、Windows Server 2025 x86_64 和 Ubuntu 24.04 x86_64 均通过 fmt、严格 Clippy、29 个默认测试和 Release 构建，已上传私有测试包。macOS 通过架构、plist、ad hoc 签名和磁盘映像验证。Windows 通过 PE 架构检查、版本命令退出码和安装器编译。Linux 通过 Xvfb 窗口像素检查。该轮 macOS 与 Windows 未检查图形窗口。

## v0.5.1

云端 Linux 已通过 fmt、严格 Clippy、31 个默认测试、27 个无桌面测试、Release 构建、actionlint 和隔离 X11 回归。历史条目描述当时的版本，后续实测补充如下。

- 在 Xfwm4 下用鼠标从损坏的首张切到第二张。分别显示 CMYK JPEG、渐进式 JPEG、16 位 PNG 和 TIFF。外部替换左图后仍显示原来的对比帧。两幅 8192×5462 JPEG 原始尺寸对比时，两侧相邻细线的亮度差均约 207。
- 2 倍 X11 缩放下，560×380 逻辑窗口对应 1120×760 物理像素。原始尺寸下 640 像素宽的图像正好覆盖 640 个物理像素。最小化 2.7 秒期间，间隔 2 秒的幻灯片未前进，恢复后继续。手动暂停的 GIF 在恢复后仍暂停。
- 在嵌套 Weston 14 的 Wayland 会话中取消 DISPLAY 后运行，检查换图、缩略图、对比、信息、滚轮和 GIF 暂停逐帧。该环境和 X11 都是虚拟显示器。
- 专用 X11 测试会话中运行下列脚本。检查实际标题与像素、选图稳定性、目录插入删除、连续导航、设置、新建窗口和重启前的记录保存。仅操作临时文件副本。

```sh
cargo build --release --locked --bins --examples
xvfb-run -a -s '-screen 0 1440x960x24 -nolisten tcp' dbus-run-session -- bash scripts/ci-x11.sh
python3 scripts/bench_x11.py --idle 10
```

最后一条需要另一个运行中的专用 X11 桌面，环境与[早期方法](#复现)相同。[本轮原始数据](docs/benchmarks/v0.5.1-linux-x11.json) 来自 Debian 13、Rust 1.101、4 核 CPU 配额、16 GiB、1440×960 Xvfb、Xfwm4、Mesa llvmpipe 25.0.7、980×680 窗口。

| 操作与边界 | 本轮观察 |
| --- | --- |
| 启动新进程至窗口可见，7 次 | 中位 120.5 ms，首次 205.4 ms |
| 至首张 1920×1080 JPEG 目标像素，7 次 | 中位 203.8 ms，首次 1077.3 ms |
| 24 张 1080p JPEG 连续切换，每张可见后停留 200 ms | 中位 20.4 ms，P95 25.1 ms，最大 70.6 ms |
| 浏览后静置 10 秒 | RSS 211.20 MiB，单核 CPU 0.3% |
| 8192×5462 JPEG，独立新进程 | 首个目标像素 427.8 ms，适应窗口 VmHWM 163.85 MiB |
| 同一进程切换到原始尺寸，直到细线可分辨 | 273.8 ms，VmHWM 163.85 MiB |
| 10,000 张 16×16 JPEG 过滤与自然排序，11 次 | 中位 10.82 ms |

首次使用空的 Mesa 着色器缓存，未清空主机页缓存。其余启动保留着色器缓存。未测试重启系统后的冷盘启动和物理显卡性能。数据来自实际生成的编码测试图，文件系统扫描不含解码或创建文件。

`lumaview --check-window IMAGE` 使用临时设置，不写历史记录，成功调用图像绘制并收到下一个系统帧回调后退出。损坏文件已实测非零退出。CI 的 `scripts/probe.py` 要求 HEIC 的实际尺寸和成功标记，macOS 在无 Metal 设备时明确警告并跳过，Windows 运行可捕获输出的调试程序。此检查不证明用户能看到正确颜色。

[三平台回归](https://github.com/wudi341/LumaView/actions/runs/51983665898) 使用提交 79bfc2f。三台运行器均通过 31 个默认测试、严格 Clippy、fmt、Release 和打包。均实际绘制了 64×48 HEIC 并收到下一帧回调。macOS 使用 Release，有 Metal 设备，GPUI 未报告具体型号。Windows 用调试版及 Microsoft Basic Render Driver，Linux 用 Release 和 llvmpipe。Linux 还验证了原生窗口的实际像素与切图操作。

### 待实机验证

- macOS 的 Finder 双击、应用菜单、Gatekeeper、触控板、Retina 多屏、系统对话框、剪贴板与真实 Metal 设备。
- Windows 的资源管理器双击、安装与卸载、系统对话框、剪贴板、跨显示器缩放与真实显卡。
- Linux 的真实 XDG Portal 选图成功路径、Wayland 剪贴板和文件定位。多厂商 HEIC、HDR、ICC 色彩与长时间实际图库使用也需要更多验证。

## v0.5.2

云端 Linux 通过 33 个默认测试和 28 个无桌面测试、fmt、严格 Clippy、Release 构建和 actionlint。新测试覆盖按当前图像大小限制相邻图数量、GIF 累计帧开销、六种栅格格式和 SVG 的预取分配限制。X11 回归覆盖损坏后切图、文件修复、380×320 窗口中键盘选到末项打开设置，随后 Tab 和 Enter 切换主题并核对设置落盘。

### 缓存选择依据

在 v0.5.1 上只改缓存设置，逐次发出方向键，直到标题与中央的红绿交替标记均符合预期。每 60 次记录一次内存。每个目录是 24 个不同的编码测试图各复制 10 份，共 240 个不同路径。1080p 组每次图像可见后停留 55 ms，4K 组为 250 ms。前者使用上文的 Xfwm4 环境，后者使用 3840×2160 Xvfb、Openbox、2 倍缩放和 1960×1360 物理窗口。两组均使用软件渲染。

| 文件与切换次数 | 缓存和原始数据 | 切换中位 | P95 | 进程峰值 | 结束后静置 2 秒 RSS |
| --- | --- | ---: | ---: | ---: | ---: |
| 1080p，1200 次 | [192 MiB](docs/benchmarks/v0.5.1-192mib-soak.json) | 27.0 ms | 44.4 ms | 409.16 MiB | 381.57 MiB |
| 1080p，1200 次 | [64 MiB](docs/benchmarks/v0.5.1-64mib-soak.json) | 26.1 ms | 45.3 ms | 250.60 MiB | 226.73 MiB |
| 4K，120 次 | [192 MiB](docs/benchmarks/v0.5.1-192mib-4k.json) | 38.4 ms | 85.1 ms | 716.76 MiB | 716.76 MiB |
| 4K，120 次 | [64 MiB](docs/benchmarks/v0.5.1-64mib-4k.json) | 38.0 ms | 64.5 ms | 575.03 MiB | 519.21 MiB |

较小预算在两组都能节省常驻内存，故新设置默认 64 MiB。每种配置只跑过一轮，延迟受调度影响。反复回看多张高分辨率图时更大的缓存仍有价值。这些数字不表示应用总内存会限制在解码缓存大小内。

在专用 X11 桌面上复现，输出目录必须尚不存在。最后两条命令对应 4K 组。

```sh
target/release/examples/measure /tmp/lumaview-photos
python3 scripts/soak_x11.py --fixtures /tmp/lumaview-photos --cache-mib 192
python3 scripts/soak_x11.py --fixtures /tmp/lumaview-photos --cache-mib 64
target/release/examples/measure /tmp/lumaview-photos-4k --4k
GPUI_X11_SCALE_FACTOR=2 python3 scripts/soak_x11.py --fixtures /tmp/lumaview-photos-4k --cache-mib 64 --steps 120 --dwell .25
```

### 新默认设置复测

[原始测量](docs/benchmarks/v0.5.2-linux-x11.json)沿用 v0.5.1 的七次进程启动、24 次换图、10 秒空闲、一次大图与 11 次目录扫描方法。进程首次窗口可见 230.0 ms，首次目标像素 1133.7 ms。七次启动中位分别为 128.4 和 198.0 ms。换图中位 18.9 ms，P95 38.0 ms。空闲 RSS 205.07 MiB，CPU 0.5% 单核。8192×5462 JPEG 首个标记 504.3 ms，原始尺寸细节出现 275.4 ms，进程峰值 165.39 MiB。万图扫描中位 9.976 ms。未清空系统页缓存。

[4K / 120 次复测](docs/benchmarks/v0.5.2-64mib-4k.json)的中位为 37.9 ms，P95 为 87.9 ms，峰值为 562.69 MiB。延迟分布随运行波动。

另以 libheif 的公开 [HEIC](https://github.com/strukturag/libheif/blob/master/examples/example.heic) 和 [AVIF](https://github.com/strukturag/libheif/blob/master/examples/example.avif) 文件核对首帧，分别为 1280×854 和 800×533，与 heif-info 的主图尺寸一致。文件未纳入仓库。Git 对象分别为 829384037820e545467a4af49aa6414c2b0f2885 和 c2decefeedd53b204967ec3496f109f1a2115b2c。另见[实际截图和 CC0 图片来源](docs/screenshots/README.md)。

[三平台打包验收](https://github.com/wudi341/LumaView/actions/runs/51986008769) 对应 cb0f3e1。三端各 33 个默认测试通过，校验了产物 SHA-256 并实际运行包内 Release 读取 64×48 HEIC。macOS 从 ZIP 解压应用后检查 ad hoc 签名，并分别通过命令行、Launch Services 打开。后者使用带中文、空格和井号的临时文件名，诊断会话没有传入位置参数。Windows 直接运行便携 EXE，设备为 Microsoft Basic Render Driver。Linux 从 tar.gz 解压后运行窗口像素和键盘测试。系统文件事件已测，未由人在 Finder 双击。Windows 安装器尚未实际安装。

## v0.5.3

云端 Linux 格式、严格 Clippy、36 个默认测试、31 个无桌面测试、Release 和完整 X11 回归通过。Windows 资源脚本另用 MinGW windres 编译并反读，检查组图标编号和版本。Windows 宿主程序和真实显示器的检查需分别记录。

色彩测试使用独立的 Little CMS 2.16 计算参考值。在新目录生成嵌入 Display P3 配置的位图及色卡。

```sh
cargo run --locked --no-default-features --example profile_chart -- /tmp/lumaview-p3 > /tmp/lumaview-patches.txt
transicc -i/tmp/lumaview-p3/p3.icc '-o*sRGB' -t1 -s -q < /tmp/lumaview-patches.txt
cargo test --locked --test color
```

| P3 输入 | Little CMS 输出 | PNG 的 X11 窗口像素与 xclip 回读 |
| --- | --- | --- |
| 192, 94, 40 | 206, 87, 13 | 207, 87, 13 |
| 56, 200, 134 | 0, 203, 128 | 0, 203, 128 |
| 57, 73, 200 | 53, 74, 208 | 53, 74, 208 |
| 128, 128, 128 | 128, 128, 128 | 128, 128, 128 |

PNG、TIFF 和 WebP 自动测试的每通道允许差值为 2，同时检查原 alpha、64 KiB 边界和原文件字节。JPEG 对比同一位置的降采样、完整和局部缓冲。损坏和超过 1 MiB 的 ICC 跳过转换。未验证印刷 CMYK 管理、显示器配置、HDR 或所有相机配置。
