# Large JPEGs in mixed folders · 混合目录中的大图

[Source / 源码](https://github.com/wudi341/LumaView/commit/fe645287542b853967a3289c53c1e23b4a436b70) · [Desktop CI / 三端构建](https://github.com/wudi341/LumaView/actions/runs/52180938352) · [Audit / 审计](https://github.com/wudi341/LumaView/actions/runs/52180938403) · [Artifact details / 构建明细](builds.json) · [Checksums / 校验](SHA256SUMS.txt)

**Development build 1.0.0-beta.2 at fe64528.** The download available on Releases remains [1.0.0-beta.1](../../1.0.0-beta.1/8528d7d/README.md). Its binaries and checksums are different. Use the commit and archive hash together to identify CI builds.

**开发构建 1.0.0-beta.2，提交 fe64528。** Releases 上的公开测试版仍为 [1.0.0-beta.1](../../1.0.0-beta.1/8528d7d/README.md)。两者的程序和校验值不同。核对 CI 构建时同时检查提交号与归档散列。

## What changed · 改动

When browsing a run of small JPEGs, a spare worker can check up to four paths beyond the next image. It starts at most one larger preview. The two decoder slots, 12 MiB limit on the extra preview and default 64 MiB cache stay the same. A foreground request always checks the file again. [Scheduling rules](../../../../ARCHITECTURE.md#from-a-path-to-a-frame)

连续浏览小图时，第二个工作任务可检查紧邻图片之后最多四个路径，最多预览一张较大 JPEG。并行解码仍限两个名额，额外预览上限仍为 12 MiB，默认缓存为 64 MiB。主动打开时重新核对文件。[预载规则](../../../../ARCHITECTURE.md)

## Hosted desktops · 托管桌面

The ten 8K transitions per 10,000 steps were faster in these runs. The overall P95 barely moved. Comparing two different hosted jobs cannot establish cause. In particular, 1080p startup on the Mac and several consecutive 8K timings were slower in the new run.

两端的万图测试每轮只含十次 8K 切换。这十次的中位耗时都下降了，全部图片的 P95 则相差很小。不同托管作业无法单独证明因果。Mac 的 1080p 首帧和部分连续 8K 数据在本轮反而更慢。

| Frame callback, ms / 帧回调毫秒 | macOS arm64 · Beta 1 | [Mac · fe64528](macos-arm64/endurance.json) | Windows x64 · Beta 1 | [Windows · fe64528](windows-x86_64/endurance.json) |
| --- | ---: | ---: | ---: | ---: |
| 10,000 median / 中位 | 33.13 | 33.10 | 46.45 | 32.54 |
| 10,000 P95 | 36.60 | 36.51 | 62.34 | 62.22 |
| 4K median, n=30 | 48.13 | 33.16 | 46.64 | 45.68 |
| 8K median, n=10 | 208.28 | 101.51 | 147.91 | 45.58 |
| 8K maximum / 最慢 | 233.00 | 199.20 | 172.24 | 63.51 |
| Peak / 峰值 MiB | 208.84 | 213.08 | 144.12 | 141.41 |
| Idle end / 静置结束 MiB | 204.50 | 208.77 | 39.88 | 39.71 |

These are optimized test executables with no added dwell. Both jobs matched 10,001 numbered textures including wraparound and 801 native readbacks. The gallery uses 9,600 small photos and 360 at 1080p alongside the 4K and 8K inputs. The SHA-256 of the ordered input digests matched across both runners and Linux. Each reported 15.36 MiB of cached pixel and metadata storage after idle. This overlaps live image storage. Do not add the two counters.

此组用单独的优化测试程序，每步匹配后不另加停留时间。两端均核对 10,001 份编号纹理，包括回到首张，以及 801 次原生回读。其余输入为 9,600 张小图和 360 张 1080p 图片。两台运行器与 Linux 使用的有序输入摘要一致。静置后两端的图片和元数据缓存均为 15.36 MiB，与仍在使用的图片缓冲有重叠，不可相加。

| Packaged viewer median, ms / 随包程序中位毫秒 | Mac · Beta 1 | Mac · fe64528 | Windows · Beta 1 | Windows · fe64528 |
| --- | ---: | ---: | ---: | ---: |
| First 1080p frame, n=5 | 200.8 | 303.4 | 73.1 | 70.2 |
| First 4K frame, n=3 | 198.0 | 192.8 | 114.5 | 119.4 |
| First 8K frame, n=3 | 353.5 | 328.7 | 280.6 | 251.9 |
| 32 × 8K, 100 ms dwell | 30.10 | 37.15 | 18.42 | 32.99 |
| 32 × 8K, 450 ms dwell | 26.18 | 30.31 | 25.25 | 17.82 |

[Mac startup](macos-arm64/startup.json) · [Mac gallery](macos-arm64/gallery.json) · [Mac library](macos-arm64/library.json) · [Mac readback](macos-arm64/readback.json) · [Windows 启动](windows-x86_64/startup.json) · [连续浏览](windows-x86_64/gallery.json) · [千图](windows-x86_64/library.json) · [回读](windows-x86_64/readback.json)

Startup covers entry to the first callback following an image paint, in a fresh process. File and shader caches were uncontrolled. Gallery timings exclude the extra dwell. Mac reported three logical CPUs and a 980 × 653 viewport. Windows used four, 980 × 680 and the Microsoft Basic Render Driver. These clocks exclude physical scanout.

启动计时从独立进程的应用入口到绘图后的首次帧回调，未控制文件及着色器缓存。切换耗时不含额外停留。Mac 报告三个逻辑处理器，视口 980 × 653。Windows 为四个逻辑处理器、980 × 680 和 Microsoft Basic Render Driver。计时不覆盖实体屏幕扫描输出。

## Linux packages on one desktop · Linux 成品同机对照

[All 40,000 observations and resource counters / 四万次观测与资源记录](linux-x86_64/packaged-forward.json)

The public Beta 1 (A) and the development build (B) came from the two verified Linux job archives. Each process visited the same 10,000 JPEGs once on Debian 13, Xvfb, Openbox and Mesa llvmpipe. Each step includes the arrow key, title, position and client pixel match. The next key follows a 25 ms dwell. CPU totals include that dwell. We checked the input and program hashes before and after the series. No compilation ran during the comparison. A separate archive verification finished near the end of the first trial. All samples were retained.

A 是公开 Beta 1，B 是本次开发构建，均取自已核验的 Linux 作业归档。在 Debian 13、Xvfb、Openbox 和 Mesa llvmpipe 上，每个进程遍历相同的一万张 JPEG 一圈。从派发按键计至标题、目录位置与窗口像素都匹配。每步额外停留 25 毫秒，进程 CPU 时间包含这段停留。前后复核程序及输入摘要。测量期间未编译，首轮接近结束时另有一次归档校验，保留全部样本。

| Metric / 指标 | A · 8528d7d | B · fe64528 |
| --- | ---: | ---: |
| All 20,000 median / 总体中位 ms | 7.19 | 7.05 |
| P95 ms | 23.65 | 23.16 |
| Maximum / 最慢 ms | 150.744 | 165.855 |
| 640x400 median, n=19200 · ms | 7.14 | 7.02 |
| 1920x1080 median, n=720 · ms | 9.76 | 9.60 |
| 3840x2160 median, n=60 · ms | 11.97 | 10.82 |
| 3840x2160 P95 ms | 25.77 | 27.26 |
| 8192x5462 median, n=20 · ms | 134.10 | 25.96 |
| 8192x5462 P95 ms | 138.68 | 45.01 |
| Per-step CPU / 单步 CPU ms | 13.079 | 12.496 |
| Highest peak / 峰值 MiB | 283.25 | 279.21 |
| Median at idle end / 静置结束时中位 MiB | 223.31 | 227.11 |

| Run / 轮次 | Median ms | P95 ms | 8K median ms | CPU s | Peak MiB | Idle MiB | Idle CPU | Idle XDamage |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 · A | 7.49 | 24.01 | 135.08 | 131.46 | 279.62 | 220.31 | 0.620% | 0 |
| 2 · B | 7.04 | 23.09 | 22.57 | 123.04 | 276.21 | 226.08 | 0.621% | 0 |
| 3 · B | 7.06 | 23.21 | 32.63 | 126.88 | 279.21 | 228.14 | 0.372% | 0 |
| 4 · A | 7.04 | 23.32 | 128.20 | 130.12 | 283.25 | 226.30 | 0.621% | 0 |

8K median wait fell in both pairs. The 4K P95 rose by 1.49 ms, with one 133.54 ms 4K step in B. The slowest step in B was a 640 × 400 file. At the end of the idle sample, the two new processes retained slightly more memory than the old ones on average. All 160 block samples showed 29 file descriptors and 38 threads.

两对测量中 8K 的中位等待都缩短了。4K 的 P95 上升 1.49 毫秒，B 有一次 4K 切换耗时 133.54 毫秒，最慢的一次切换则来自 640 × 400 小图。静置结束时两个新进程的平均常驻内存略高。全部 160 个区段样本均为 29 个文件描述符、38 个线程。

Use the [numbered procedure](../../../../TESTING.md) with 10,000 files, 10,000 steps, one block and a 980 × 680 physical-pixel window. Idle measurements cover eight seconds between two redraw controls. CPU percentage is relative to one logical CPU. The sample file identifies both executable digests. Host GPU memory is outside these counters.

按[编号图库步骤](../../../../TESTING.md)将文件数和步数均改成 10,000，使用一组四轮、980 × 680 物理像素窗口。两次绘制检查之间静置八秒，CPU 百分比相对一个逻辑处理器。逐次记录包含两版可执行文件的摘要。进程计数不包含独立显存用量。

## Linux development experiments · Linux 开发对照

The following tests compare **local** optimized builds on Debian 13 with Xvfb, Openbox and Mesa llvmpipe. The first row used the final Rust changes while both programs still carried the Beta 1 version string. Its source patch digest matches `git diff 8528d7d..fe64528 -- src | sha256sum`. The next two rows use the revised version string. Each report records the exact executable and input hashes.

以下对照使用 Debian 13、Xvfb、Openbox 与 Mesa llvmpipe 上的**本地优化构建**。首组已含完整 Rust 改动，两程序当时仍使用 Beta 1 标识，补丁摘要与上方命令一致。后两组使用更新后的开发版标识。各组记录均附程序及输入文件的散列。

| Per build, A → B / 每版旧 → 新 | All steps / 切换数 | 8K steps | All P95 ms | 8K median ms | CPU ms/step | Highest peak / 最高峰值 MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [1× forward / 前进](linux-x86_64/local-forward.json) | 8,192 | 16 | 23.90 → 23.52 | 133.95 → 24.67 | 12.30 → 12.29 | 281.08 → 282.83 |
| [2× reverse / 后退](linux-x86_64/local-reverse-2x.json) | 1,542 | 6 | 44.45 → 41.29 | 112.17 → 32.67 | 31.08 → 29.40 | 347.01 → 355.54 |
| [1× two CPUs / 双核](linux-x86_64/local-two-cpu.json) | 2,048 | 4 | 25.32 → 24.90 | 131.14 → 22.25 | 11.43 → 11.72 | 258.67 → 261.61 |

Each group used ABBA order. The first used four laps of 1,024 images per process. The second used three laps of 257 and the third used one lap of 1,024. The two-CPU restriction applied to the viewer, window manager and driver script, leaving Xvfb outside that mask. A failed desktop setup before the two-CPU trial produced no measurements. After restarting on a free X display, all four processes completed.

每组按 ABBA 顺序运行。每进程第一组为 1,024 张 × 4 圈，第二组为 257 张 × 3 圈，第三组为 1,024 张 × 1 圈。双核亲和性限制作用于程序、窗口管理器和测试脚本，Xvfb 不受此限制。双核组首次初始化桌面失败，未产生计时数据。改用空闲显示编号后四个进程均完成。

The 2× candidate had one 243.03 ms transition to a 640 × 400 image, compared with 202.87 ms for the worst baseline step. Idle memory also varied. The two-CPU median after idle rose from 235.98 to 245.73 MiB. These runs support earlier previews in sparse large-image sequences. They do not establish a general reduction in process memory or latency for every image.

2× 候选版中一次 640 × 400 小图切换耗时 243.03 毫秒，旧版最慢一次为 202.87 毫秒。静置内存也有波动，双核组静置结束的中位值从 235.98 升至 245.73 MiB。实测支持在小图序列中提前准备大图，不能据此推断所有图片都变快或总内存普遍下降。

## Checks on the archives · 成品检查

All three job archives and two measurement ZIPs matched the service digests. We checked the five packages against their manifests. The nine files and execute flags in the Mac DMG matched the app ZIP. All six files in the Windows installer matched the portable ZIP. The Windows runner installed and removed the program while preserving default associations.

三个构建归档与两个测量归档均匹配服务端摘要。五个软件包均通过各自清单校验。Mac 磁盘映像内的九个文件与执行权限与应用 ZIP 一致，Windows 安装器的六个文件与便携 ZIP 一致。Windows 运行器安装并卸载了程序，默认关联保持不变。

[Linux package](linux-x86_64/contents.json) · [X11 verification / 验收明细](linux-x86_64/x11.json). The extracted viewer passed toolbar, animation, two-process history and restart checks, five PNG display scales and detail after fast 8K, 4K and mixed navigation. Median directory scans took 10.162 and 9.900 ms across 11 samples each. Moving 800 photos in and out took 127.919 and 124.146 ms. CI also exercised the Linux package on Wayland.

解压后的 Linux 程序通过工具栏、动画、双进程历史记录、重启、PNG 五档缩放以及 8K、4K 和混合分辨率快速切换后的细节检查。万图目录扫描两组各 11 次，中位耗时 10.162 和 9.900 毫秒。批量移入与移出 800 张分别耗时 127.919 和 124.146 毫秒。CI 另在 Wayland 上验证了该包。

[Physical device checklist](../../../ACCEPTANCE.en.md) · [实体设备检查](../../../ACCEPTANCE.md). GPU hardware, displays, real touchpads, multi-monitor behavior and download security prompts remain open. 硬件加速、实体显示器、触控板、多屏和下载安全提示仍待实机验证。
