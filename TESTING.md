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
