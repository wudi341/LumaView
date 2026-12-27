# LumaView 1.0.0-beta.1 · 5358352

**Archive only. Do not run or distribute the older Linux builds. / 仅保留历史记录，请勿使用或分发旧 Linux 包。** [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html)

[Source / 源码](https://github.com/wudi341/LumaView/commit/535835228decb61bdf87ca4f0e295fd4ef45a956) · [Native desktop](https://github.com/wudi341/LumaView/actions/runs/52092890372) · [Repository audit](https://github.com/wudi341/LumaView/actions/runs/52092890212) · [Builds / 构建清单](builds.json) · [SHA-256](SHA256SUMS.txt)

**Private test build, 2026-12-27.** Both workflows passed for this exact source. These five files share their names with the [earlier private build](../README.md). Use this directory’s checksums only for the revision above. The [server-side privacy review](../../../SECURITY-REVIEW.md) remains open. The [physical device checklist](../../../ACCEPTANCE.en.md) still applies.

**私有测试构建，2026-12-27。** 两项工作流均在上述提交通过。五个文件与[此前的测试构建](../README.md)同名，请按构建提交区分校验表。服务端隐私检查尚未完成，继续暂缓公开。正式版仍需[实体设备验收](../../../ACCEPTANCE.md)。

## What was checked · 核验范围

The outer ZIP digests matched GitHub. After unpacking, each advertised file matched its internal checksum and the final manifest. The [dependency inventory](../dependencies.csv) and regenerated notices agreed with each distribution, covering 337 package versions on macOS, 335 on Windows and 495 on Linux. The delivery binaries excluded both HEIC and the native test harness.

GitHub 外层归档、包内清单与最终五个下载文件逐层核验。按平台从锁定的依赖重新生成声明，逐项比对包内文本和清单。macOS、Windows、Linux 分别覆盖 337、335、495 个依赖版本。各平台分发程序均未启用 HEIC 或原生测试功能。

- **macOS arm64.** A hosted Mac verified the ad hoc signature, mounted the DMG read-only, exercised one and three Launch Services paths at startup and three during use, and tested NSOpenPanel modes and cancellation. An independent, read-only unpack on Linux matched all nine app files and their executable flags to the ZIP. The Applications link points to `/Applications`.
- **Windows x64.** The disposable Windows runner exercised the portable application and installed copy, Open With, native picker, keyboard navigation and uninstall. The default application stayed in place. An independent read of the installer compared its six payload files with the portable ZIP.
- **Linux x86-64.** The downloaded program passed X11 and Wayland file selection, folder cancellation, navigation, and selecting the exact Unicode path in Thunar. The Wayland clipboard preserved all 192×192 RGBA pixels. X11 traced the complete format probe. The trace contained local sockets and no IPv4 or IPv6 socket calls. A two-process check confirmed that disabling history removed prior paths and that the older viewer did not repopulate the list.

macOS 挂载只读镜像，核对临时签名、系统派发、多文件启动和面板取消。独立读取镜像时，应用内九个文件及可执行标志与 ZIP 一致。Windows 另外检查用户级安装、打开方式和卸载，保留原默认应用，安装器内六个文件与便携包一致。Linux 验证真实文件选择器、取消、文件管理器定位、剪贴板及两个进程间的历史记录开关。格式探针记录到了本地套接字，未观察到 IP 套接字调用。

[Device kit / 设备验收图库](../DEVICE-KIT.md) · [Result / 检查结果](device-kit.json) · [Reproduction / 复测](../../../../TESTING.md)

The Linux package rendered 19 kit images, reported the disabled HEIC codec on direct open and preserved all 20 originals. On X11 a 13,929,374-byte PNG required one full read at each of 1×, 1.25×, 1.5×, 1.75× and 2×. The two hosted native tests kept the same 1,960-pixel PNG texture after a resize delay. Their separate 4K JPEG test compared every byte of the restored fit with a fresh decode.

Linux 成品验证了 19 张可打开的验收图和一张按预期提示 HEIC 未启用的样本，20 份原图散列保持不变。五档缩放分别跟踪 4K PNG 的文件读取，均只读取一次。macOS 与 Windows 独立原生测试中，1960 像素宽的 PNG 纹理在等待窗口尺寸稳定后保持不变。另将 4K JPEG 恢复适应窗口后的像素逐字节与新解码结果比较。

## Starting and browsing · 启动与切换

The hosted macOS and Windows tests used the binaries from the verified packages. Each cell gives the median time from application entry to the first frame callback after painting, followed by the median process peak. OS and driver caches were left in place. An independent Linux test below measures visible pixels instead. Keep the timing methods separate.

macOS 和 Windows 使用分发包中的程序，各格为应用入口到绘制后首次原生帧回调的中位耗时，以及各次进程峰值的中位数。保留系统与驱动缓存。Linux 另用外部进程观察客户区像素，计时起止点不同。

| Package / 成品 | 1920×1080 · n=5 | 3840×2160 · n=3 | 8192×5462 · n=3 |
| --- | ---: | ---: | ---: |
| [macOS](macos-arm64/startup.json) | 101.8 ms / 73.58 MiB | 95.0 ms / 75.36 MiB | 222.2 ms / 74.91 MiB |
| [Windows](windows-x86_64/startup.json) | 106.8 ms / 51.59 MiB | 191.0 ms / 56.71 MiB | 399.9 ms / 58.55 MiB |

For the 8K gallery the delay **after** each verified frame was 100 ms. Each hosted test stepped through 32 JPEGs once. The X11 test cycled 96 times through 32 images, checking the visible color marker and title. Its 980×680 window produced 96 damage events during the timed sequence. Peak memory includes decoder, runtime and graphics allocations charged to the process. The idle sample follows a pause of about seven seconds on hosted runners and six on X11.

8K 图库每张确认显示后停留 100 毫秒。托管任务各切换 32 次，X11 在 32 张图片间循环切换 96 次，逐次核对可见标记与标题，计时段记录 96 次窗口更新。峰值为进程级数据，包含解码缓存之外的开销。空闲采样在托管环境暂停约七秒、X11 暂停六秒时进行。

| 8192×5462 JPEG | Median / 中位 | P95 | Peak / 峰值 | Idle / 空闲 |
| --- | ---: | ---: | ---: | ---: |
| [macOS](macos-arm64/gallery.json) | 28.76 ms | 55.57 ms | 184.03 MiB | 181.30 MiB |
| [Windows](windows-x86_64/gallery.json) | 88.45 ms | 379.11 ms | 132.58 MiB | 66.42 MiB |
| [Linux X11](linux-x86_64/browse.json) | 20.74 ms | 38.09 ms | 252.19 MiB | 205.09 MiB |

**Windows tail latency remains a concern.** Its hosted device reported Microsoft Basic Render Driver. With 450 ms between steps the 8K median and P95 were 49.42 and 153.63 ms. Preserve the 100 ms trial and its 404.98 ms maximum in comparisons. The 1080p trial also included a 595.41 ms step. A different host and a real GPU should be tested before attributing either delay to a particular component.

**Windows 慢样本仍需跟进。** 本轮使用 Microsoft Basic Render Driver。8K 停留时间改为 450 毫秒后，中位数与 P95 分别为 49.42、153.63 毫秒。保留 100 毫秒组中耗时最长的 404.98 毫秒记录。1080p 另有一次切换耗时 595.41 毫秒。仍需换机和真实 GPU 复测才能判断具体瓶颈。

At actual size the mean absolute difference between neighboring green channel values in the central row of the 64×32 test patch rose from 0 to 207 on both readbacks. The red and blue samples at left and right moved to top and bottom after clockwise rotation. See the measured values and PNG hashes for [Metal](macos-arm64/readback.json) and [Direct3D](windows-x86_64/readback.json).

分别复核了 Metal 与 Direct3D 回读图。8K 测试区域为 64×32 像素，从适应窗口切到原始尺寸时，中间一行相邻像素的绿色通道平均绝对差值从 0 变到 207。顺时针旋转后，左右红蓝采样点变为上下排列。

## A complete pass through 10,000 photos · 万图连续浏览

Scanning a 10,000-entry folder and sorting its names took a median of **9.917 ms** on [macOS](macos-arm64/library.json), **21.680 ms** on [Windows](windows-x86_64/library.json) and **10.016 ms** on [Linux](linux-x86_64/scan.json) over 11 scans on each machine. Each hosted library report also contains a separate 1,000-photo test with the ordinary package. Its median and P95 were 33.25 / 36.26 ms on macOS and 63.94 / 94.05 ms on Windows.

各平台对含一万个文件的目录扫描并自然排序 11 次，中位耗时见上方，未计图片解码。另用 macOS、Windows 普通分发程序各连续切换 1,000 张独立图片，中位数与 P95 分别为 33.25 / 36.26 和 63.94 / 94.05 毫秒。

All three long trials checked the sequence number, wrapped back to the first photo and verified the SHA-256 of each of the 10,000 JPEGs afterwards. The arrival time of a preview can precede full detail.

三端长测逐张核对编号，循环回到首图，再核验全部 10,000 张 JPEG 的 SHA-256。画面首次出现预览时，精细像素可能仍在后台载入。

| 10,000 changes / 一万次切换 | Median / 中位 | P95 | Maximum / 最慢 | Peak / 峰值 | Idle / 空闲 | Idle CPU / 单核 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [macOS](macos-arm64/endurance.json) | 33.16 ms | 36.25 ms | 166.62 ms | 248.38 MiB | 244.02 MiB | 0.000% |
| [Windows](windows-x86_64/endurance.json) | 63.96 ms | 94.12 ms | 232.47 ms | 142.81 MiB | 39.23 MiB | 0.312% |
| [Linux X11](linux-x86_64/endurance.json) | 9.86 ms | 25.61 ms | 246.35 ms | 279.96 MiB | 223.83 MiB | 0.416% |

![Time from key dispatch to native callback by incoming JPEG resolution / 按目标 JPEG 分辨率分组的原生帧回调耗时](by-size.svg)

- **Hosted desktops.** A separate optimized test program used no added dwell. Each platform verified 10,001 textures and 801 platform readbacks. Timing ended at the frame callback, before the additional sample check. In both sessions 100 periodic decoded cache samples stayed within 64 MiB. Live base images fell from 59 to 14 while idle, from 63.54 to 15.36 MiB. Process RSS on macOS changed from 244.14 to 244.02 MiB. Windows working set fell from 102.51 to 39.23 MiB. CPU was sampled for about five seconds. A zero reading is limited by timer resolution. See [what the memory counters include](../LIFETIME.md).
- **Linux.** The ordinary downloaded executable ran for 400.46 seconds of navigation including a 25 ms delay after each check. An external process checked window titles and 14-bit numbers in the visible pixels. All 40 samples, one every 250 steps, had 25 file descriptors and 39 threads. Over a further 60 seconds there were zero XDamage events while idle. Opening the panel and advancing a photo each produced an event. RSS went from 245.33 to 223.83 MiB.

macOS、Windows 另用带测试功能的优化程序，连续派发按键。计时截止于原生帧回调，随后核对纹理与平台回读。每个平台分别完成 10,001 次纹理校验与 801 次回读。100 次解码缓存采样均在 64 MiB 内。静置后两端仍存活的基础图像从 59 张减少到 14 张，计费内存从 63.54 降至 15.36 MiB。macOS 的进程常驻内存变化很小，Windows 工作集从 102.51 降至 39.23 MiB。空闲 CPU 取样约五秒，读数为零受计时精度限制。

Linux 使用原始下载包。每次核验标题和可见像素中的 14 位编号后停留 25 毫秒，含停留共 400.46 秒。每 250 步采集一次，40 次均为 25 个文件描述符和 39 个线程。随后空闲 60 秒未发现重绘，前后打开面板和切图均能触发重绘。RSS 从 245.33 降至 223.83 MiB。

The median for the ten 8K steps was 162.81 ms on macOS and 190.75 ms on Windows. The remaining 9,990 steps dominate the overall percentiles. Reproduce the four groups from the one-based step numbers in `navigation.samples_ms`. Multiples of 1,000 are 8K, remaining multiples of 250 are 4K, remaining multiples of 25 are 1080p, and the rest are 640×400. P95 uses the nearest rank. The original JSON numbers are preserved with line endings normalized.

万图测试中 8K 只有 10 张，切换中位数分别为 162.81 和 190.75 毫秒，总体分位数主要由其余图片决定。根据样本数组从 1 开始计步，依次把 1,000、250、25 的倍数归入 8K、4K、1080p，已归类的步数不再重复计算。其余为 640×400。P95 按向上取整的排名计算。JSON 保留原始数字，统一换行符。

## Linux startup, cache state and idle · 启动与空闲

On a separate Debian 13 cloud host the extracted Linux program opened a 1920×1080 JPEG on Xvfb with Openbox and Mesa llvmpipe. The timer began with process creation and stopped on a matching client pixel marker. Each launch used fresh settings. The cold groups used temporary copies of the executable and input. Their resident page counts were zero before launch. Global system caches were left alone.

在独立的 Debian 13 云端环境运行 Linux 分发包。使用 Xvfb、Openbox 和 Mesa llvmpipe。每轮用新配置打开 1920×1080 JPEG，从创建进程计到窗口客户区出现正确像素标记。冷文件组只处理程序和图片的临时副本，逐次确认启动前驻留页为零。保留系统全局缓存。

| State / 初始状态 | Initial 5 / 首轮中位 | Next 15 / 复测中位 | Next 15 range / 复测范围 |
| --- | ---: | ---: | ---: |
| Cold files, empty shader cache / 文件页冷，着色器缓存空 | 948.17 ms | 985.52 ms | 819.33–1,986.73 ms |
| Cold files, reused shaders / 文件页冷，复用着色器 | 189.08 ms | 205.01 ms | 163.385–475.392 ms |
| Reused files and shaders / 两者均复用 | 271.77 ms | 163.46 ms | 145.06–240.35 ms |

[Initial 15 samples / 首轮](linux-x86_64/cold.json) · [Additional 45 / 复测](linux-x86_64/cold-extended.json) · [Navigation and idle / 切图和空闲](linux-x86_64/warm.json)

In the first group of trials the private session bus could see local service files pointing at missing system paths. Before the additional trials we isolated the service directory from the bus. We retained both groups, including the slowest launch. Shader compilation is a major cost on this software renderer. These runs cannot establish a cold boot time for physical devices.

首轮的测试总线读取到了指向不存在的系统路径的服务配置，复测前将该目录与总线隔离。两组原始数据和最慢一次启动均保留。首次编译着色器占用较多时间，结果只适用于本次软件渲染环境。尚未测量实体设备冷开机后的启动时间。

After 24 changes through 1080p photos, idle RSS fell from 222.26 to 172.79 MiB over 10 seconds. CPU use was 0.70% of one logical core. In a separate single-image test the 8K JPEG reached visible fit in 245.78 ms from process launch. The switch to sharp 1∶1 detail took 294.36 ms with a process peak of 139.40 MiB.

在 1080p 图库中切换 24 次后，静置 10 秒的 RSS 从 222.26 降至 172.79 MiB，CPU 占单个逻辑核的 0.70%。另开一张 8K 图片从启动到看见适应窗口画面耗时 245.78 毫秒，切换至原始尺寸后 294.36 毫秒可分辨单像素细线，进程峰值 139.40 MiB。

## What remains open · 待验收项目

Measurements from hosted runners, a software-rendered desktop or GPUI’s display scale override do not establish behavior on a physical screen. Real device testing still covers downloaded app warnings, multi-monitor scale changes, input hardware, display color, GPU memory and long-session stability. The macOS app is ad hoc signed and unnotarized. Windows files are unsigned.

托管运行器、软件渲染和 GPUI 缩放覆盖都不能替代实体设备。下载后系统警告、不同缩放的多屏切换、真实输入设备、色彩管理、显存和长时间运行仍待真机复核。macOS 应用仅有临时签名，未经公证。Windows 程序及安装器均未签名。
