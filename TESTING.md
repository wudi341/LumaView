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
