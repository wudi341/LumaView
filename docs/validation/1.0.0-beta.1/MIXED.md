# Mixed JPEG folders · 混合分辨率图库

[Baseline 5358352](https://github.com/wudi341/LumaView/commit/535835228decb61bdf87ca4f0e295fd4ef45a956) · [Candidate a929dcc](https://github.com/wudi341/LumaView/commit/a929dccfa1f713070a31b1d12f78b1ffdb6033e0) · [Samples and hashes / 样本与散列](linux-x86_64/mixed.json) · [Procedure / 复测步骤](../../../TESTING.md#mixed-resolution-navigation--混合分辨率切换)

## Finding · 结论

**At 2×, the mixed folder reached a matching preview in 30.69 ms at the median, down from 44.51 ms.** P95 fell from 224.44 to 152.88 ms. Process CPU time per step fell from 154.79 to 120.47 ms and the highest observed peak during forward browsing fell from 416.40 to 329.43 MiB. A settled, full-detail fit can take longer than the first visible preview.

**在 2× 缩放、混合图库中，出现正确预览的中位耗时从 44.51 降至 30.69 毫秒。** P95 从 224.44 降至 152.88 毫秒，每步进程 CPU 时间从 154.79 降至 120.47 毫秒。正向浏览阶段观察到的最高进程峰值从 416.40 降至 329.43 MiB。先显示预览时，最终清晰画面还需等待。

![95th percentile of switching time by album at 2× / 双倍缩放下各类图库切换耗时的第 95 百分位](mixed.svg)

The old viewer used the size of the last photo to select the next preview. A 4K photo followed by 1080p could trigger two reads of the smaller file. A small photo before 8K could also postpone the first pixels by requesting a larger decode. The viewer now checks the incoming JPEG header before choosing an IDCT scale. During fast directional browsing it may use the two existing preview slots ahead, subject to the [cache and worker limits](../../../ARCHITECTURE.md).

旧版用上一张照片的尺寸选择下一张的预览。4K 之后的 1080p 有时会被读取两遍。小图之后打开 8K 时，也可能先解码较大的纹理才出画面。新版从即将解码的 JPEG 头部读取尺寸再选择缩放比例。快速同向浏览时，可以把两个现有预载名额用于前方的图片，仍然受缓存和并行预算限制。

## Conditions · 测量条件

The comparison used two local Linux x86-64 release builds, the same locked dependencies, Debian 13, Xvfb, Openbox, Mesa llvmpipe, a 64 MiB application cache and an isolated 24-bit display. No compilation ran alongside a timed trial. Window size was 980×680 client pixels at 1× and 1960×1360 at 2×. The default CPU affinity allowed five logical CPUs, with the cloud CPU quota set to four cores. Limited runs pinned the viewer and test client to one or two logical CPUs. The X server ran separately.

两份本地 Linux x86-64 Release 构建使用相同依赖锁文件。在 Debian 13、Xvfb、Openbox、Mesa llvmpipe、独立 24 位显示器和 64 MiB 应用缓存下测试。计时期间没有编译任务。客户区在 1× 时为 980×680，在 2× 时为 1960×1360。默认可调度至 5 个逻辑核，云端 CPU 配额为 4 核。受限组把查看器和测试客户端绑定到 1 或 2 个逻辑核，X 服务器另行运行。

Each trial used a new process, a 32-image album and the same 25 ms dwell **after** each successful observation, except for the 100 ms row. XTEST dispatched a right-arrow keystroke. Checks required both the correct filename and the alternating center marker. CPU time includes background prefetch and work during the dwell. Peaks are process-wide high-water marks through forward navigation. Original checksums matched before and after each series. These measurements describe software rendering with reused input files.

每轮为独立进程，图库包含 32 张 JPEG。除单列的 100 毫秒组外，每次确认画面后再停留 25 毫秒。用 XTEST 发送右方向键，核对文件名和交替的中央标记。CPU 时间含后台预载以及停留期间的工作，内存取正向浏览结束前的进程最高值。各系列测试前后原图校验均通过。测试复用输入文件并使用软件渲染。

- **Mixed / 混排** repeats 1080p, 4K, 1080p, 8K.
- **Paired / 成对** repeats 1080p, 1080p, 8K, 8K.
- **Single size / 单一尺寸** keeps every file at the listed size.

1080p is 1920×1080, 4K is 3840×2160 and 8K is 8192×5462. The four-image cycles start at photo0. The first timed step goes to photo1. The mixed generator produced byte-identical images to the same index and resolution in the original three galleries.

每个循环从编号 0 的照片开始，首次计时切到编号 1。混排生成器生成的 32 张图片与原有三组图库中对应尺寸、对应编号的文件逐字节一致。

## Measured changes · 实测变化

The following values pool all individual transitions from each build under the same conditions. Every pair reads **5358352 → a929dcc**. Per-row sample counts are for **each** version. The two machines shown in native CI reports are separate from this local Linux comparison.

以下按相同条件合并每个程序的逐次计时，箭头左侧为 5358352，右侧为 a929dcc。n 为每个版本的切换次数。这个对照在同一台 Linux 云端机器完成，macOS 与 Windows CI 结果另行记录。

| Album / 图库 | Scale / 缩放 | Dwell / 停留 | n | Median / 中位 ms | P95 ms | CPU ms/step | Peak / 峰值 MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Mixed / 混排 | 1× | 25 ms | 192 | 22.30 → 23.93 | 173.49 → 132.25 | 92.29 → 85.73 | 286.20 → 258.91 |
| Mixed / 混排 | 2× | 25 ms | 192 | 44.51 → 30.69 | 224.44 → 152.88 | 154.79 → 120.47 | 416.40 → 329.43 |
| Paired / 成对 | 2× | 25 ms | 192 | 132.15 → 31.59 | 271.19 → 158.43 | 175.21 → 154.69 | 370.57 → 320.80 |
| 1080p | 2× | 25 ms | 192 | 23.39 → 23.20 | 44.50 → 47.39 | 63.91 → 64.27 | 305.35 → 323.07 |
| 4K | 1× | 100 ms | 192 | 13.62 → 12.09 | 40.39 → 31.87 | 66.35 → 63.59 | 279.34 → 280.61 |
| 4K | 2× | 25 ms | 960 | 31.98 → 31.08 | 64.81 → 58.63 | 98.85 → 99.10 | 318.27 → 339.83 |
| 8K | 2× | 25 ms | 192 | 80.37 → 74.00 | 155.81 → 171.81 | 247.50 → 243.96 | 283.26 → 281.46 |

| CPU limit / 逻辑核限制 | Album / 图库 | Scale | n | Median ms | P95 ms | CPU ms/step | Peak MiB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2 | Mixed | 1× | 128 | 23.70 → 27.88 | 176.71 → 159.28 | 86.56 → 87.81 | 248.43 → 238.44 |
| 2 | Mixed | 2× | 128 | 52.59 → 50.92 | 257.74 → 146.81 | 148.36 → 107.19 | 372.40 → 303.46 |
| 2 | 4K | 2× | 128 | 50.92 → 49.24 | 84.39 → 101.25 | 87.89 → 94.06 | 276.67 → 286.55 |
| 1 | Mixed | 1× | 704 | 58.19 → 68.61 | 268.18 → 267.16 | 81.69 → 83.27 | 231.94 → 256.95 |
| 1 | Mixed | 2× | 128 | 110.48 → 72.67 | 370.28 → 306.97 | 131.41 → 106.72 | 381.09 → 305.80 |

**Limits.** The improvement depends on the mix. The 8K-only 2× P95 increased by 16.00 ms. The 4K-only 2× series had a higher maximum RSS. On a single logical CPU at 1× the mixed median rose by 10.42 ms. By incoming resolution the medians in that row were 33.0 → 32.8 ms at 1080p, 74.3 → 74.7 ms at 4K and 240.3 → 241.5 ms at 8K. Half the images belong to the smallest group, so the combined median falls near the boundary of two distributions.

**局限。** 2× 纯 8K 的 P95 增加 16.00 毫秒，2× 纯 4K 的最高 RSS 也有所增加。单核 1× 混排的整体中位数增加 10.42 毫秒。按到达图片尺寸拆分，1080p 为 33.0 → 32.8 毫秒，4K 为 74.3 → 74.7 毫秒，8K 为 240.3 → 241.5 毫秒。小图占一半，整体中位数容易落在两组耗时的交界处。

**Repeated trials.** A is the baseline and B the candidate. The initial order was ABBA with 96 steps per process or 64 for the CPU-limited cases. We repeated two rows where the first P95 rose substantially. On 4K at 2× the first P95 was 59.36 → 73.74 ms. The next 12 processes ran BAAB, ABBA, BAAB with 128 steps each and gave 68.71 → 58.23 ms. For the mixed folder at 1× on one logical CPU, the original 282.79 → 376.64 ms became 259.90 → 259.64 ms over 12 additional processes of 96 steps each. Both batches are in the tables. All 6,656 transitions are in the data file. P95 uses the nearest rank.

**追加验证。** A 为原版，B 为新版。初测顺序为 ABBA，每进程 96 步，限制 CPU 时 64 步。两组 P95 初测上升较多，因此追加 BAAB、ABBA、BAAB 共 12 个进程。2× 纯 4K 初测为 59.36 → 73.74 毫秒，追加每进程 128 步为 68.71 → 58.23 毫秒。单核 1× 混排初测为 282.79 → 376.64 毫秒，追加每进程 96 步为 259.90 → 259.64 毫秒。表中保留并合并两批结果。数据文件共记录 6,656 次切换，P95 采用向上取整的排名。

## After the last keystroke · 松开按键后

A separate 2× test compared the final 192×96 image patch with a fresh direct open. Each version ran five groups of three forward keys and five groups in reverse. Each group allowed three seconds for detail to settle. All 20 final patches matched and stayed correct. The timer below starts **after** confirming the preview. It does not include the navigation latency.

另做 2× 测试。每个版本分别正向、反向各五组，每组三次按键，留三秒观察最终画面。将末张的 192×96 像素区域与直接打开的画面比较，20 组均持续一致。以下从确认预览后开始计时，不含切换本身。

| Extra time until the patch matched / 额外等待 | 5358352 | a929dcc |
| --- | ---: | ---: |
| Median of 10 stops / 10 次停留中位 | 0.30 ms | 413.64 ms |
| Maximum / 最长 | 280.67 ms | 636.82 ms |

The earlier build often delayed the first visible frame until it had full detail. The candidate can show a smaller preview sooner, with a 350 ms pause before requesting a sharper fit. That wait matters when inspecting a specific photo. The native test also compared the complete settled 4K texture against an independent decode after cache invalidation.

此前的程序常在完整细节就绪后才出首帧。新版可以先显示较小预览，连续操作停下 350 毫秒后补全适应窗口的清晰度。用户停下检查某张图片时会感受到这段等待。原生测试另在缓存失效后重新解码，逐字节核对整张 4K 纹理。

## File reads · 文件读取

The native regression reproduced a 1,200-pixel texture with another read pending for a 1,920-pixel JPEG. The candidate showed all 1,920 pixels without queuing a refinement. A file-specific strace with preloading disabled followed the same 753,300-byte input. Two ABBA groups gave 1,637,690 bytes returned per A trial and 753,309 per B trial. An early A observation also returned 818,845 bytes, so the second decode depended on timing. An intermediate local build corrected the fit but still reread the first 64 KiB. The candidate borrows the buffered header for format detection. Nine bytes of read overhead remained. Read-call totals include bytes served from memory.

原生回归复现了 1920 像素宽的 JPEG 先显示宽 1200 的纹理，再排队补读。新版一次显示完整 1920 像素。关闭预载并只跟踪目标文件，实测同一张 753,300 字节的照片。两轮 ABBA 中，A 每次读取 1,637,690 字节，B 每次读取 753,309 字节。早期 A 另有一次仅返回 818,845 字节，说明重复解码与时机有关。中间构建修复了预览尺寸，仍重复读取起始的 64 KiB。新版识别格式时借用已有缓冲区，读取总量仅多 9 字节。读取调用返回值包含从文件页缓存获得的内容。

### Other JPEGs · 其他 JPEG 样本

The nine extra bytes apply to that individual file. In a [separate local experiment](linux-x86_64/jpeg-reads.json), small JPEG decoder rewinds sometimes crossed a 64 KiB buffer boundary and triggered a larger reread. For 32 different 8K files in fit mode, reads returned 589,317,821 bytes for 546,535,820 bytes of input. A prototype retaining eight bytes across refills reduced returned bytes to the input size and positioning calls from 758 to 32. The untraced median rose from 176.71 to 183.21 ms on this group.

That prototype matched the dimensions and aggregate BGRA digests across 448 output frames. The comparison covered fit, double-scale detail, rapid navigation and speculative previews on 32 files each at 1080p, 4K and 8K, plus 805×519 crops from the 4K and 8K sets. In separate runs without strace each decoder ran twice per case in alternating order. Total decode time rose from 70.46 to 72.68 seconds. Three smaller variations also took longer in aggregate. The [prefetch change](PREFETCH.md) keeps the existing reader.

只多读 9 字节是单张样本的结果。另一次本地实验发现，JPEG 解码器的小幅回看有时跨越 64 KiB 缓冲边界，触发较大的重复读取。32 张 8K 适应窗口测试中，输入共 546,535,820 字节，读取调用返回 589,317,821 字节。实验版在填充缓冲时保留前 8 字节，使返回量等于输入总量，定位调用从 758 降到 32 次。关闭跟踪后的解码中位耗时从 176.71 升至 183.21 毫秒。

该实验版共核对 448 张输出，尺寸及分组 BGRA 散列一致。1080p、4K、8K 各 32 张，分别测试普通适应、双倍缩放、连续翻页及额外预取，另对 4K、8K 各做 805×519 像素的局部读取。无跟踪计时按旧、新、新、旧顺序，每种解码器各跑两轮，解码总耗时从 70.46 升至 72.68 秒。另外三种较小规模的变体也出现了累计耗时增加。[本次预载改动](PREFETCH.md)保留现有读取器。
