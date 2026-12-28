# TIFF tiles and 16-bit samples · 分块 TIFF 与 16 位采样

[Viewer change / 代码](https://github.com/wudi341/LumaView/commit/2e3b820893da999765caaf05acb238f4e7b22405) · [Package report / 三端构建](README.md) · [File digests / 文件摘要](linux-x86_64/tiles/manifest.json) · [Data checks / 数据校验](check_tiles.py)

## The failing file · 复现文件

The [2,216-byte chart](../../../../tests/fixtures/rgb/tiled-16.tiff) is a valid, independently encoded TIFF with LZW, horizontal prediction and 16-bit big-endian samples. The right tile stores 144 columns. Only the first 64 belong to the picture. Reading short rows and then skipping their padding could end with an unexpected EOF. The previous Linux package reported that this chart was incomplete or damaged.

[2,216 字节的复现图](../../../../tests/fixtures/rgb/tiled-16.tiff)由独立工具编码，使用 LZW、水平预测和大端 16 位采样。最右侧图块每行存储 144 列，仅前 64 列属于图片。按有效宽度读一行再跳过填充可能提前读到流末尾，之前的 Linux 包会误报图片不完整或损坏。

The new reader decodes at the stored stride and copies only the valid samples. All 128 × 208 pixels after rotation are checked against the two known colors. Tests also check a reduced preview, a crop across the tile boundary and bytes read for crops spanning one, two or four tiles. See the [fixture recipe](../../../../tests/fixtures/README.md), [integration tests](../../../../tests/tiff_tiles.rs) and [reader limits](../../../../ARCHITECTURE.md).

新路径按完整行宽读取，只复制有效像素。转正后逐个核对 128 × 208 个像素和两个已知颜色，另测缩小预览、跨块裁剪，以及读取 1、2、4 个图块时的字节数。参见[生成方法](../../../../tests/fixtures/README.md)、[集成测试](../../../../tests/tiff_tiles.rs)与[读取限制](../../../../ARCHITECTURE.md)。

## Window pixels · 窗口像素

The [reference package](linux-x86_64/tiles/before.json) failed to open three of 15 generated charts. Cases 11, 13 and 14 all use 16-bit LZW tiles. The [local build](linux-x86_64/tiles/local-interop.json) and [new package](linux-x86_64/tiles/packaged-interop.json) each completed 45 visits, one per chart at 1×, 1.25× and 2×. All tests ran inside fresh, disposable X11 desktops. ImageMagick and libtiff encoded the samples. Pillow independently decoded all four corners. Little CMS supplied the reference for the Display P3 patches.

[旧包](linux-x86_64/tiles/before.json)在 15 个样本中有 3 个无法打开，编号 11、13、14 均为 LZW 压缩的 16 位分块图。[本机构建](linux-x86_64/tiles/local-interop.json)和[新包](linux-x86_64/tiles/packaged-interop.json)分别在 1×、1.25×、2× 下完成 45 轮独立 X11 窗口检查。ImageMagick 和 libtiff 编码样本，Pillow 独立读取四角，Display P3 色块使用 Little CMS 作为参考。

Each visit samples four colors and adjacent one-pixel checks at fit, actual size, then fit again. In the two new builds, the largest color difference was one level per channel. Mean green contrast at actual size was 205 of 255 in every trial. Returning to fit restored both the initial samples and the original contrast. In case 9 at 1.25× the old fit contrast went from 2.27 to 85.82 after zooming out. In the new build both readings were 1.27. The original input hashes were checked again after viewing.

每轮分别在适应窗口、原始尺寸、再次适应窗口时取样，检查四个色块和单像素棋盘。两个新构建的最大色差均为每通道 1 级，原始尺寸下相邻绿色值的平均差均为 205，满量程为 255。缩回窗口后初始取样和对比度全部恢复。以第 9 张、1.25× 为例，旧包缩放前后的对比度从 2.27 升至 85.82，新版两次均为 1.27。每轮检查后均复核原图散列。

The [panning test](linux-x86_64/tiles/pan.json) uses a separate 4096 × 2264 chart. Red and blue indicate sensor coordinates. Every adjacent green sample changes by 205. At actual size, XTEST dragged the image between the center and opposite corners before and after clockwise rotation and horizontal and vertical flips. Across 1×, 1.5× and 2×, 114 drags and 36 rectangular samples covered 18,432 pixels. All matched the expected RGB values exactly. The test samples the settled view. It does not inspect each intermediate frame during a drag.

[平移检查](linux-x86_64/tiles/pan.json)使用另一幅 4096 × 2264 图案，红、蓝编码原始横纵坐标，相邻绿色值相差 205。按文件方向转正后，在原始尺寸下以 XTEST 拖动到相对的两个角，再依次顺时针旋转、水平翻转和垂直翻转，逐次复测。1×、1.5×、2× 下共 114 次拖拽、36 个取样区域，18,432 个像素的 RGB 值均与预期完全一致。只检查停稳后的画面，未覆盖拖拽中的每一帧。

## Switching and detail · 切换与原始细节

At 2×, median switching time in the downloaded Linux packages fell from **466 to 228 ms** on the uncompressed RGB8 TIFF and from **1,082 to 702 ms** on the RGB16 Deflate file. Median peak memory through the actual-size check fell from **551 to 224 MiB** and **694 to 232 MiB**, respectively. Switching the 16-bit image could still take 975 ms. The new package reproduced the full line contrast in all 16 measured visits. The previous package reached at most 103.02 of 205.

取回的 Linux 成品在 2× 下，未压缩 RGB8 TIFF 的切换中位数从 **466 降到 228 毫秒**，Deflate 压缩的 RGB16 从 **1,082 降到 702 毫秒**。统计到原始尺寸检查时的峰值内存中位数分别从 **551 降到 224 MiB**、**694 降到 232 MiB**。16 位图最慢一次切换仍需 975 毫秒。新包 16 次正式测量均恢复了完整细线对比度，旧包最高为 103.02，原图为 205。

![8K TIFF timings and memory on Linux / Linux 8K TIFF 切换耗时与峰值内存](tiles.svg)

All measurements used Debian x86-64, Xvfb, Openbox, Mesa llvmpipe and a four-core CPU quota. For each row, A → B compares two builds in the same environment. The first series used optimized local builds [64de5b3](../64de5b3/STRIPS.md) and 2e3b820. The second used verified CI packages [f8a94c9](../f8a94c9/README.md) and 2e3b820. The two A revisions have identical application sources. Both A revisions follow the public Beta 1.

环境为 Debian x86-64、Xvfb、Openbox、Mesa llvmpipe，CPU 配额为四核。每行 A → B 在同一环境比较。第一组用本机优化构建 [64de5b3](../64de5b3/STRIPS.md) 和 2e3b820，第二组用校验后的 CI 成品 [f8a94c9](../f8a94c9/README.md) 和 2e3b820。两个 A 的应用源码相同，均早于本次修复，晚于公开测试版 Beta 1。

Each visit starts with the 24 MP portrait and prefetch disabled. The timer runs from Right until title, position and red center agree. Press 1 and inspect the window two seconds later. Peak RSS covers the process through this point. The line score averages absolute differences between adjacent green values across 64 pixels. The source score is 205. This fixed-time check does not measure time to full detail. Both files and programs were checked between visits.

每轮先打开 2,400 万像素竖图，关闭预载。从发出右方向键事件开始，到标题、序号和红色中心均匹配时停止计时。再按 1，两秒后读取窗口像素，RSS 峰值覆盖进程启动到这一刻。细线分数为 64 个绿色样本间相邻差值绝对值的平均数，原图为 205。这是固定等候时间后的检查，无法据此得出细节就绪的准确耗时。每轮均核对两张图和程序散列。

Each scale starts with one warmup per program, then ABBA and BAAB. Each median has four observations per build. Both files contain the same generated 8192 × 5462 pattern in 256 × 256 tiles. RGB8 is uncompressed. RGB16 uses Deflate with the same eight significant bits of image content. Compare within a row. Depth and compression both vary between files.

每个缩放比例先各预热一次，再按 ABBA、BAAB 执行。每个中位数取自每版四次实测。两张图都是同一幅 8192 × 5462 图案，图块为 256 × 256。RGB8 无压缩，RGB16 使用 Deflate，图案本身仍为 8 位有效精度。两个文件的位深和压缩方式同时变化，请在同一行内比较。

| Files / 数据 | Scale / 缩放 | Switch ms / 切图 | Peak MiB / 峰值 | Lines / 细线 |
| --- | ---: | ---: | ---: | ---: |
| [local 8 bit](linux-x86_64/tiles/local-8.json) | 1× | 439.90 → 139.68 | 503.60 → 145.92 | 50.44 → 205.00 |
| [local 8 bit](linux-x86_64/tiles/local-8.json) | 2× | 498.02 → 246.45 | 541.92 → 225.43 | 52.41 → 205.00 |
| [local 16 bit](linux-x86_64/tiles/local-16.json) | 1× | 1069.89 → 465.37 | 635.61 → 145.55 | 1.05 → 205.00 |
| [local 16 bit](linux-x86_64/tiles/local-16.json) | 2× | 1265.04 → 570.83 | 693.64 → 233.19 | 1.81 → 205.00 |
| [packaged 8 bit](linux-x86_64/tiles/packaged-8.json) | 1× | 322.71 → 154.08 | 504.24 → 142.42 | 99.83 → 205.00 |
| [packaged 8 bit](linux-x86_64/tiles/packaged-8.json) | 2× | 466.21 → 227.83 | 550.64 → 223.74 | 1.81 → 205.00 |
| [packaged 16 bit](linux-x86_64/tiles/packaged-16.json) | 1× | 960.93 → 449.86 | 635.84 → 145.97 | 1.05 → 205.00 |
| [packaged 16 bit](linux-x86_64/tiles/packaged-16.json) | 2× | 1082.28 → 701.99 | 693.72 → 231.67 | 1.81 → 205.00 |

## Launches at 1× · 1× 启动

There are 12 processes per build, file and condition. A run begins before process creation and ends on the first matching center color. The two cold conditions require zero resident pages for temporary copies of the binary and test image, checked with vmtouch. Only those copies receive eviction advice. Libraries and drivers can remain cached. Each empty-shader observation uses a new Mesa cache directory. Median first pixels are shown for all three conditions. The last two columns are P95 and the median high-water mark at detection for cold files with a reused shader cache.

每版、每个文件、每种条件启动 12 个进程，从创建进程前到首次检测到正确中心色。两种冷文件条件都用 vmtouch 验证程序和图像的临时副本驻留页为零。只对这两个副本发出回收建议，系统库和驱动可能仍有缓存。每次空着色器测试使用独立 Mesa 目录。前三列为首图中位耗时，后两列是冷文件复用着色器时的 P95 及首次匹配时的 RSS 峰值中位数。

| Files / 数据 | Cold, empty shaders / 冷文件、空着色器 ms | Cold, reused / 冷文件、复用 ms | Both reused / 均复用 ms | P95 ms | Peak MiB / 峰值 |
| --- | ---: | ---: | ---: | ---: | ---: |
| [local 8 bit](linux-x86_64/tiles/local-8-cold.json) | 1069.79 → 982.21 | 339.27 → 212.10 | 298.97 → 185.40 | 864.21 → 563.91 | 360.69 → 118.66 |
| [local 16 bit](linux-x86_64/tiles/local-16-cold.json) | 1199.80 → 991.97 | 954.04 → 510.08 | 958.49 → 475.18 | 1439.52 → 980.11 | 633.13 → 140.27 |
| [packaged 8 bit](linux-x86_64/tiles/packaged-8-cold.json) | 1057.97 → 1066.85 | 333.58 → 224.86 | 425.41 → 186.25 | 611.78 → 639.43 | 358.03 → 118.53 |
| [packaged 16 bit](linux-x86_64/tiles/packaged-16-cold.json) | 1210.25 → 1190.40 | 862.83 → 538.46 | 780.80 → 463.67 | 1442.05 → 747.29 | 626.34 → 140.20 |

For the packaged RGB8 file, first pixels with cold files and an empty shader cache took 8.88 ms longer. With the shader cache reused, its median improved but P95 rose by 27.65 ms. There are only 12 samples per condition, so P95 here is the slowest observation. For RGB16 with cold files and reused shaders, both the median and the slowest observation improved.

成品测试中，RGB8 在冷文件、空着色器条件下首图中位耗时增加了 8.88 毫秒。复用着色器缓存后中位数下降，P95 上升了 27.65 毫秒。每组仅 12 个样本，这里的 P95 即最慢一次。RGB16 在冷文件、复用着色器时，中位数和最慢一次的耗时均下降。

## Reproduction · 复测

Run from the checkout root on a fresh, isolated 24-bit X11 desktop at least 2560 × 1600. Use Python 3.11 or newer with python-xlib and Pillow with libtiff and Little CMS. The recorded run used Pillow 11.1.0, ImageMagick 7.1.1-43 Q16, libtiff 4.7.0 and Little CMS 2.16. Install vmtouch for cold tests. Choose trusted A and B programs and verify their own SHA-256 values. Keep builds and unrelated loads off this desktop while timing.

从仓库根目录启动，使用隔离的 24 位 X11 桌面，至少 2560 × 1600。需要 Python 3.11 或更新版本、python-xlib 与支持 libtiff 和 Little CMS 的 Pillow。记录使用 Pillow 11.1.0、ImageMagick 7.1.1-43 Q16、libtiff 4.7.0 与 Little CMS 2.16。冷启动检查另需 vmtouch。为可信程序 A、B 分别核对可执行文件 SHA-256。计时期间避免编译和其他负载。

```bash
cargo build --locked --release --example measure --example profile_chart
report=docs/validation/1.0.0-beta.2/2e3b820
export MAGICK_THREAD_LIMIT=1
python3 "$report/tiff_interop.py" --viewer "$BINARY_B" --sha256 "$SHA_B" > target/interop.json
python3 "$report/tiff_pan.py" --viewer "$BINARY_B" --sha256 "$SHA_B" > target/pan.json
args=(--baseline "$BINARY_A" --baseline-sha256 "$SHA_A"
      --candidate "$BINARY_B" --candidate-sha256 "$SHA_B")
for bits in 8 16; do
  python3 "$report/tiff_benchmark.py" "${args[@]}" --bits "$bits" > "target/switch-$bits.json"
  python3 "$report/tiff_benchmark.py" "${args[@]}" --bits "$bits" --cold > "target/cold-$bits.json"
done
python3 "$report/check_tiles.py"
```

The last command rechecks the archived samples and prints both tables. The interoperability command exits with an error on A after printing the three launch failures. ImageMagick warned about the predictor field on the uncompressed source. The generator verified the decoded RGB8 digest after each conversion. Camera image sets, optional codecs and physical GPU behavior need [separate acceptance](../../../ACCEPTANCE.en.md).

最后一条命令复核归档数据并打印两张表。对 A 运行兼容性检查会先输出三项打开失败的记录再以错误退出。ImageMagick 读取未压缩源图时提示预测器标签警告，生成程序每次转换都核对了完整 RGB8 解码摘要。相机素材、可选编解码器及实体显卡仍需[另行验收](../../../ACCEPTANCE.md)。
