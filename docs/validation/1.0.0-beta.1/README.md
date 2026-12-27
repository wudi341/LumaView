# 1.0.0-beta.1 · Package verification / 成品验收

[Source / 源码](https://github.com/wudi341/LumaView/commit/9ebe495b658dbee8a349972027ede16582d37bc4) · [Native CI](https://github.com/wudi341/LumaView/actions/runs/52077520726) · [Build provenance / 构建来源](builds.json) · [SHA-256](SHA256SUMS.txt)

**Private candidate, 2026-12-27.** All three hosted jobs passed. This report describes the five exact files in the manifest. Subsequent builds, even with the same version string, must be verified independently. The public release is on hold. Stable acceptance is pending on physical devices.

**私有候选构建，2026-12-27。** 三端托管任务均通过。下列结果只对应清单中的五个文件。即使版本号相同，重新构建也须单独核验。暂缓公开，正式版仍待实体设备验收。

## Package evidence · 成品检查

- **macOS 15 arm64** · SHA-256 of the downloaded application ZIP and DMG matched. The runner verified the ad hoc signature, mounted the DMG read-only and compared the app executable, metadata, icon, notices and Applications link. Launch Services and real NSOpenPanel modes and cancellation were exercised. A separate instrumented build read back Metal textures before and after rotation.
- **Windows Server 2025 x64** · Portable ZIP and current-user installer verified. All six files matched between the ZIP, installed copy and an independent read of the Inno Setup 6.7 installer with innospect 0.3.0. PE version strings contain the beta suffix and the prerelease flag is set. CI checked the Start menu, 14 Open With entries, Unicode paths, native picker, installed navigation, unchanged defaults and uninstall. The graphics device reported Microsoft Basic Render Driver.
- **Ubuntu 24.04 x86-64** · The tar archive, ELF architecture, executable bit, desktop entry, icon and license payload passed. Under isolated X11 and native Wayland sessions the packaged binary exercised file opening and navigation, clipboard, animation, a second window, menus and error recovery. X11 confirmed JPEG and PNG fine detail at 1×, 1.25×, 1.5×, 1.75× and 2×. No IPv4 or IPv6 socket creation or connection was observed during the traced AVIF render.

All three normal dependency notice files matched the corresponding target graphs generated locally. The three measured executable hashes match the binaries in the staged assets. The optional HEVC decoder and the native window test harness were disabled in each distribution binary. The macOS package used offline Metal shaders.

macOS 以只读方式挂载 DMG，核对应用 ZIP、临时签名、可执行文件、图标、文档和链接。实测 Launch Services 和系统面板模式与取消。Windows 安装前后默认应用不变，验证了开始菜单、14 项打开方式、中文路径、键盘导航及卸载。安装器、便携包和安装目录的六个文件逐一一致。Linux 验证了 X11 和 Wayland，包括剪贴板、多窗口、动画、错误恢复及五档缩放。独立 AVIF 渲染跟踪未发现 IPv4 或 IPv6 套接字活动。

三端许可文本与本地对应目标的依赖图一致，测量所用可执行文件与交付文件中的程序哈希一致。各成品均未启用 HEVC 解码器和原生测试功能。macOS 使用离线 Metal 着色器。

## Recorded timings · 实测计时

Compare within a row and measurement method. The hosted Mac and Windows values measure application entry to the next native frame callback after painting. Normal filesystem and driver caches were retained. This is not physical scanout. The Linux check observes client pixels from process creation on a separate Debian 13 machine using Xvfb, Openbox and llvmpipe. No machine-wide cache was flushed.

macOS 与 Windows 从应用入口计到申请绘制后的下一次原生帧回调，保留文件与驱动缓存。Linux 从创建进程计到可见客户区像素，使用独立 Debian 13 云端机器和软件渲染。不同计时方法不宜直接横向比较，均未测到实体屏幕扫描输出。

| Hosted start / 托管启动 | 1920×1080, n=5 | 3840×2160, n=3 | 8192×5462, n=3 |
| --- | ---: | ---: | ---: |
| [macOS](macos-arm64/startup.json) | 106.3 ms / 73.30 MiB | 103.5 ms / 78.22 MiB | 234.3 ms / 74.19 MiB |
| [Windows](windows-x86_64/startup.json) | 216.4 ms / 51.66 MiB | 214.1 ms / 56.27 MiB | 358.4 ms / 58.78 MiB |

Each cell reports median frame latency and median per-process peak memory. The following galleries each contain 32 photos with a 100 ms dwell. The two hosted platforms use viewer callbacks. On Linux, XTEST sends keys and a reader checks title and visible marker for 96 transitions around 32 photos. The preview can precede full detail.

每格为首帧回调与进程峰值的中位数。下表每组使用 32 张图，每张停留 100 ms。Linux 使用 980×680 窗口、64 MiB 缓存，循环切换 96 次，用标题和可见标记共同确认。首次出现预览和完整细节到达分开验证。

| 8192×5462 JPEG | Median / 中位 | P95 | Peak / 峰值 | Idle / 空闲 |
| --- | ---: | ---: | ---: | ---: |
| [macOS](macos-arm64/gallery.json) | 28.65 ms | 38.11 ms | 176.14 MiB | 176.06 MiB |
| [Windows](windows-x86_64/gallery.json) | 53.22 ms | 144.47 ms | 132.21 MiB | 66.50 MiB |
| [Linux X11](linux-x86_64/browse.json) | 12.50 ms | 35.69 ms | 251.46 MiB | 223.39 MiB |

The hosted tests sample idle memory around five seconds into a pause. Linux waits one second, then another five. Process memory includes work outside the decoded-image cache. The Windows 8K tail remains a follow-up for a real GPU.

托管任务在暂停约五秒后采样，Linux 等待一秒再测五秒。进程占用还包括解码缓存以外的资源。Windows 8K 切换长尾仍需在真实 GPU 上复查。

| 10,000-file natural sort / 万图目录扫描排序 | Median of 11 runs / 11 轮中位 |
| --- | ---: |
| [macOS](macos-arm64/library.json) | 9.99 ms |
| [Windows](windows-x86_64/library.json) | 22.15 ms |
| [Linux](linux-x86_64/scan.json) | 10.07 ms |

Directory enumeration and sorting exclude decoding. The hosted 1,000-image navigation trials used separate albums. Median / P95 was 32.62 / 36.03 ms on macOS, 77.93 / 108.30 ms on Windows. The source files were checked after each run.

扫描和排序不含解码。独立的千图连续浏览中，macOS 的中位数与 P95 为 32.62 / 36.03 ms，Windows 为 77.93 / 108.30 ms。测试后核对了样本文件。

## Linux startup and idle · Linux 启动与空闲

[Cold start data / 启动原始数据](linux-x86_64/cold.json) · [Idle trial 1](linux-x86_64/idle-1.json) · [2](linux-x86_64/idle-2.json) · [3](linux-x86_64/idle-3.json)

For the 1080p input each group used five runs. File-page eviction was limited to temporary copies of the executable and test JPEG, verified with vmtouch. The three groups measured the following medians.

每组 5 次。只对程序和测试 JPEG 的临时副本建议移除文件页，并以 vmtouch 核对驻留页。以下为中位数。

| Initial state / 初始状态 | Window mapped / 窗口映射 | Visible pixels / 首个图像像素 |
| --- | ---: | ---: |
| Cold test files, empty shader cache / 文件页冷，着色器空 | 228.04 ms | 956.00 ms |
| Cold test files, reused shaders / 文件页冷，复用着色器 | 155.73 ms | 191.69 ms |
| Reused test files and shaders / 两者均复用 | 126.08 ms | 163.52 ms |

In three additional sessions, each with 24 transitions through 1080p JPEGs, median RSS was 218.63 MiB before a 15-second idle interval and 167.71 MiB afterwards. Median idle CPU was 0.533% of one logical processor. The separate 8K fit-to-actual-size test had a 136.21 MiB median process peak. The [updated measurement harness](../../../scripts/bench_x11.py) records both idle boundaries. The older field named idle_mib was sampled before waiting.

另做 3 轮各切换 24 张 1080p JPEG 的测试。等待 15 秒前后 RSS 中位数分别为 218.63 与 167.71 MiB，空闲 CPU 中位数占单个逻辑核的 0.533%。独立的大图适应到原始尺寸测试中，8K 进程峰值中位数为 136.21 MiB。新脚本记录空闲起止两次采样，历史脚本同名字段在等待前采集。

## Reproduction and gaps · 复现与边界

Use [the build and test guide](../../../TESTING.md). The Linux results used the downloaded binary and the benchmark scripts at [30f68e7](https://github.com/wudi341/LumaView/commit/30f68e7234090c1cef9eb0d6a5470aad17aa1297). Native test sessions require a disposable desktop. Hardware-backed graphics, multi-display scale changes, touchpad behavior, system accessibility tools, Gatekeeper, SmartScreen, color-managed output and physical installation remain open.

[构建与测试说明](../../../TESTING.md) · [设备验收](../../ACCEPTANCE.md) · [Physical-device checklist](../../ACCEPTANCE.en.md)

Linux 使用下载包，空闲复测使用 30f68e7 中的测量修正。实体 GPU、多屏缩放、触控板、系统辅助功能、Gatekeeper、SmartScreen、显示器色彩及真实安装体验均待验。
