# Preloading small JPEGs · 小图预载

[Prior finding / 问题复现](MEMORY-RECHECK.md) · [Four main trials / 四轮数据](linux-x86_64/preload-acceptance.json) · [Reproduction / 复测](../../../TESTING.md#linux-resident-memory--linux-常驻内存) · [Platform scope / 平台范围](CROSS-CHECKS.md)

[Separate Linux archive, startup and 8K measurements / 独立 Linux 包、启动和 8K 实测](linux-x86_64/local-preload/README.md)

**Peak memory fell by 26.3% and 24.4% in two paired ten-thousand-image runs.** The second pair had nearly the same median switching time, 7.22 and 7.30 ms. These are local Linux Release builds. The [a929dcc downloads](a929dcc/README.md) predate the change.

**两对万图测试中，内存峰值分别降低 26.3% 和 24.4%。** 第二对切换中位耗时接近，分别为 7.22 与 7.30 毫秒。两版均为 Linux 本地 Release 构建。[a929dcc 下载包](a929dcc/README.md)尚未包含本次优化。

![Resident memory across four Linux sessions / 四轮 Linux 浏览常驻内存](preload-acceptance.svg)

## Policy · 调度规则

The first neighbor still starts early when browsing JPEGs rapidly in one direction. If the current JPEG is at most 1,024 pixels on its long edge, the worker checks the file two steps ahead. For files up to 256 KiB, it leaves decoding until that image is the next neighbor. For larger files, it reuses the file stamp for the first cache lookup. The decoder checks the file again after waiting for a slot. File size cannot override the header, the memory budget or a direct request. A very compressible large photo can still be delayed by this heuristic.

连续同向浏览 JPEG 时，紧邻图片仍可立即预取。若当前图长边至多 1024 像素，后台工作线程检查前方第二张的文件大小。文件至多 256 KiB 时，等它成为下一张再提前解码。较大文件则沿用刚读取的文件标识查询缓存，在取得解码名额后复查。文件大小只决定预取时机。解码尺寸、内存限制和用户主动打开均不受此阈值影响。压缩率很高的大图也可能被推迟一张。

## Ten thousand images · 万图长测

Each build ran twice in a fresh process on the same Xvfb display with Openbox and llvmpipe. The order was original, changed, changed, original. The JSON labels the changed binary `release`. Each pass used the same 10,000 JPEGs, 9,600 of which were 640×400. The 25 ms dwell followed a matching filename, position and 14-bit window marker. CPU time includes work during the dwell. Peak is the kernel high-water mark. Idle RSS was measured after 60 seconds. All memory values are MiB.

在同一 Xvfb 显示器、Openbox 和 llvmpipe 下，按旧、新、新、旧顺序分别启动独立进程。JSON 中 `release` 表示本地新版。四轮均使用同一万张 JPEG，其中 9600 张为 640×400。每次确认文件名、目录位置及 14 位窗口像素编号后停留 25 毫秒。CPU 时间包含停留时的预取工作。峰值用内核记录，空闲 RSS 取静置 60 秒后的值。内存单位为 MiB。

| # | Build | Median ms | P95 ms | Slowest ms | CPU s | Peak | Idle RSS | Idle CPU |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | Original / 旧 | 9.156 | 26.465 | 281.867 | 148.11 | 408.89 | 303.87 | 0.499% |
| 2 | Changed / 新 | 7.494 | 24.274 | 191.012 | 137.13 | 301.20 | 246.89 | 0.466% |
| 3 | Changed / 新 | 7.300 | 23.956 | 169.341 | 135.26 | 283.20 | 235.28 | 0.433% |
| 4 | Original / 旧 | 7.223 | 23.751 | 190.447 | 136.39 | 374.38 | 271.62 | 0.450% |

Idle RSS fell by 56.98 and 36.34 MiB in the two pairs. Every navigation sample showed 25 descriptors, 40 threads and zero swap. Each session wrapped to the first file and passed a navigation check after idle. All four idle periods had zero damage events with working positive controls. The original file hashes matched after every pass. The timing comparison has only two fresh processes per build. It cannot establish a small speed difference or predict GPU memory on hardware.

两对测试静置后的 RSS 分别下降 56.98 和 36.34 MiB。每 250 次切换采样一次，均为 25 个文件描述符、40 个线程，未报告交换占用。每轮都回到首张，静置后继续前进的检查也通过。四次空闲期间均未检测到重绘，前后对照操作均触发事件。原图散列每轮复核一致。每版只有两个独立进程样本，不能据此认定细微速度差异或推断实体显存。

## How the rule was chosen · 选型依据

1. The [first experiment](linux-x86_64/preload-screening.json) started only one forward job after any small image. It reduced peaks from 438.73 and 357.29 to 284.31 and 287.18 MiB. In a [separate 32-photo test](linux-x86_64/preload-cutoff.json) at 2×, two small photos followed by 4K and 8K raised the 8K median from 116.60 to 158.66 ms. We rejected this rule.
2. [Four more long runs](linux-x86_64/preload-strategies.json) compared checking the second file's size (`hint`) with waiting for four consecutive small images (`streak`). Peaks were between 280.62 and 283.86 MiB. In a [64-photo comparison](linux-x86_64/preload-64.json) with seven small files before each 8K file, the 2× median for those 8K steps was 126.52 ms with the size check and 169.55 ms with the streak rule. The size check used more CPU in some other patterns.
3. The [next experiment](linux-x86_64/preload-final.json) reused the existing file stamp. A second job that never started can no longer displace a new first neighbor. The main measurements above used a separate project build with the original decoder.

第一种策略遇到小图就只向前预取一张，峰值明显下降，但在两张小图后接 4K、8K 的循环中，2× 下 8K 等待中位数从 116.60 升至 158.66 毫秒，故未采用。第二组对照中，按文件大小判断和累计四张小图再调整的峰值都在 280.62 到 283.86 MiB 之间。遇到七张小图后接 8K 时，按文件大小判断的 2× 大图中位耗时为 126.52 毫秒，另一种为 169.55 毫秒。部分其他排列中，文件大小方案需要更多 CPU。最终方案复用首次查询的文件标识，确保未启动的第二项不会占据后续紧邻位置。上表使用保留原解码器的独立项目构建。

## Mixed folders · 混合目录

[2,048 timed changes / 逐次记录](linux-x86_64/preload-release.json) · [18 file traces / 定向读取统计](linux-x86_64/preload-reads.json)

Each row pools two processes per build, 128 steps per version. The columns show median and P95 in milliseconds for all transitions, then the median for 8K transitions alone. The input pattern repeats in each folder. S denotes a 640×400 JPEG. Each process navigated 64 different files once with a 25 ms dwell, wrapped and checked the selection after reversing. Every timed step required both the expected title and a visible marker. All input hashes matched.

每行每版两次独立进程，共 128 步。前两列为全部切换的中位与 P95，最后两列单列 8K 切换中位数，单位毫秒。S 表示 640×400 的 JPEG，按表中排列循环。每轮浏览 64 份不同文件，逐一确认标题和画面标记后停留 25 毫秒，回到首图后再验证反向操作。原图散列均一致。

| Sequence / 顺序 | Scale | Original | Changed | Original 8K | Changed 8K |
| --- | ---: | ---: | ---: | ---: | ---: |
| S, 4K, S, 8K | 2× | 32.25 / 155.66 | 30.35 / 149.88 | 124.99 | 122.55 |
| S, S, 4K, 8K | 2× | 27.70 / 124.26 | 27.12 / 122.18 | 114.72 | 114.64 |
| 3 S, 8K | 2× | 24.07 / 138.72 | 25.22 / 142.30 | 124.09 | 126.15 |
| 7 S, 8K | 2× | 22.97 / 126.59 | 22.89 / 138.41 | 126.22 | 133.51 |
| S, 4K, S, 8K | 1× | 20.54 / 141.06 | 20.47 / 152.85 | 130.19 | 135.13 |
| S, S, 4K, 8K | 1× | 20.62 / 133.82 | 22.50 / 139.59 | 124.85 | 130.80 |
| 3 S, 8K | 1× | 19.75 / 136.79 | 20.15 / 147.75 | 131.97 | 134.54 |
| 7 S, 8K | 1× | 12.12 / 135.82 | 19.95 / 134.75 | 135.14 | 133.91 |

Some mixed folders were slower. The largest median increase was 7.83 ms at 1× after seven small images, while the median for the 8K steps in that row decreased by 1.23 ms. At 2× in the same layout the overall P95 increased by 11.82 ms. The main reason to retain the change is the reduction in peak and idle memory over long sessions.

部分混合目录更慢。七张小图后接 8K 的排列在 1× 下总体中位数增加 7.83 毫秒，同组 8K 步骤的中位数则降低 1.23 毫秒。相同排列在 2× 下总体 P95 增加 11.82 毫秒。保留该改动的主要依据是长时间浏览的峰值及静置内存降低。

We repeated the seven-small, one-8K pattern for [another 1,536 transitions](linux-x86_64/preload-repeat.json). Combining all four series gives 512 transitions for each build at each scale, including 64 arrivals at an 8K photo. Every 1× series had a higher overall median in the changed build. The aggregate 8K median changed little at 1×, while the 8K P95 increased. At 2× the 8K median increased and P95 decreased. These results include slow frames.

七张小图接一张 8K 的排列[另测 1,536 次](linux-x86_64/preload-repeat.json)。合并四组对照后，每版每个比例 512 步，其中 64 步进入 8K。1× 的四组中，新版总体中位数都更高。单看 8K，1× 下中位数相近而 P95 增加，2× 下中位数增加而 P95 下降。数据保留全部慢帧。

| Scale | All median ms / 总体中位 | All P95 ms | 8K median ms | 8K P95 ms |
| --- | ---: | ---: | ---: | ---: |
| 1× | 10.22 → 15.46 | 139.79 → 141.66 | 136.12 → 136.61 | 169.79 → 245.52 |
| 2× | 22.76 → 22.98 | 136.50 → 141.51 | 126.61 → 136.93 | 225.42 → 170.66 |

One [further trial](linux-x86_64/preload-extra-slot.json) applied the size check only to the extra decoder, allowing the regular worker to read the second small file behind a promoted preview. Across three 1× repeats of the seven-small pattern, the overall median changed from 18.37 to 17.79 ms. In the two-small, 4K, 8K pattern at 2×, the median for 8K arrivals rose from 116.71 to 132.57 ms. We kept the original size check on the second job regardless of which worker runs it. These separate runs should only be compared within their own pairs.

[追加的 2,048 步实验](linux-x86_64/preload-extra-slot.json)只对额外解码器做大小判断，允许普通工作线程在已接手的预览之后继续预取小图。七张小图后接 8K 的三组 1× 复测中，总体中位数从 18.37 变为 17.79 毫秒。但在两张小图后接 4K、8K 的 2× 排列中，8K 中位从 116.71 升到 132.57 毫秒。因此仍按前方第二个任务筛选，无论它使用哪个工作线程。各轮只在本组内对照。

### When the next file is read · 提前读取时机

In independent eight-file trials we traced reads of photo4 only. After two quick steps, we waited 210 ms at photo2 and again at photo3 before selecting photo4. At both scales the 640×400 target moved from two files ahead to one. Read calls for the 81,707-byte file returned 81,716 bytes before selection. The new build made one extra metadata call for the skipped job. The 1080p, 4K and 8K targets all began reading at photo2 in both builds, with identical read totals and counts of the selected metadata calls. Turning prefetch off moved all reads to selection. Each final 192×96 patch matched a separate direct open.

独立八图测试只追踪编号 4 的文件。快速前进两次后，在编号 2 和 3 各停留 210 毫秒。两档缩放下，640×400 文件由提前两张变为提前一张，文件大小 81,707 字节，选中前的读取调用共返回 81,716 字节。跳过的任务多做了一次属性查询。1080p、4K、8K 都在显示编号 2 时开始读取，新旧两版返回的总字节数与所跟踪的属性查询次数相同。关闭预取后，读取均发生在选中时。最终取样的 192×96 区域均与单独打开一致。

## Reproduction notes · 复测要点

The distribution regression, local screening and final project comparison are separate series. Use both executable hashes and the gallery identifier to distinguish them. The Linux memory probe counts process pages, including allocator and renderer memory. An application cache budget of 64 MiB does not cap total RSS. The developer experiments did not modify the installed allocator configuration.

分发包问题复现、临时策略筛选和最终项目对照为独立系列。可执行文件散列和图库标识用于区分各轮。Linux 进程常驻页包含分配器和渲染器占用。64 MiB 的应用缓存预算只适用于该缓存。实验未更改系统分配器配置。

For the 64-image trials, generate 128 numbered scenes with the `--endurance 128` option of `measure` and the large-photo sets with `--galleries`. In a new `browse` directory number files `photo0.jpg` to `photo63.jpg`. For a small image at index i use scene i unless i is divisible by 25, in which case use scene i + 64. For each larger size take unused files of that size in ascending order with the same index parity as the destination. Compare the ordered SHA-256 values with the JSON. Run `scripts/bench_large_x11.py` on the parent directory with `--steps 64 --dwell .025 --cache-mib 64 --damage` at both scales. Repeat in original, changed, changed, original order.

64 张对照使用 `measure --endurance 128` 的编号图库及 `measure --galleries` 的大图，均使用独立的新目录。把图片按表排列为 `browse/photo0.jpg` 至 `browse/photo63.jpg`。小图取相同编号的 scene 文件，编号为 25 的倍数时改取编号加 64。大图按对应尺寸、相同奇偶性从小到大依次取用。同 JSON 中的有序散列核对，在两档缩放下按旧、新、新、旧顺序运行上述脚本。
