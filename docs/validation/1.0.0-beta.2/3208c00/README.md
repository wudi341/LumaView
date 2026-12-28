# Portrait previews and startup · 竖图预览与启动

[3208c00 source / 源码](https://github.com/wudi341/LumaView/commit/3208c00a506a5c958a04b2886dd2d8e6a0909ae4) · [Desktop CI / 三端 CI](https://github.com/wudi341/LumaView/actions/runs/52186263238) · [Audit / 审计](https://github.com/wudi341/LumaView/actions/runs/52186263315) · [Reproduction / 复测步骤](../../../../TESTING.md)

**Development results for 1.0.0-beta.2.** The published version remains [Beta 1](../../1.0.0-beta.1/8528d7d/README.md). No stable release or hardware acceptance is implied.

**以下为开发版 1.0.0-beta.2 的记录。** 已发布版本仍是 [Beta 1](../../1.0.0-beta.1/8528d7d/README.md)。稳定版与实机验收仍待完成。

## Why change the order · 为什么要改变处理顺序

On the earlier path, fitting a horizontally mirrored image to a 17 × 13 viewport sampled different pixels from mirroring the upright preview. Both 16-bit TIFF and lossless WebP failed this test. A 90° or 270° turn also allocated a second image at the source size even when the user only needed a small preview.

旧路径将水平镜像图片适应至 17 × 13 视口时，采样位置与先生成正向预览再镜像不同。16 位 TIFF 和无损 WebP 都复现了这个问题。旋转 90° 或 270° 时，即使只需要很小的预览，也会多分配一份原尺寸图像。

The viewer now calculates the target edge in display coordinates, downsamples in source coordinates and applies EXIF orientation to the result. [Regression tests](../../../../tests/orientation.rs) compare exact pixels for all eight orientations at both original and fit sizes, including WebP alpha, 16-bit TIFF, a rejected speculative allocation and unchanged inputs. The source still has to be decoded. JPEG, animated frames and streaming PNG use separate paths.

现在按显示方向计算所需长边，在原图坐标中缩小，再对结果应用 EXIF。[回归测试](../../../../tests/orientation.rs)逐像素核对八种方向的原尺寸与窗口预览，覆盖透明 WebP、16 位 TIFF、超预算预载拒绝和源文件完整性。解码器仍需读出原图。JPEG、动画帧和逐行 PNG 使用各自的读取路径。

## Linux first visible pixels · Linux 首图可见时间

The two local optimized builds were [fe64528](../fe64528/README.md) before the change and [3208c00](https://github.com/wudi341/LumaView/commit/3208c00a506a5c958a04b2886dd2d8e6a0909ae4) after it. Both already include the JPEG lookahead. See [binary and input digests](linux-x86_64/cold-summary.json). Debian 13 ran Xvfb, Openbox and Mesa llvmpipe at 1×. Each image had 12 launches per build for each cache condition, in two balanced four-trial blocks with three repetitions per condition in each trial.

对照为本地优化构建 [fe64528](../fe64528/README.md) 与 [3208c00](https://github.com/wudi341/LumaView/commit/3208c00a506a5c958a04b2886dd2d8e6a0909ae4)，两者均已包含 JPEG 提前预载。[程序和输入摘要](linux-x86_64/cold-summary.json)可供复核。测试在 Debian 13、Xvfb、Openbox、Mesa llvmpipe 和 1× 缩放下进行。每张图、每种缓存条件、每版各启动 12 次。前后两组采用 ABBA 与 BAAB，组内每轮对每种条件重复三次。

We measured process launch to a matching pixel marker. TIFF and WebP encode the same 6000 × 4000 image. Two asymmetric markers must both appear at the rotated 4000 × 6000 positions. Peak RSS is the child process high-water mark sampled just after detection. The test checked the executable and picture copies with vmtouch. Cold means zero resident pages for those two files only. No system cache flush was used. Shader reuse is specific to the software renderer.

从启动进程计至像素标记匹配。TIFF 和 WebP 编码同一幅 6000 × 4000 图，两个非对称色块须同时出现在旋转为 4000 × 6000 后的正确位置。峰值 RSS 在匹配后立即读取子进程内存高水位。冷文件仅指程序与图片的临时副本经 vmtouch 确认无驻留页，没有清空系统缓存。着色器复用情况取决于软件渲染器。

| Median ms, before → after / 首图中位毫秒，改动前 → 后 | Cold files, empty shaders / 冷文件、空着色器 | Cold files, reused shaders / 冷文件、复用着色器 | Files and shaders reused / 均复用 | Peak RSS median MiB, cold files and reused shaders / 冷文件、复用着色器的峰值中位 |
| --- | ---: | ---: | ---: | ---: |
| [24 MP TIFF](linux-x86_64/cold-tiff.json) | 934.75 → 887.21 | 342.67 → 197.12 | 304.35 → 180.11 | 242.20 → 214.93 |
| [24 MP WebP](linux-x86_64/cold-webp.json) | 893.16 → 905.15 | 456.58 → 226.12 | 444.17 → 208.97 | 245.42 → 246.40 |
| [1080p JPEG](linux-x86_64/cold-1080.json) | 875.36 → 1,018.84 | 182.40 → 171.71 | 151.00 → 150.37 | 115.97 → 116.23 |
| [8K JPEG](linux-x86_64/cold-8k.json) | 914.39 → 859.98 | 256.08 → 251.02 | 246.52 → 237.63 | 117.22 → 117.78 |

TIFF showed the clearest memory reduction. For WebP the time to a correctly rotated preview fell with reused shaders, while peak RSS was about the same. With an empty shader cache WebP took 11.99 ms longer. These generated images do not predict every camera, codec, GPU or disk.

TIFF 的内存下降最明显。复用着色器时 WebP 显示正确方向的预览明显更快，峰值 RSS 变化很小。着色器缓存为空时，WebP 反而多耗时 11.99 毫秒。这组生成图片不能代表所有相机、编码器、显卡与磁盘。

### Rechecking 1080p · 复查 1080p

The initial 1080p run was 143.48 ms slower with an empty shader cache. In [192 additional launches](linux-x86_64/cold-1080-repeat.json) with four blocks and four repetitions, that condition measured 907.04 → 867.01 ms. We kept every observation. Across both series the median was 887.58 → 881.51 ms, while P95 rose from 1,113.61 to 1,168.25 ms. With reused shaders and cold files the pooled median was 169.74 → 167.10 ms. With both reused it was 146.58 → 150.42 ms. The measurements do not show a consistent JPEG startup gain.

首组 1080p 在空着色器缓存下慢了 143.48 毫秒。按四组、每轮各四次[追加启动 192 次](linux-x86_64/cold-1080-repeat.json)，同一条件结果为 907.04 → 867.01 毫秒。保留全部观测。两批合并后每版每种条件共 44 次。空着色器缓存的中位值为 887.58 → 881.51 毫秒，P95 从 1,113.61 升到 1,168.25 毫秒。复用着色器、冷文件时中位值为 169.74 → 167.10 毫秒，二者均复用时为 146.58 → 150.42 毫秒。JPEG 启动时间未见一致改善。

## First comparison with the published beta · 首次与公开测试版同机对照

**One job failed.** Linux, Windows and the separate audit passed. The [Mac job](https://github.com/wudi341/LumaView/actions/runs/52186263238/job/161375204396) passed application, disk image, native window and 10,000-photo checks. Its first navigation window reported 980 × 653 pixels and the remaining fifteen reported 980 × 656. The comparison rejected the set. We publish no Mac speed comparison for this revision.

**本轮有一项任务失败。** Linux、Windows 和独立仓库审计通过。[Mac 任务](https://github.com/wudi341/LumaView/actions/runs/52186263238/job/161375204396)通过应用、磁盘镜像、原生窗口和万图检查。首次切图窗口为 980 × 653 像素，其余十五次均为 980 × 656。对照脚本拒绝了整组数据，因此本次没有 Mac 性能对比结论。

A is the public Beta 1 binary. B is the [packaged Windows application](windows-x86_64/startup.json) or the [local Linux release-mode binary](linux-x86_64/local-startup.json). The latter has a null CI revision. Its digest matches the candidate in the cold tests. Both comparisons used a 980 × 680 viewport at 1×. Windows used Microsoft Basic Render Driver and Linux used llvmpipe. These runs predate separate gallery warmups.

A 是公开 Beta 1 的程序。B 是 [Windows 成品](windows-x86_64/startup.json)或 [Linux 本地优化程序](linux-x86_64/local-startup.json)。后者的 CI 提交字段为空，二进制摘要与上方冷启动测试的候选程序一致。两组测试的视口均为 980 × 680、缩放 1×。Windows 使用 Microsoft Basic Render Driver，Linux 使用 llvmpipe。两次测量都在加入独立图库预热前完成。

| A → B, ms unless marked / 中位数，未注明均为毫秒 | [Windows samples / 样本](windows-x86_64/beta-comparison.json) | [Linux samples / 样本](linux-x86_64/local-beta-comparison.json) |
| --- | ---: | ---: |
| 1080p JPEG first frame / 首帧 | 72.15 → 69.30 | 110.40 → 112.75 |
| 4K JPEG | 127.30 → 128.90 | 119.20 → 117.00 |
| 8K JPEG | 298.25 → 301.00 | 237.15 → 250.95 |
| 24 MP TIFF | 323.55 → 188.45 | 300.15 → 191.50 |
| 24 MP WebP | 340.65 → 214.95 | 318.60 → 196.00 |
| Mixed gallery, 8K only / 混合图库中的 8K | 173.70 → 40.04 | 143.96 → 63.95 |
| Mixed gallery, idle end MiB / 混合图库静置结束 | 69.78 → 69.15 | 186.01 → 199.14 |
| Consecutive 8K / 连续 8K | 33.12 → 33.12 | 27.77 → 27.74 |
| Consecutive 8K P95 / 连续 8K 的 P95 | 110.48 → 111.49 | 91.74 → 91.81 |

First frame is measured from main to the next frame callback after the first successful photo paint. There are eight launches per build and photo. No cache state was forced. Each build visited 300 numbered photos four times, with no added delay and one timed 8K transition per loop. A separate test used four passes through 32 consecutive 8K files at 100 ms dwell. The small mixed-gallery 8K sample supports further testing. Both 8K launch medians and the mixed Linux idle measurement increased.

首帧从 main 入口计到首次绘图成功后的下一次帧回调。每张启动图每版各 8 次，没有控制缓存状态。混合图库每版 4 轮，每轮 300 张编号图，不额外停留，每轮只有一次 8K 切换计入统计。连续 8K 独立测量，每版 4 轮，每轮 32 张，停留 100 毫秒。混合图库的 8K 样本较少，需结合万图测试判断。两端 8K 启动中位数和 Linux 混合浏览后的静置内存都有上升。

The [follow-up change](https://github.com/wudi341/LumaView/commit/96abe5b4ef501e87dc40c6ff62e27020cd418b4e) keeps one preselected warmup per program outside the timed blocks, including both warmup traces in the report. Every measured viewport must still match.

[后续修复](https://github.com/wudi341/LumaView/commit/96abe5b4ef501e87dc40c6ff62e27020cd418b4e)为两个程序各增加一轮预热，预先约定不参与计时汇总并保存完整原始记录。所有正式测量视口仍须一致。
