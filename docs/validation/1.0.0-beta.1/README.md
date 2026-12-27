# 1.0.0-beta.1 · Package verification / 成品验收

**[Public beta · 公开测试版 8528d7d](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1)** · [Package tests / 成品实测](8528d7d/README.md) · [Checksums / 校验清单](8528d7d/SHA256SUMS.txt)

**Earlier zbus 5 Linux packages are archived. Do not use or redistribute them. / 含 zbus 5 的旧 Linux 包仅存档，请勿使用或分发。** [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html)

[8528d7d · Local Linux build · 30,000 steps and 90 launches on Linux / Linux 本地构建三万次切图与 90 次启动](linux-x86_64/8528d7d/README.md) · [Cross compilation and Wine results / 交叉编译及 Wine 实测](cross-compile/8528d7d/README.md)

[Historical measurements for a929dcc / a929dcc 历史数据](a929dcc/README.md) · [Archived checksums / 历史校验表](a929dcc/SHA256SUMS.txt)

[Earlier build 5358352 / 上次构建](5358352/README.md) · [Mixed JPEG measurements / 混合图库对照](MIXED.md) · [Linux memory / Linux 内存复测](MEMORY-RECHECK.md)

Later source checks / 后续源码验证 · [Small-image preloading / 小图预载](PREFETCH.md) · [Windows and macOS / 两端交叉检查](CROSS-CHECKS.md) · [Linux zbus 6 measurements / Linux 依赖更新后实测](linux-x86_64/23e9077/README.md)

[Linux recent-file tests, first image timing and ThinLTO comparison / Linux 最近记录、首图与链接优化对照](linux-x86_64/5dd0700/README.md)

Several private builds use the same beta filename. Check the revision and use its own manifest. The earlier trials below retain their original hashes and timing boundaries.

多个私有测试构建使用相同的文件名。请确认提交后选用对应的校验表。下方各轮记录保留原始校验值与计时条件。

## First private build · 首次私有构建

