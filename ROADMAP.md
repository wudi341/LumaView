# Roadmap · 路线

## English

[1.0.0-beta.1](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1) is available for testing. See the [package report](docs/validation/1.0.0-beta.1/8528d7d/README.md) for the exact builds and timings. The earlier 1.0.0 label identifies internal acceptance builds. The MIT license covers original project code and assets.

The [small-image preloading change](docs/validation/1.0.0-beta.1/PREFETCH.md) lowered the peak in two paired Linux runs. The first public beta passed separate 10,000-image checks on macOS and Windows. Development builds of 1.0.0-beta.2 can start a large JPEG earlier in a sequence of small photos. Check both directions, idle memory, cold starts and the final detail after navigation stops.

The [strip reader](docs/validation/1.0.0-beta.2/64de5b3/STRIPS.md) reduced peak memory for the tested 8K RGB TIFF. Check photos from real cameras, tiled TIFFs, high bit depths, ICC profiles, mixed DPI and first launch with an empty shader cache on physical devices. The [device kit](docs/DEVICE-KIT.md) and [record form](docs/DEVICE-REPORT.md) are available for this work.

The [three-host comparison](docs/validation/1.0.0-beta.2/f8a94c9/README.md) completed with matching windows on each host. Keep the regressions visible in future trials, especially consecutive 8K P95 on the Mac, 4K startup on Mac and Windows, and mixed-folder idle memory.

The [next run](docs/validation/1.0.0-beta.2/2e3b820/README.md) passed the 16-bit LZW fixture and both 10,000-image tests. The direction of the 4K startup change reversed on Mac and Windows. Check the remaining memory and long-tail variation on physical hardware. Include real camera TIFFs and multi-display changes.

[Packaging verification](docs/validation/1.0.0-beta.2/33433e5/README.md) now includes identical device-kit hashes across all three hosts, a read-only DMG check and a 2× reverse lap of 10,000 images on Linux. Physical installation and mixed-DPI behavior remain open.

Keep earlier Linux archives that include zbus 5.19.0 out of distribution. The beta uses zbus 6.9.0. Remove the [local adapters](platform/linux/README.md) when the released GPUI graph supports this transport directly.

| Stage | Exit criteria |
| --- | --- |
| Beta candidate | Locked native builds for three desktops, privacy and distribution reviews, bilingual guides, community policies, real package tests and per-file hashes. |
| [Public beta · delivered](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1) | Both workflows passed for the tested revision. Five assets and their checksum file were verified after publication. |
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

### v1.0.0-beta.1 · 已发布公开测试版

[首个公开测试版](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1)已发布，五个下载包与校验清单均已匿名取回核对。[发布报告](docs/validation/1.0.0-beta.1/8528d7d/README.md)记录各端实际构建、性能与限制。早期 v1.0.0 是内部验收版本。正式版仍需实体设备验收与单独授权。

[小图预载修正](docs/validation/1.0.0-beta.1/PREFETCH.md)在两对 Linux 实测中都降低了峰值。首个公开测试版已通过 macOS 和 Windows 各自的万图测试。

### v1.0.0-beta.2 · 开发中

在连续小图中提前预览即将到达的大幅 JPEG。分开验证前进、后退、空闲内存、冷启动和停止翻页后的高清细节。

[条带读取](docs/validation/1.0.0-beta.2/64de5b3/STRIPS.md)已降低受测 8K RGB TIFF 的峰值内存。实体设备需检查真实相机样本、分块 TIFF、高位深、ICC、混合 DPI 和空着色器缓存下的首次启动。可使用[验收图库](docs/DEVICE-KIT.md)与[记录表](docs/DEVICE-REPORT.md)。

[三端同机对照](docs/validation/1.0.0-beta.2/f8a94c9/README.md)已在各自一致的窗口条件下完成。后续复测要跟踪本次回退项，尤其是 Mac 连续 8K 切图 P95、Mac 和 Windows 的 4K 启动，以及混合目录静置内存。

[后续成品](docs/validation/1.0.0-beta.2/2e3b820/README.md)通过 16 位 LZW 样本与两端万图回归。Mac 和 Windows 的 4K 启动变化方向与上轮相反。需在实体设备复核内存和慢样本，覆盖相机 TIFF 与多显示器切换。

[打包复核](docs/validation/1.0.0-beta.2/33433e5/README.md)已确认三端验收图库摘要一致、DMG 只读挂载通过，另在 Linux 以 2× 缩放反向浏览一万张。实体安装和不同 DPI 的多屏切换仍待验收。

请继续停用含 zbus 5.19.0 的旧 Linux 包。测试版使用 zbus 6.9.0。待 GPUI 正式发布的依赖树直接支持已修复版本后，移除[本地适配](platform/linux/README.md)。

### 实体设备和分发验收

- 在真实 Mac 和 Windows 设备上完成人工双击、快捷键、系统对话框、剪贴板、安装体验、全屏和高 DPI 多屏切换。系统派发和安装回归已在临时运行器上单独检查。
- 测量硬件加速下的冷启动、帧延时、显存与连续浏览内存变化，覆盖更多相机、色彩配置、异常图像和复杂 SVG。
- 结合[设备清单](docs/ACCEPTANCE.md)与[验收记录](TESTING.md)处理阻断问题。项目源码采用 MIT。正式发布、证书和公证另行决定。

版本号表示开发里程碑。编译、自动测试、虚拟显示器交互、真机验收分别记录，不以打包代替验收。
