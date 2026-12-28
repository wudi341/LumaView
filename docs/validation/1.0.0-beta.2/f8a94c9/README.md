# Packaged viewers on three desktops · 三端成品同机对照

[Source / 源码](https://github.com/wudi341/LumaView/commit/f8a94c9ca02110f785b11ef5fbdeeb0d05466391) · [Native checks / 桌面回归](https://github.com/wudi341/LumaView/actions/runs/52223332679) · [Audit / 仓库审计](https://github.com/wudi341/LumaView/actions/runs/52223332594) · [Builds / 构建清单](builds.json) · [SHA-256](SHA256SUMS.txt)

Opening the 24 MP portrait TIFF took less than half as long and used less peak memory on each host. The mixed gallery's occasional 8K JPEG also appeared sooner. Most other switching medians were similar. On the Mac, consecutive 8K P95 **increased** by 7.30 ms. The 4K JPEG launch median rose on macOS and Windows. Mixed-gallery idle memory rose on all three hosts, most noticeably on Linux.

三端打开 2,400 万像素竖拍 TIFF 的首帧时间均缩短一半以上，峰值内存均下降。混合目录中偶尔出现的 8K JPEG 也更早显示。其余多数切图中位数接近。Mac 连续 8K 的 P95 **增加** 7.30 毫秒。macOS 与 Windows 的 4K JPEG 启动中位数上升。混合目录的静置内存均有增加，其中 Linux 增幅最大。

## What was measured · 测量范围

A is the [published Beta 1](../../1.0.0-beta.1/8528d7d/README.md). B is development build `f8a94c9` of 1.0.0-beta.2. It has the [RGB8 strip reader](../64de5b3/STRIPS.md). It predates the [tiled TIFF fix](https://github.com/wudi341/LumaView/commit/2e3b820893da999765caaf05acb238f4e7b22405). Each arrow compares A → B on one host. The five launch input hashes and both gallery digests match across hosts. Results are specific to the generated inputs and these machines.

A 为[已发布的 Beta 1](../../1.0.0-beta.1/8528d7d/README.md)，B 为开发中的 1.0.0-beta.2 构建 `f8a94c9`，已包含 [RGB8 条带读取](../64de5b3/STRIPS.md)，尚未包含[分块 TIFF 修复](https://github.com/wudi341/LumaView/commit/2e3b820893da999765caaf05acb238f4e7b22405)。箭头表示同一台机器上的 A → B。五张启动图和两套图库的摘要在三端一致。结论仅限这些生成样本和机器。

| Environment / 环境 | CPU¹ | Viewport / 视口 | Display adapter / 渲染设备 |
| --- | ---: | ---: | --- |
| GitHub macOS arm64 | 3 | 980 × 653 | Unspecified / 程序未报告设备型号 |
| GitHub Windows x64 | 4 | 980 × 680 | Microsoft Basic Render Driver |
| Debian x86-64, Xvfb | 4 | 980 × 680 | Mesa llvmpipe |

¹ Counts reported by the galleries. All runs at 1×. The Linux viewer was downloaded from the same workflow and launched separately. Its local comparison has a null Actions revision. The [extracted file hashes](linux-x86_64/contents.json) tie it to the package.

¹ 逻辑处理器数由图库测试报告，全部为 1×。Linux 从同次工作流下载，在独立桌面运行。本地对照的 Actions 版本字段为空，可用[解压后各文件的散列](linux-x86_64/contents.json)核对程序。

[Previous runs](../64de5b3/README.md) stopped when the Mac window changed height. The [comparison script](../../../../scripts/bench_beta_native.py) now chooses a viewport from three independent 8K startup observations **before** comparing either build. On macOS it gives the desktop four seconds between processes. On this run there were no off-size launches or galleries on any host. No latency outliers were removed.

[上一轮](../64de5b3/README.md)因 Mac 窗口高度变化而中止。[对照脚本](../../../../scripts/bench_beta_native.py)在计时前根据三次独立的 8K 启动确定视口，Mac 每次启动之间间隔四秒。本轮三端没有偏离尺寸的启动或图库运行，慢样本全部保留。

## First frame and memory · 首帧与内存

Each host ran 80 fresh processes, eight per build and input. The order alternates ABBA and BAAB. Timing starts at entry to main and ends at the next frame callback after the first successful paint. File and shader caches were uncontrolled. See the [separate cold-file experiment](../3208c00/README.md). Memory is peak process RSS on macOS and Linux or peak working set on Windows. It excludes any GPU memory outside those counters.

每台机器启动 80 个独立进程，每张图每版 8 次，按 ABBA、BAAB 交替。时间从 main 入口到首次成功绘图后的下一次帧回调。此处未控制文件与着色器缓存，另有[冷文件实验](../3208c00/README.md)。内存取 macOS 和 Linux 的进程峰值 RSS 或 Windows 的峰值工作集。计数器之外的显存未测。

| First frame, median ms / 首帧中位毫秒 | [macOS](macos-arm64/beta-comparison.json) | [Windows](windows-x86_64/beta-comparison.json) | [Linux](linux-x86_64/beta-comparison.json) |
| --- | ---: | ---: | ---: |
| 1080p JPEG | 166.80 → 161.65 | 73.85 → 70.75 | 133.05 → 132.35 |
| 4K JPEG | 171.70 → 177.20 | 129.00 → 137.65 | 151.05 → 134.50 |
| 8K JPEG | 397.40 → 393.80 | 301.80 → 304.30 | 275.90 → 256.30 |
| 24 MP TIFF | 462.00 → 194.80 | 330.25 → 123.55 | 334.95 → 129.55 |
| 24 MP WebP | 445.90 → 279.80 | 344.70 → 223.25 | 386.00 → 230.05 |

| Peak memory, median MiB / 启动峰值内存中位数 | [macOS](macos-arm64/beta-comparison.json) | [Windows](windows-x86_64/beta-comparison.json) | [Linux](linux-x86_64/beta-comparison.json) |
| --- | ---: | ---: | ---: |
| 1080p JPEG | 68.31 → 68.34 | 50.36 → 47.85 | 114.81 → 114.66 |
| 4K JPEG | 73.18 → 73.00 | 58.85 → 58.10 | 118.95 → 118.79 |
| 8K JPEG | 73.06 → 73.16 | 57.86 → 57.99 | 116.22 → 116.24 |
| 24 MP TIFF | 203.93 → 63.54 | 176.67 → 47.42 | 241.55 → 109.66 |
| 24 MP WebP | 226.75 → 226.83 | 197.54 → 198.39 | 251.47 → 245.43 |

## Navigation · 连续浏览

After one 300-step warmup per build, each host ran 16 timed galleries and 2,656 measured switches. Per build there are 1,200 mixed steps with no extra dwell, of which **only four** are 8K. There are also 128 consecutive 8K steps with 100 ms of extra dwell. Timing covers input through the frame callback and excludes that dwell. Peak is the maximum of four trials. Idle memory and CPU are medians after at least five seconds, with CPU relative to one core.

每版先预热 300 步。每台机器随后执行 16 次计时图库，共测量 2,656 步。每版 1,200 次混合切图不额外停留，其中**仅 4 次**是 8K。另有 128 次连续 8K，每次额外停留 100 毫秒。时延从派发按键到帧回调，不含额外停留。内存峰值取四次最大值，静置至少五秒后报告内存与 CPU 中位数，CPU 以单核为 100%。

| Switching / 连续浏览 | [macOS](macos-arm64/beta-comparison.json) | [Windows](windows-x86_64/beta-comparison.json) | [Linux](linux-x86_64/beta-comparison.json) |
| --- | ---: | ---: | ---: |
| Mixed / 混合 · median ms | 33.17 → 33.21 | 46.78 → 46.63 | 31.94 → 31.94 |
| Mixed / 混合 · P95 ms | 36.66 → 36.66 | 62.83 → 62.63 | 31.99 → 32.03 |
| Mixed / 混合 · max MiB | 183.42 → 176.67 | 138.28 → 140.35 | 236.81 → 228.32 |
| Mixed / 混合 · idle MiB | 171.04 → 172.72 | 70.17 → 70.48 | 182.73 → 193.90 |
| Mixed / 混合 · idle CPU % | 0.20 → 0.20 | 0.94 → 0.47 | 0.60 → 0.70 |
| Mixed 8K only / 混合中的 8K · median ms | 192.05 → 100.47 | 158.39 → 47.45 | 151.94 → 47.95 |
| Consecutive 8K / 连续 8K · median ms | 28.97 → 28.00 | 33.07 → 32.64 | 27.76 → 27.77 |
| Consecutive 8K / 连续 8K · P95 ms | 104.14 → 111.44 | 128.09 → 113.70 | 91.49 → 91.76 |
| Consecutive 8K / 连续 8K · max MiB | 172.28 → 173.78 | 134.46 → 135.76 | 219.85 → 220.16 |
| Consecutive 8K / 连续 8K · idle MiB | 168.76 → 167.38 | 66.52 → 66.69 | 156.20 → 157.65 |
| Consecutive 8K / 连续 8K · idle CPU % | 0.60 → 0.40 | 0.63 → 0.47 | 0.60 → 0.60 |

## Separate 10,000-photo runs · 独立万图检查

| Test build / 专用测试构建 | [macOS](macos-arm64/endurance.json) | [Windows](windows-x86_64/endurance.json) |
| --- | ---: | ---: |
| Scan median, ms / 扫描中位 | 11.562 | 22.412 |
| Median / P95, ms / 切图中位及 P95 | 33.092 / 36.477 | 46.553 / 62.555 |
| Ten 8K steps, median ms / 10 次 8K 中位 | 149.75 | 47.23 |
| Peak / idle end, MiB / 峰值及静置结束 | 213.47 / 209.16 | 144.62 / 41.04 |

The two native test builds used the same ordered 10,000-image corpus. Each verified 10,001 textures including the initial frame and made 801 native readbacks. The distributed programs exclude the native harness. The [Linux package](linux-x86_64/x11.json) tracked 800 additions and removals in a 10,000-file folder. Its median directory scan was 10.335 ms. The X11 format probe opened local sockets with no observed IPv4 or IPv6 sockets. Isolated X11 and Wayland checks covered accessibility, the GTK portal, cancellation and locating the selected file in Thunar.

两端专用测试构建按相同顺序浏览一万个文件。每端核对含首图在内的 10,001 份纹理，另做 801 次原生回读。分发程序不含测试接口。[Linux 成品](linux-x86_64/x11.json)在万图目录中跟踪 800 张图片移入和移出，目录扫描中位 10.335 毫秒。X11 格式探针观察到本地套接字，未观察到 IPv4 或 IPv6 套接字。另在独立 X11 和 Wayland 会话中验证无障碍、GTK 选择器及取消、Thunar 定位。

All five candidate files passed SHA-256 verification. The nine files inside the DMG matched the application ZIP. The six Windows installer payloads matched the portable ZIP. The [device kit](device-kit.json) passed its 22 input checks on each host. Its ZIP hash differed on Windows. These logs establish per-host integrity, with no cross-host comparison of the individual extracted inputs. Physical displays, user hardware, Gatekeeper and SmartScreen still require [device testing](../../../ACCEPTANCE.en.md).

五个候选文件均通过 SHA-256 核对。DMG 内的九个文件与应用 ZIP 一致，Windows 安装器内六个文件与便携包一致。[验收图库](device-kit.json)逐端通过 22 个输入检查，Windows 生成的 ZIP 散列不同。本轮记录能证明各端内部校验通过，未跨平台比对每个解压文件。实体显示器、用户硬件、Gatekeeper 与 SmartScreen 仍需[实机验收](../../../ACCEPTANCE.md)。
