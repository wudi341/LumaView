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
