# Tiled TIFF build · 分块 TIFF 开发版

[Source / 源码](https://github.com/wudi341/LumaView/commit/2e3b820893da999765caaf05acb238f4e7b22405) · [Native run / 三端 CI](https://github.com/wudi341/LumaView/actions/runs/52227261649) · [Audit / 审计](https://github.com/wudi341/LumaView/actions/runs/52227261512) · [Builds / 构建清单](builds.json) · [SHA-256](SHA256SUMS.txt)

**[Tiled TIFF findings and reproduction / 分块 TIFF 的复现、像素和性能报告](TILES.md)**

All three distribution builds opened the [independent RGB16 fixture](../../../../tests/fixtures/README.md) as 128 × 208 and retained its hash. Each also passed the 22-image kit with the expected disabled HEIC result. On Linux, 45 additional visits checked fit, actual size and return to fit. The previous package failed to open three of those 15 test files.

三端成品都按 128 × 208 打开了[独立编码的 RGB16 样本](../../../../tests/fixtures/README.md)，原图散列未变。22 张验收图库也逐端通过，含 HEIC 未启用的预期提示。另在 Linux 做了 45 轮适应窗口、原始尺寸和再次适应窗口的检查。此前的包在这 15 个附加样本中有 3 个无法打开。

## Packaged performance · 成品性能

A → B compares the [published Beta 1](../../1.0.0-beta.1/8528d7d/README.md) with development build 2e3b820 on each host. The TIFF in the tables below is a **24 MP portrait with strips**. The [separate 8K test](TILES.md) compares two development builds and uses tiles. This distinction matters when attributing improvements to the new code.

下表 A → B 在每台机器上比较[公开测试版 Beta 1](../../1.0.0-beta.1/8528d7d/README.md)和开发构建 2e3b820。这里的 TIFF 是 **2,400 万像素条带竖图**。[另一组 8K 测试](TILES.md)比较两个开发版本，使用分块 TIFF。两组数据的对照版本和输入均有区别。

The [same-host procedure](../../../../TESTING.md#same-host-comparison--同机交错测试) and [preceding measurements](../f8a94c9/README.md) describe calibration and warmups. At 1× the hosted Mac used 980 × 653 pixels, three logical processors and an unspecified adapter. Windows used 980 × 680, four logical processors and Microsoft Basic Render Driver. The [Linux package](linux-x86_64/contents.json) ran separately on Xvfb and llvmpipe at 980 × 680 with four reported processors. Its local measurement files use a null revision. All three runs matched the prescribed viewport on every launch and gallery. There were zero retries.

[同机流程](../../../../TESTING.md)和[上一轮记录](../f8a94c9/README.md)介绍了校准与预热。均为 1×。托管 Mac 使用 980 × 653 视口、3 个逻辑处理器，未报告显卡型号。Windows 使用 980 × 680、4 个逻辑处理器和 Microsoft Basic Render Driver。[Linux 成品](linux-x86_64/contents.json)另在 Xvfb 和 llvmpipe 上运行，视口 980 × 680，报告 4 个处理器，本地记录的 Actions 提交字段为空。三端所有启动和图库测量均第一次就匹配视口。

Each of the five images was opened in eight fresh processes per build on each host. First frame runs from entry to main through the frame callback following paint. No file or shader cache state was enforced. Peak is process RSS on macOS and Linux and peak working set on Windows. The portrait TIFF and WebP first-frame medians fell on all hosts. The 1080p JPEG on the Mac and 4K JPEG on Linux took longer.

每台机器、每版、每张图各启动 8 个独立进程。首帧从进入 main 到首次绘图后的下一次帧回调。没有控制文件与着色器缓存。macOS 和 Linux 取峰值 RSS，Windows 取峰值工作集。三端竖拍 TIFF 和 WebP 的首帧中位数均下降。Mac 的 1080p JPEG 和 Linux 的 4K JPEG 耗时增加。

| First frame, median ms / 首帧中位毫秒 | [macOS](macos-arm64/beta-comparison.json) | [Windows](windows-x86_64/beta-comparison.json) | [Linux](linux-x86_64/beta-comparison.json) |
| --- | ---: | ---: | ---: |
| 1080p JPEG | 160.95 → 167.20 | 64.20 → 63.55 | 142.75 → 146.75 |
| 4K JPEG | 164.75 → 145.35 | 104.65 → 92.50 | 128.60 → 132.90 |
| 8K JPEG | 279.50 → 272.05 | 219.50 → 210.10 | 267.20 → 242.00 |
| 24 MP TIFF | 379.45 → 140.25 | 216.75 → 102.55 | 371.10 → 132.85 |
| 24 MP WebP | 378.60 → 262.10 | 228.05 → 173.60 | 341.00 → 218.95 |

| Peak memory, median MiB / 启动峰值内存中位数 | [macOS](macos-arm64/beta-comparison.json) | [Windows](windows-x86_64/beta-comparison.json) | [Linux](linux-x86_64/beta-comparison.json) |
| --- | ---: | ---: | ---: |
| 1080p JPEG | 70.02 → 70.02 | 48.98 → 49.09 | 114.71 → 114.71 |
| 4K JPEG | 73.35 → 73.02 | 58.05 → 57.97 | 119.07 → 119.00 |
| 8K JPEG | 72.57 → 72.62 | 52.85 → 52.75 | 116.24 → 116.23 |
| 24 MP TIFF | 203.78 → 63.43 | 175.72 → 47.31 | 243.03 → 109.88 |
| 24 MP WebP | 226.86 → 227.02 | 197.58 → 197.68 | 242.60 → 245.46 |

### Switching · 切图

Each host measured 2,656 steps after two 300-photo warmups. There are 1,200 mixed steps and 128 consecutive 8K steps per build. Only four of the mixed steps are 8K. The dense test adds 100 ms after a match. Timing excludes that dwell. Memory peaks use the highest of four runs. Idle values are medians after at least five seconds and CPU is relative to one core.

每台机器先用两个版本各预热 300 步，再测 2,656 步。每版 1,200 次混合切图中仅 4 次为 8K，另有 128 次连续 8K。连续 8K 每张额外停留 100 毫秒，计时不包含这段停留。内存峰值取四轮中的最大值，静置至少五秒后取中位数，CPU 以一个核心为 100%。

| Switching / 连续浏览 | [macOS](macos-arm64/beta-comparison.json) | [Windows](windows-x86_64/beta-comparison.json) | [Linux](linux-x86_64/beta-comparison.json) |
| --- | ---: | ---: | ---: |
| Mixed / 混合 · median ms | 33.25 → 33.20 | 46.39 → 46.41 | 31.94 → 31.94 |
| Mixed / 混合 · P95 ms | 36.36 → 36.48 | 62.63 → 62.55 | 32.06 → 32.06 |
| Mixed / 混合 · max MiB | 176.09 → 185.69 | 136.58 → 135.48 | 241.11 → 252.97 |
| Mixed / 混合 · idle MiB | 173.13 → 178.15 | 66.42 → 66.76 | 199.10 → 190.48 |
| Mixed / 混合 · idle CPU % | 0.20 → 0.10 | 0.16 → 0.47 | 0.40 → 0.60 |
| Mixed 8K only / 混合中的 8K · median ms | 166.10 → 151.51 | 94.34 → 46.77 | 167.95 → 47.93 |
| Consecutive 8K / 连续 8K · median ms | 28.24 → 29.11 | 32.46 → 32.78 | 27.73 → 27.72 |
| Consecutive 8K / 连续 8K · P95 ms | 62.78 → 63.32 | 63.69 → 49.22 | 91.09 → 75.78 |
| Consecutive 8K / 连续 8K · max MiB | 166.94 → 174.41 | 133.12 → 130.62 | 216.77 → 216.63 |
| Consecutive 8K / 连续 8K · idle MiB | 162.65 → 169.23 | 63.93 → 64.73 | 162.75 → 160.09 |
| Consecutive 8K / 连续 8K · idle CPU % | 0.59 → 0.40 | 0.00 → 0.00 | 0.60 → 0.60 |

Consecutive 8K P95 on the Mac rose 0.54 ms. On Windows and Linux it fell, although the slowest Linux step increased from 123.78 to 151.87 ms. Mixed idle memory rose on macOS and Windows. Its direction reversed on Linux relative to the previous comparison. The current sample cannot establish a consistent idle-memory improvement.

Mac 连续 8K 的 P95 增加了 0.54 毫秒。Windows 和 Linux 降低，但 Linux 最慢一次从 123.78 增至 151.87 毫秒。混合目录静置内存在 macOS、Windows 上升。Linux 与上轮对照方向相反，目前不能认定静置内存稳定改善。

## Sustained viewing · 持续浏览

Each dedicated native test build verified 10,000 ordered image hashes, 10,001 textures including the initial frame, and 801 native readbacks. The distributed executables exclude this test feature. The independent [Metal](macos-arm64/readback.json) and [Direct3D](windows-x86_64/readback.json) checks measured a green-channel difference of 0 at fit and 207 at actual size.

两端专用测试程序各核对 10,000 张图片散列、含首图的 10,001 份纹理和 801 次原生回读。分发程序未启用此测试特性。单独的 [Metal](macos-arm64/readback.json) 和 [Direct3D](windows-x86_64/readback.json) 检查均测得适应窗口时相邻绿色值差为 0，原始尺寸为 207。

| Test build / 独立测试程序 | [macOS](macos-arm64/endurance.json) | [Windows](windows-x86_64/endurance.json) |
| --- | ---: | ---: |
| Median scan of 10,000 entries, ms / 万图扫描中位 | 12.540 | 14.788 |
| Median / P95 switch, ms / 切换中位及 P95 | 33.110 / 36.469 | 46.025 / 62.444 |
| Median of ten 8K steps, ms / 10 次 8K 中位 | 114.84 | 32.09 |
| Peak / idle end, MiB / 峰值及静置结束 | 217.27 / 212.97 | 139.70 / 43.73 |

## Linux and package verification · Linux 与归档复核

The [X11 package test](linux-x86_64/x11.json) observed a 10.143 ms median directory scan, then 125.66 ms for 800 additions and 130.80 ms for removals. The file-format probe traced local sockets and no IP connections. Separate sessions covered Wayland clipboard pixels, X11 and Wayland accessibility, GTK portal selection and cancellation, and locating the selected file in Thunar.

[X11 成品测试](linux-x86_64/x11.json)中万图目录扫描中位 10.143 毫秒。移入 800 张后更新耗时 125.66 毫秒，移出后 130.80 毫秒。格式探针观察到本地套接字，未发现 IP 连接。另在独立会话验证 Wayland 剪贴板像素、X11 与 Wayland 无障碍、GTK 文件选择和取消、Thunar 定位。

The hosted Linux job passed. The first local replay timed out waiting for a second window after Ctrl+N. Its precise cause is unknown. One diagnostic used an older JPEG that lacked the required fine lines and was discarded. With a fresh matching input the [90-cycle test](linux-x86_64/lifecycle-90.json) and full replay passed. In [90 instrumented cycles](linux-x86_64/focus.json), input focus had not returned before 15 new-window commands. After [waiting for keyboard focus and activation](https://github.com/wudi341/LumaView/commit/b6f16539e4a64d9f0148c7bcee185af00272476c), a further 90 cycles and full replay passed on the same binary. Median close time was 4.71 ms. Median additional focus confirmation was 1.42 ms.

托管 Linux 任务通过。首次本地复跑在 Ctrl+N 后等待新窗口超时，确切原因未明。一次诊断误用了没有细线标记的旧 JPEG，已排除。重新生成匹配输入后，[90 轮测试](linux-x86_64/lifecycle-90.json)及完整重跑通过。另做的 [90 轮焦点记录](linux-x86_64/focus.json)里，15 次发送新建快捷键前键盘焦点尚未返回。改为[等待焦点和活动窗口一致](https://github.com/wudi341/LumaView/commit/b6f16539e4a64d9f0148c7bcee185af00272476c)后，同一程序又通过了 90 轮与一次完整复跑。关闭中位 4.71 毫秒，额外确认焦点中位 1.42 毫秒。

Each package matched its digest. All nine files in the DMG matched the application ZIP. All six installer files matched the portable Windows ZIP. The [kit digests](device-kit.json) differed on Windows. Changing only the 23 line endings of the SVG and updating its entry in the input manifest reproduced both Windows hashes. The next kit script normalizes that staged file. Physical displays still require testing. See [device acceptance](../../../ACCEPTANCE.en.md).

五个候选包均通过摘要核对。DMG 内的九个文件与应用 ZIP 匹配，Windows 安装器内的六个文件与便携包匹配。Windows 的[验收图库摘要](device-kit.json)不同。仅切换 SVG 的 23 个换行并相应更新图片清单，即可重现 Windows 的清单与完整 ZIP 摘要。后续脚本已统一处理临时副本。实体屏幕尚未验证，见[设备验收清单](../../../ACCEPTANCE.md)。
