# Large TIFFs at fit and actual size · 大幅 TIFF 的预览和原始细节

[Change / 改动](https://github.com/wudi341/LumaView/commit/ab3f00c4f4f569d58c29d3fc4ebca90e450ab374) · [Reproduction / 复测](../../../../TESTING.md) · [Digests / 程序与图像摘要](linux-x86_64/strips/manifest.json)

These are local optimized builds of [3208c00](../3208c00/README.md) and [64de5b3](https://github.com/wudi341/LumaView/commit/64de5b34b8b9ab456ffae6cf1fe91b55cdb8f69a), labeled A and B. Both have the earlier EXIF preview fix. B streams supported RGB8 TIFF strips and sums whole opaque RGB pixels before applying area weights. This also changes the cost of some PNG previews. The published Beta 1 is a separate build.

A、B 为本地优化构建 [3208c00](../3208c00/README.md) 和 [64de5b3](https://github.com/wudi341/LumaView/commit/64de5b34b8b9ab456ffae6cf1fe91b55cdb8f69a)，均已包含上轮 EXIF 预览修复。B 按条带读取支持的 RGB8 TIFF，缩小时先累加完全覆盖的不透明 RGB 像素，再计算面积权重。此改动也会影响部分 PNG 预览开销。公开的 Beta 1 是另一个构建。

## Switching and zoom · 切图和缩放

![Time to switch and peak memory at both scales / 两档缩放的切图时间和峰值内存](switching.svg)

On a dedicated Linux X11 display, open a 24 MP portrait TIFF, press Right to switch to an 8192 × 5462 TIFF and wait for the title, position and center pixels to agree. Press 1. After two seconds, read the pixels at the fine lines, return to fit, then navigate back to the two portrait markers. Each trial uses a fresh process. Each scale has two warmups followed by ABBA, BAAB. Medians below cover four measured trials per build per scale. All image hashes were checked after every visit.

在独立 Linux X11 桌面打开 2,400 万像素 TIFF 竖图，按右键切到 8192 × 5462 的 TIFF 横图，等待标题、序号和画面中央像素全部相符。按 1，等待两秒后读取细线像素，恢复适应窗口，切回竖图并确认两个方向标记。每轮启动新进程，每档先预热两个程序，再依 ABBA、BAAB 测量。下表每版每档取 4 次测量的中位数。每轮结束复核两张原图的摘要。

| [Isolated measurements / 独立复测](linux-x86_64/strips/tiff-isolated.json) · A → B | 1× · 980 × 680 | 2× · 1960 × 1360 |
| --- | ---: | ---: |
| Arrow to 8K pixels and title, ms / 右键至 8K 画面与标题 | 409.70 → 115.46 | 693.51 → 286.75 |
| Return to portrait, ms / 切回竖图 | 27.56 → 24.77 | 51.08 → 46.60 |
| Peak through fit, MiB / 适应窗口时的进程高水位 | 370.88 → 123.30 | 412.58 → 186.92 |
| Peak through actual size, MiB / 原始尺寸时的进程高水位 | 494.60 → 138.74 | 545.78 → 221.16 |
| Adjacent green differences / 相邻绿色通道平均差值 | 50.44 → 205.00 | 52.41 → 205.00 |

The 64 sampled pixels alternate between 25 and 230 in the source. B reached the expected difference of 205 at actual size in all eight measured visits. A never exceeded 104 after two seconds. The clearest change is that B can show the fine lines even when the whole image cannot fit in a single full-resolution texture. The slowest 2× switch still took 599 ms on B. Repeated appearances may be served by the cache. Both source files exceed the 32 MiB speculative TIFF limit.

原图采样区域的 64 个像素在 25 与 230 之间交替。B 的 8 次正式测量均在原始尺寸达到预期差值 205，A 在两秒后均未超过 104。整幅图无法放入单张原始分辨率纹理时，B 仍可显示细线。B 在 2× 下最慢一次切换仍需 599 毫秒。切回已浏览过的图片可能命中缓存。两张原图均超过 TIFF 预载的 32 MiB 文件上限。

An [earlier complete series](linux-x86_64/strips/tiff-switching.json) overlapped with a local source scan. We retained it separately and repeated the entire experiment without that scan. Neither series controls the OS file cache. Memory is the process high-water mark in `/proc`, including the software renderer.

[第一批完整数据](linux-x86_64/strips/tiff-switching.json)有部分时间与本地源码检查重叠，单独保留。上表来自停止检查后完整重跑的数据。两批都未控制操作系统文件缓存。内存取自 `/proc` 的进程高水位，包含软件渲染器。

## Time to first matching pixels · 首次显示正确画面

Debian 13, Rust 1.101.0, four CPU quota, Xvfb with Openbox and Mesa llvmpipe. All measurements below used a 1× display. The clock starts before creating the process. The probe matches both asymmetric portrait markers or the chart's red center. Each trial uses temporary program and image copies. Cold files require zero resident pages for both, verified with vmtouch. Only these copies are eligible for eviction. The shader directory is private to the experiment.

Debian 13，Rust 1.101.0，4 个 CPU 配额，Xvfb、Openbox 与 Mesa llvmpipe，以下均为 1×。从创建进程前计时，等到竖图两个非对称标记都匹配，或横图中央红块匹配。每轮使用程序和图像的临时副本。冷文件要求两份副本的驻留页均为零，由 vmtouch 核对。只对这两个副本给出回收缓存建议，着色器目录为实验独享。

| Median ms / 中位毫秒 · A → B | Cold files, empty shaders / 冷文件、空着色器 | Cold files, reused shaders / 冷文件、复用着色器 | Both reused / 均复用 | Peak MiB¹ / 峰值中位 | n² |
| --- | ---: | ---: | ---: | ---: | ---: |
| [24 MP TIFF](linux-x86_64/strips/tiff-final.json) | 939.77 → 982.11 | 207.10 → 177.03 | 195.89 → 155.57 | 214.90 → 110.84 | 32 |
| [8K TIFF](linux-x86_64/strips/chart-tiff-final.json) | 1,056.54 → 1,058.14 | 333.05 → 191.47 | 320.97 → 194.17 | 343.17 → 113.80 | 12 |
| [8K PNG](linux-x86_64/strips/chart-png-final.json) | 1,028.28 → 1,060.53 | 548.02 → 486.04 | 475.75 → 374.32 | 137.21 → 136.68 | 12 |

¹ Process high-water mark at detection with cold files and reused shaders. ² Per build per condition, 336 launches across the three images. With cold files and reused shaders, the 24 MP P95 fell from 368.68 to 255.73 ms. With an empty shader cache, **all three medians increased**. We cannot separate shader compilation from other startup costs here. These are software-rendered observations on generated files.

¹ 冷文件、复用着色器时，画面匹配瞬间读取的进程内存高水位。² 每版每种条件的样本量，三张图合计启动 336 次。冷文件、复用着色器时，24 MP 竖图的 P95 从 368.68 降至 255.73 毫秒。着色器缓存为空时，**三项中位数均有上升**。本实验无法把着色器编译与其他启动开销分开。所有数据均来自软件渲染和生成图。

The [first strip prototype](linux-x86_64/strips/tiff-initial.json) and [RGB filter experiment](linux-x86_64/strips/tiff-weighted.json) account for another 144 launches. These intermediate binaries have hashes but no matching published revision. They are excluded from the table. The first prototype reduced memory but took 205.77 ms against 202.56 ms with cold files and reused shaders.

[首个条带原型](linux-x86_64/strips/tiff-initial.json)及 [RGB 滤波实验](linux-x86_64/strips/tiff-weighted.json)共另有 144 次启动。这两个中间程序保留了散列，没有单独的发布提交。上表不包含这两组。首个原型减少了内存开销，但冷文件、复用着色器时首图从 202.56 增至 205.77 毫秒。

## Reproduce · 复测

Build both revisions in separate target directories. Use the examples from B and independently verify both binaries. In an isolated 2560 × 1600 X11 session with XTEST, a window manager and python-xlib, run the [switching script](tiff_switch.py) from this directory. The cold tests in [TESTING.md](../../../../TESTING.md) use four blocks and four repetitions for the portrait and two blocks and three repetitions for each landscape chart.

为两次提交分别使用独立的构建目录。使用 B 的示例程序，独立核验两个查看器。在具备 XTEST、窗口管理器和 python-xlib 的独立 2560 × 1600 X11 图形会话中，从本目录运行[切图脚本](tiff_switch.py)。[冷启动步骤](../../../../TESTING.md)中，竖图采用四组、每轮四次，两种横图各采用两组、每轮三次。

```bash
python3 tiff_switch.py --baseline "$BASE" --baseline-sha256 "$BASE_SHA" \
  --candidate "$NEXT" --candidate-sha256 "$NEXT_SHA" >tiff-observations.json
```