[Source / 源码](https://github.com/wudi341/LumaView/commit/9ebe495b658dbee8a349972027ede16582d37bc4) · [Native CI](https://github.com/wudi341/LumaView/actions/runs/52077520726) · [Build provenance / 构建来源](builds.json) · [SHA-256](SHA256SUMS.txt)

**Private candidate, 2026-12-27.** All three hosted jobs passed. This report describes the five exact files in the manifest. Subsequent builds, even with the same version string, must be verified independently. The public release is on hold. Stable acceptance is pending on physical devices.

**私有候选构建，2026-12-27。** 三端托管任务均通过。下列结果只对应清单中的五个文件。即使版本号相同，重新构建也须单独核验。暂缓公开，正式版仍待实体设备验收。

Subsequent measurements include [JPEG navigation, 120 launch controls and 4K PNG reads](NAVIGATION.md) and [memory during 10,000 image changes](LIFETIME.md). Each report identifies the tested binaries.

后续独立对照包括 [JPEG 切换、120 次启动与 4K PNG 读取](NAVIGATION.md)及[万图浏览内存分析](LIFETIME.md)。各报告分别记录程序散列。

## Package evidence · 成品检查

- **macOS 15 arm64** · SHA-256 of the downloaded application ZIP and DMG matched. The runner verified the ad hoc signature, mounted the DMG read-only and compared the app executable, metadata, icon, notices and Applications link. Launch Services and real NSOpenPanel modes and cancellation were exercised. A separate instrumented build read back Metal textures before and after rotation.
- **Windows Server 2025 x64** · Portable ZIP and current-user installer verified. All six files matched between the ZIP, installed copy and an independent read of the Inno Setup 6.7 installer with innospect 0.3.0. PE version strings contain the beta suffix and the prerelease flag is set. CI checked the Start menu, 14 Open With entries, Unicode paths, native picker, installed navigation, unchanged defaults and uninstall. The graphics device reported Microsoft Basic Render Driver.
- **Ubuntu 24.04 x86-64** · The tar archive, ELF architecture, executable bit, desktop entry, icon and license payload passed. Under isolated X11 and native Wayland sessions the packaged binary exercised file opening and navigation, clipboard, animation, a second window, menus and error recovery. X11 confirmed JPEG and PNG fine detail at 1×, 1.25×, 1.5×, 1.75× and 2×. No IPv4 or IPv6 socket creation or connection was observed during the traced AVIF render.

All three normal dependency notice files matched the corresponding target graphs generated locally. The three measured executable hashes match the binaries in the staged assets. The optional HEVC decoder and the native window test harness were disabled in each distribution binary. The macOS package used offline Metal shaders.

macOS 以只读方式挂载 DMG，核对应用 ZIP、临时签名、可执行文件、图标、文档和链接。实测 Launch Services 和系统面板模式与取消。Windows 安装前后默认应用不变，验证了开始菜单、14 项打开方式、中文路径、键盘导航及卸载。安装器、便携包和安装目录的六个文件逐一一致。Linux 验证了 X11 和 Wayland，包括剪贴板、多窗口、动画、错误恢复及五档缩放。独立 AVIF 渲染跟踪未发现 IPv4 或 IPv6 套接字活动。

三端许可文本与本地对应目标的依赖图一致，测量所用可执行文件与交付文件中的程序哈希一致。各成品均未启用 HEVC 解码器和原生测试功能。macOS 使用离线 Metal 着色器。

## License inventory · 许可明细

[Current inventory](dependencies.csv) · [Pre-migration inventory](https://github.com/wudi341/LumaView/blob/731cd1bfb03bc698b92b0d2c2e776b69f219404a/docs/validation/1.0.0-beta.1/dependencies.csv) · [Generator](inventory.py) · [Distribution terms](../../../THIRD_PARTY.md)

The current inventory follows the [Linux desktop migration](../../../platform/linux/README.md). It covers 701 registry packages and two local adapters. The three columns follow normal edges reported by target-filtered `cargo metadata`, matching the conservative notice generator. Of 575 distinct versions, 285 occur on all three platforms and 45 use a versioned supplemental notice. The three lists matched regenerated notices by name and version. macOS and Windows retained their previous sets. Use the pre-migration inventory for the earlier archives.

当前明细对应 Linux 桌面依赖更新后的 701 个注册表包和两个本地适配包。平台列沿目标平台过滤后的 `cargo metadata` 常规依赖关系生成，范围与随包声明相同。三端去重共 575 个包版本，其中 285 个为三端共有，45 个使用按版本登记的补充声明。按名称和版本与三端重新生成的声明逐项核对。macOS 和 Windows 的包集合保持不变。早期归档请核对上方迁移前的清单。

For registry packages, `source_sha256` is the Cargo.lock archive digest. Local package digests cover all files in the listed directory, sorted by relative POSIX path. For each file, append the UTF-8 path, a NUL and the 32 raw bytes of its SHA-256 to the outer SHA-256 input. Reproduce with an LF checkout on Linux. This inventory includes build tools, developer utilities, optional features and other targets.

注册表包的首列为锁定的归档散列。本地包覆盖其目录下的全部文件，按相对 POSIX 路径排序。逐个将 UTF-8 路径、一个零字节及文件的 32 字节 SHA-256 结果送入外层 SHA-256。请在 Linux 上用 LF 换行符复现。锁文件还覆盖构建工具、开发辅助、可选功能和其他目标。

The generator separately checks `cargo tree --locked --target TARGET --edges normal` with the application's default features. Cargo can report additional packages in metadata, including optional dependencies. For example, the default tree does not contain the ravif encoder, rav1e or paste. The notice inventory keeps their declarations. Both graph views can include compile-time macros. Neither measures which functions survive linking.

生成脚本还按默认功能独立检查各目标的 `cargo tree --edges normal`。元数据可包含额外的可选依赖，例如默认常规依赖树中没有 ravif 编码器、rav1e 或 paste，但声明清单仍保留其条款。两种统计均可能包含编译时的过程宏，不能据此判断最终二进制中保留了哪些函数。

| Target · 平台 | Default tree · 默认常规树 | Notices · 声明 | Missing · 漏项 |
| --- | ---: | ---: | ---: |
| Apple Silicon | 293 | 337 | 0 |
| Windows x86-64 | 277 | 335 | 0 |
| Linux x86-64 | 446 | 489 | 0 |
| Distinct versions · 三端去重 | 507 | 575 | 0 |

Rust 1.101.0 on Linux reproduced all three target trees. The macOS runtime shader option produced the same tree. The script stops if the tree contains an entry missing from the notice inventory or if the alternate shader configuration changes that tree. A negative control removed GPUI 0.3.0 from the in-memory macOS inventory and the check correctly failed. The complete inventory regenerated the original CSV byte for byte.

使用 Linux 上的 Rust 1.101.0 按目标分别解析。macOS 启用运行时着色器后得到相同的常规依赖树。出现声明漏项或备用着色器配置改变依赖树时，脚本停止并报错。负向验证只在内存中从 macOS 清单去掉 GPUI 0.3.0，检查按预期失败。完整清单重新生成的 CSV 与原文件逐字节一致。

Reproduce at the repository root with Python 3.11 or later. This reporting script uses Python's built-in TOML reader. It does not change the binary build requirements.

在仓库根目录用 Python 3.11 或更高版本执行以下命令可重新生成清单。报告脚本需要内置 TOML 读取器，程序本身的构建要求不变。

```sh
mkdir -p target
cargo fetch --locked
python3 scripts/verify_sources.py
python3 docs/validation/1.0.0-beta.1/inventory.py > target/beta-dependencies.csv
cmp target/beta-dependencies.csv docs/validation/1.0.0-beta.1/dependencies.csv
```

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

The hosted tests wait two seconds and sample idle CPU over the next five, recording memory at the end. Linux waits one second, then another five. Process memory includes work outside the decoded-image cache. The Windows 8K tail remains a follow-up for a real GPU.

托管任务暂停两秒后测量五秒 CPU，在区间末尾采样内存。Linux 等待一秒再测五秒。进程占用还包括解码缓存以外的资源。Windows 8K 切换长尾仍需在真实 GPU 上复查。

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

## Additional Linux checks · Linux 补充检查

[Window lifetime](linux-x86_64/lifecycle.json) · [Inactive redraws](linux-x86_64/redraws.json) · [Device kit](DEVICE-KIT.md) · [Kit results](device-kit.json)

The downloaded application closed 90 secondary windows during 8K image navigation, including full-detail viewing, rotation and reload. Closing lasted 4.34 ms at the median and 8.98 ms at P95. Samples from each ten-window block returned to 25 descriptors and 40 threads. In a second experiment, 96 transitions in one window generated 96 damage events in that window and none in the idle viewer. The idle window's positive control did generate an event.

The general Settings UI was also tested in two processes using a private test configuration. Clearing worked. Disabling history survived navigation in the other process and a restart. Explicit opt-in remembered only a newly viewed file. The 20-image beta kit was verified against original hashes. The default app rendered 19 images and reported that HEIC was disabled on the remaining input. A separate opt-in build rendered the HEIC and the packaging check rejected that build as intended.

在查看 8K 图片、旋转和重新载入时共关闭 90 个次窗口，中位 4.34 ms、P95 为 8.98 ms。每十轮取样均回到 25 个文件描述符与 40 个线程。双窗口中活动窗口换图 96 次、对应 96 个重绘事件，另一窗口事件数为 0，后者的独立阳性对照有效。

两个独立进程共享临时设置。通过界面清空记录、关闭历史，再从旧进程切换图片、重启，旧路径没有恢复。重新启用后只记录新打开的文件。验收包 20 个样本散列保持不变，默认构建显示 19 张并提示 HEIC 未启用。独立可选构建能显示 HEIC，分发检查按预期拒绝该构建。

## One full pass through 10,000 photos · 万图连续浏览

![Memory samples from the first pass on each desktop / 各平台首轮进程内存采样](memory.svg)

| Run / 轮次 | Median / 中位 ms | P95 ms | Max / 最慢 ms | Peak / 峰值 MiB | Idle / 空闲 MiB | Idle CPU / 单核 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Linux X11 1](linux-x86_64/endurance.json) | 22.56 | 30.57 | 294.17 | 270.15 | 240.38 | 0.466% |
| [Linux X11 2](linux-x86_64/endurance-repeat.json) | 22.31 | 32.86 | 217.21 | 276.33 | 238.13 | 0.550% |
| [macOS test / 测试程序](macos-arm64/endurance.json) | 33.02 | 35.25 | 182.49 | 273.58 | 269.83 | 0.000% |
| [Windows test / 测试程序](windows-x86_64/endurance.json) | 63.90 | 94.37 | 283.88 | 142.31 | 38.26 | 0.938% |

All four runs used 10,000 distinct JPEGs and wrapped to the first photo. The mix was 9,600 at 640×400, 360 at 1920×1080, 30 at 3840×2160 and 10 at 8192×5462. SHA-256 checks before and after each run confirmed the input files were unchanged. The preflight hashes can warm the filesystem cache. These figures describe mixed browsing with mostly small images. See the separate 8K table for large photos.

- Linux used the distributed executable from the top of this report. Each Right key had to change both the title and the number encoded in visible pixels. A 25 ms dwell followed each timed step. At every 250th image the process held 25 file descriptors, with 40 threads in run 1 and 39 in run 2. During each 60-second idle interval XDamage reported zero redraw events. Both control actions produced events. The repeat also verified that the eight credential variables listed in [tool_env.py](../../../scripts/tool_env.py) were absent before launch.
- The hosted [long run](https://github.com/wudi341/LumaView/actions/runs/52081230588) used the separate optimized native-session executable from [1df4b90](https://github.com/wudi341/LumaView/commit/1df4b90169192a295aed070865cdbdf5d915da0d). It checked 10,001 numbered textures and 801 platform renderings on each system. Timing ends at the frame callback before each readback. Dwell was zero and the idle observation lasted five seconds. Windows used the Microsoft Basic Render Driver. The Mac clock reported no CPU time change at its measurement precision. The Mac RSS rose from 164 MiB near the start to about 270 MiB at the last sample. This trend needs investigation on physical devices.

四轮分别连续切换 10,000 张不同的 JPEG 并回到首图。每轮含 9,600 张 640×400、360 张 1080p、30 张 4K 与 10 张 8192×5462。浏览前后逐文件核对 SHA-256，原图均未变化。核对会预热文件缓存，小图占比较高，大图性能请另看上面的 8K 表。

- Linux 使用本报告开头的分发程序。每次右方向键后，窗口标题和可见像素中的编号均须正确。每次计时后停留 25 毫秒。每 250 次采样，均为 25 个文件描述符，第一轮 40 个线程，第二轮 39 个线程。各静置 60 秒，XDamage 均未记录重绘，前后两次对照操作都能产生事件。复测另确认启动前已移除八个认证环境变量。
- macOS 和 Windows 使用独立的优化测试程序。每端按顺序验证了 10,001 次纹理编号与 801 次平台渲染，计时到回读前的帧回调。无额外停留，空闲观察五秒。Windows 使用软件驱动，Mac 的 CPU 增量低于采样精度。Mac 的驻留内存从早期约 164 MiB 增至末次约 270 MiB，需在实体设备上继续排查。

## Metal readback control · Metal 回读对照

[Full trials / 原始记录](macos-arm64/readback-control.json) · [Source / 源码](https://github.com/wudi341/LumaView/commit/370b56486c107f7289739a0698a78dbc09018962) · [Native workflow / 原生运行](https://github.com/wudi341/LumaView/actions/runs/52085150949)

One unmeasured first-frame launch warmed the runner. Four new processes then used the same optimized test executable, 980×653 viewport at 1× and the same 10,000 originals. Every trial verified 10,001 texture markers and all input hashes. Only the two outer trials also sampled the Metal output. Total checks include the opening frame and wrap. RSS at steps 100, 5,000 and 10,000 comes from the nearest reported process samples. Idle was measured over five seconds beginning two seconds after the last step.

一次不计入结果的首帧启动后，依次启动四个新进程。程序、10,000 张原图和 980×653 的一倍视口保持一致。每轮核对 10,001 次纹理编号和所有输入散列。首尾两轮另采集 Metal 渲染结果。下表保留第 100、5,000 与 10,000 步附近的常驻内存和空闲测量。空闲区间从最后一次换图两秒后开始，持续五秒。

| Trial / 轮次 | Metal reads / 回读 | Step 100 | Step 5,000 | Step 10,000 | Peak / 峰值 MiB | Idle / 空闲 MiB | P95 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A1 | 801 | 163.34 | 247.44 | 264.70 | 268.42 | 264.64 | 35.447 |
| B1 | 0 | 160.23 | 243.25 | 260.44 | 262.66 | 260.38 | 35.451 |
| B2 | 0 | 160.19 | 245.20 | 263.67 | 265.88 | 263.55 | 35.468 |
| A2 | 801 | 170.23 | 243.72 | 263.42 | 267.16 | 263.36 | 35.383 |

Step columns show resident memory in MiB. 三个换图采样列均为常驻内存，单位 MiB。

Mean peak differed by 3.52 MiB. RSS rose another 18.48 MiB on average between steps 5,000 and 10,000 with readback, and 17.83 MiB without. The increase persists in both controls. With only two repetitions per mode, these samples cannot identify an allocator, prove a leak or predict the behavior of a physical Mac.

开启回读时平均峰值高出 3.52 MiB。第 5,000 至 10,000 步间，两种模式的 RSS 平均分别增加 18.48 和 17.83 MiB。关闭回读后仍可看到增长。每种模式仅有两次观测，不能据此定位具体分配器、断定泄漏或推算实体 Mac 的表现。

## Independent rebuild · 独立重建

[Per-platform hashes and differences / 逐平台摘要及差异](rebuild-1df4b90.json)

After checking the second run's outer archives, inner manifests and five assets independently, we compared the extracted payloads against the original beta candidate. The nine files in the macOS application ZIP and the eight files in the Linux tarball matched byte for byte. The Windows portable ZIP contained five identical documents and a 22,994,432-byte executable. All 24 differing bytes fell in the COFF timestamp, three debug directory timestamps and the CodeView GUID. An independent read of the new installer matched all six files in the new portable package. The archive and installer hashes are specific to each build.

独立检查第二次构建的 GitHub 归档、内部清单和五个文件后，对照最初候选包。macOS 应用包内 9 个文件和 Linux 包内 8 个文件内容一致。Windows 便携版中 5 份文档相同，22,994,432 字节的 EXE 仅 24 字节不同，全部位于 COFF 时间戳、三项调试目录时间戳和 CodeView GUID。独立解出新安装器，6 个文件与该轮便携版一致。外层归档和安装器按各自构建的摘要校验。

An additional Linux verification used Debian's 7-Zip 25.01 to read the APFS contents of the 9ebe495, 1df4b90 and dd81cad disk images. Each had five directories, the expected Applications link and exactly nine files. Per build, every file and its executable flag matched the corresponding application ZIP. The check streamed each file with `7z x -so` without mounting the image.

另在 Linux 用 Debian 提供的 7-Zip 25.01 读取上述三次构建的 APFS 磁盘映像。每个映像含 5 个目录、预期的 Applications 链接和 9 个文件。逐文件读取到标准输出，各自与同轮应用 ZIP 的内容和执行权限相符，未挂载映像。

## Reproduction and gaps · 复现与边界

Use [the build and test guide](../../../TESTING.md). The Linux idle retest used the downloaded binary and the revised benchmark script at [30f68e7](https://github.com/wudi341/LumaView/commit/30f68e7234090c1cef9eb0d6a5470aad17aa1297). Use [endurance_x11.py](../../../scripts/endurance_x11.py) for the full pass. Native test sessions require a disposable desktop. Hardware-backed graphics, multi-display scale changes, touchpad behavior, system accessibility tools, Gatekeeper, SmartScreen, color-managed output and physical installation remain open.

[构建与测试说明](../../../TESTING.md) · [设备验收](../../ACCEPTANCE.md) · [Physical-device checklist](../../ACCEPTANCE.en.md)

Linux 使用下载包，空闲复测使用 30f68e7 中的测量修正。实体 GPU、多屏缩放、触控板、系统辅助功能、Gatekeeper、SmartScreen、显示器色彩及真实安装体验均待验。
