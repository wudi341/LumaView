# Roadmap · 路线

## English

The earlier internal 1.0.0 build established a reproducible acceptance baseline. The first public test milestone is **1.0.0-beta.1**. The repository is public. The MIT license covers original project code and assets. See the [security review](docs/SECURITY-REVIEW.md) for the scope of the history audit.

The [earlier internal build](docs/validation/1.0.0-beta.1/a929dcc/README.md) has a known memory regression in some Linux folders. A [subsequent preload change](docs/validation/1.0.0-beta.1/PREFETCH.md) reduced the peak in both local pairs. Recheck long sessions and mixed small and large photos on both native desktop runners before updating the candidate.

The earlier Linux archives are on hold for RUSTSEC-2026-0724. The [zbus 6 retest](docs/validation/1.0.0-beta.1/linux-x86_64/23e9077/README.md) covered the extracted Linux package. Remove the [adapters](platform/linux/README.md) when the released GPUI dependency tree supports the fixed transport directly. Rebuild all three platforms with the delayed recent-file fix and verify history after clearing and restarting.

| Stage | Exit criteria |
| --- | --- |
| Beta candidate | Locked native builds for three desktops, privacy and distribution reviews, bilingual guides, community policies, real package tests and per-file hashes. |
| Public beta | Confirm the tested source, verify the five assets and checksum list, and label the release as a prerelease. |
| Hardware evaluation | Record representative Apple Silicon, Windows x64 and Linux results using the [device checklist](docs/ACCEPTANCE.en.md). Verify startup, switching latency, resource use, high DPI, input, secure installation and original file integrity. |
| Stable | Resolve blocking regressions, review transitive dependencies and platform distribution constraints, then obtain separate stable release approval. |

## 中文里程碑

| 阶段 | 验收重点 |
| --- | --- |
| v0.1.0 · 已验证 Linux 原型 | 原生启动、文件打开、受限异步解码、首图与错误反馈 |
| v0.2.0 · 已验证 Linux 交互 | 目录与文件浏览、键鼠缩放、平移和显示变换 |
| v0.3.0 · 已测 Linux 软件渲染 | 预取、缓存、性能与大目录压力测试 |
| v0.4.0 · 已验证 Linux 设置与日常操作 | 主题、语言、设置、动画和进阶查看功能 |
| v0.5.0 · 三平台私有测试包已生成 | Apple Silicon、Windows 和 Linux 的格式检查、测试、Release 构建和打包已通过 |
| v0.5.1 · 交互回归与窗口诊断 | 损坏文件导航、原生 macOS 菜单、最小化暂停、两侧高清细节、自动化图形检查 |
| v0.5.2 · 缓存与键盘导航 | 基于测量调整预载、欢迎页与设置的键盘焦点、打包后窗口检查 |
| v0.5.3 · 色彩与 Windows 资源 | 常见 RGB ICC 到 sRGB，版本信息、图标和 DPI 资源检查 |
| v0.5.4 · 大图及动画 | 大 PNG 逐行缩小和局部原始像素、APNG 与动画 WebP、缺失文件导航 |
| v0.5.5 · 剪贴板可靠性 | 原生 Wayland 窗口与剪贴板回归、复制时文件变更保护 |
| v0.5.6 · Windows 便携构建 | 静态 C 运行库与 EXE 依赖表检查 |
| v0.5.7 · 高 DPI 与安装验证 | [三平台通过](TESTING.md)，4K 优化、SVG 缓存、冷启动、安装与卸载、系统打开方式 |
| v0.6.0 · 启动与大图 | 启动并行读取，按视口解码，预取交接与性能对照 |
| v0.7.0 · 跨平台验收 | [三平台通过](TESTING.md#v070)，云端原生窗口、键鼠交互、剪贴板和性能取样 |
| v0.8.0 · 文件与窗口 | 同名替换、批量重扫、系统多文件事件与独立窗口 |
| v0.8.1 · 设置与隐私 | 跨进程保存、关闭历史记录与原子写入 |
| v0.9.0 · 持续浏览 | JPEG 流式读取、快速同向预载、超出缓存容量的长相册与跨端测量 |
| v0.9.1 · 文件与资源安全 | 图层与系数开销、拍摄信息和[万图持续浏览](TESTING.md#万图持续浏览) |
| v0.9.2 · 空闲内存与系统事件 | 延迟回收、重新开始浏览、系统选择框及全屏回归 |
| v0.9.3 · 首帧与交互 | 显示比例估计、键盘录入、选择器和慢磁盘恢复 |
| v0.9.4 · 低核心数与系统选择器 | 双核预载、原生 AppKit 取消、X11 与 Wayland 的真实 Portal 回归 |
| v0.9.5 · 高清预览与稳定性 | 高 DPI 连看大图、停止后的像素对照、反复创建与释放窗口 |
| v0.9.6 · 多窗口与资源回收 | 避免无效重绘与重复读取、设置异常恢复、跨端千图连续浏览检查 |
| v1.0.0 · 私有日用验收版 | [三端私有构建通过](docs/validation/1.0.0/f0e4943.md)。新旧版本同机对照、8K 连续浏览、万图实测、安装和原生窗口验证 |

### v1.0.0-beta.1 · 预发布准备

仓库已公开，原创代码与素材采用 MIT。此前的 v1.0.0 是内部验收版本号。首个公开测试版使用 SemVer 预发布标识。发布须核对分发许可、三端原生实测结果与下载校验清单。[历史审计](docs/SECURITY-REVIEW.md)单独记录范围和局限。正式版继续暂缓。

[三端候选构建](docs/validation/1.0.0-beta.1/a929dcc/README.md)在部分 Linux 图库中出现内存回归。[后续预载修正](docs/validation/1.0.0-beta.1/PREFETCH.md)在本地两对万图测试中都降低了峰值。更新候选构建前，仍需分别在 macOS、Windows 原生运行器上复查长时间浏览和大小图混排。

受 RUSTSEC-2026-0724 影响的旧 Linux 包暂停使用。[zbus 6 复测](docs/validation/1.0.0-beta.1/linux-x86_64/23e9077/README.md)已覆盖解压后的 Linux 程序。待 GPUI 正式发布的依赖树直接支持已修复版本后，移除[本地适配](platform/linux/README.md)。三个平台均需重新构建，覆盖延迟保存修复，核查清空及重启后的最近记录。

### 实体设备和分发验收

- 在真实 Mac 和 Windows 设备上完成人工双击、快捷键、系统对话框、剪贴板、安装体验、全屏和高 DPI 多屏切换。系统派发和安装回归已在临时运行器上单独检查。
- 测量硬件加速下的冷启动、帧延时、显存与连续浏览内存变化，覆盖更多相机、色彩配置、异常图像和复杂 SVG。
- 结合[设备清单](docs/ACCEPTANCE.md)与[验收记录](TESTING.md)处理阻断问题。项目源码采用 MIT。正式发布、证书和公证另行决定。

版本号表示开发里程碑。编译、自动测试、虚拟显示器交互、真机验收分别记录，不以打包代替验收。
