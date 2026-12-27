# Linux memory in small-photo folders · Linux 小图目录的内存表现

[Older package 5358352 / 上一版](5358352/README.md) · [Package a929dcc / 候选版本](a929dcc/README.md) · [Process samples / 进程采样](linux-x86_64/memory-recheck.json) · [Large-photo comparison / 大图对照](MIXED.md)

[Follow-up change and four paired measurements / 后续预载修正与四轮对照](PREFETCH.md)

**Both default runs of a929dcc reached a higher peak.** In a folder with 9,600 small photos and 400 larger ones, the older package peaked at about 282 MiB twice. The new package reached 402 and 435 MiB. The difference was still visible after a minute at rest. In the second pair both builds reached a median near 7.2 ms, so this workload does not establish a consistent latency advantage.

**a929dcc 在两轮默认设置下都出现了更高的内存峰值。** 图库中有 9,600 张小图和 400 张大图。上版两次约为 282 MiB，新版分别达到 402 和 435 MiB。静置一分钟后仍有明显差距。第二对测试中两版切换中位数均约 7.2 毫秒，这类图库未显示稳定的速度优势。

![Total and anonymous RSS every 250 steps, grouped by setting / 按设置对照每 250 步的总常驻内存和匿名常驻内存](memory-recheck.svg)

## Measurements · 实测

Rows follow launch order. Each process completed 10,000 changes, wrapped to the first image and passed a post-idle navigation check. Timing starts at the arrow key and ends with the matching title, position and numbered client pixels. The CPU column counts process seconds over the whole navigation phase, including the 25 ms dwell after each observation. Memory is in MiB. The last two columns report anonymous RSS at the end of the idle interval and idle CPU as a percentage of one logical core.

按启动顺序列出，每轮完成 10,000 次切换，回到首图，静置后再检查一次导航。计时从派发方向键到标题、目录位置和窗口编号像素都匹配。CPU 秒数统计整个浏览阶段，含每次观察后 25 毫秒的停留。内存单位均为 MiB。最后两列是静置结束时的匿名常驻内存和静置期间占单个逻辑核的百分比。

| # | Build | Change / 对照 | Median ms | P95 ms | CPU s | Peak / 峰值 | Idle RSS / 静置前后 | Anon | Idle CPU |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 5358352 | Default | 9.67 | 25.28 | 136.46 | 281.95 | 252.25 → 218.48 | 126.82 | 0.433% |
| 2 | a929dcc | Default | 7.20 | 23.47 | 132.44 | 401.98 | 312.39 → 302.00 | 208.27 | 0.499% |
| 3 | a929dcc | Two arenas | 7.31 | 23.60 | 130.28 | 299.37 | 282.66 → 282.34 | 189.12 | 0.499% |
| 4 | a929dcc | Prefetch off | 20.70 | 29.11 | 128.74 | 270.19 | 258.68 → 258.16 | 164.79 | 0.416% |
| 5 | a929dcc | Default | 7.14 | 23.53 | 128.92 | 434.75 | 374.73 → 374.59 | 279.82 | 0.466% |
| 6 | 5358352 | Default | 7.19 | 23.84 | 133.71 | 281.92 | 264.41 → 238.97 | 146.01 | 0.483% |

Every 250th step had 25 file descriptors and 40 threads, with no reported swap. All six idle periods had zero XDamage events. Opening the information panel before the pause and advancing after it each generated one event. All 10,000 source hashes matched after every trial.

每 250 步采样一次，全部 240 次采样均为 25 个文件描述符、40 个线程，未报告交换占用。六轮静置均未检测到 XDamage 事件。静置前打开信息面板、静置后前进一张，各产生一次事件。每轮结束后 10,000 份原图散列均保持一致。

## Interpretation · 分析

The main difference was in anonymous pages. At the end of the four default trials, file-backed RSS ranged from 64.86 to 67.61 MiB and shared RSS from 26.80 to 27.17 MiB. Anonymous RSS ranged from 126.82 to 146.01 MiB for the older package and from 208.27 to 279.82 MiB for the candidate. Linux counts allocator pages, worker storage and other buffers in that category. It cannot identify the owners of those pages. The application cache has a separate 64 MiB budget.

主要差异来自匿名页。四轮默认设置在静置结束时，文件常驻页为 64.86 至 67.61 MiB，共享页为 26.80 至 27.17 MiB。旧版匿名页为 126.82 至 146.01 MiB，新版为 208.27 至 279.82 MiB。这一类别包含分配器保留的页、工作线程分配及其他缓冲，单凭系统统计无法确认归属。应用的图片缓存另有 64 MiB 预算。

- For run 3 only, the viewer received `MALLOC_ARENA_MAX=2`. The lower peak came with 111.88 MiB of resident pages in the main heap after idle, compared with 39.62 and 40.87 MiB for the two default candidate sessions. This setting also changed where pages were accounted for.
- For run 4 only, the temporary preferences disabled prefetch. Peak RSS dropped, while the median wait increased to 20.70 ms. Disabling all preloads sacrifices responsiveness.
- Each diagnostic setting has a single observation. No allocator setting was installed or added to the application. These measurements do not establish an unbounded leak. Long sessions on other renderers and operating systems still need independent testing.

第 3 轮仅对查看器子进程设置 `MALLOC_ARENA_MAX=2`。峰值下降，静置后主堆仍驻留 111.88 MiB，默认两轮为 39.62 和 40.87 MiB，内存分布也受到影响。第 4 轮仅在临时设置中关闭预载。峰值降低，切换中位等待升至 20.70 毫秒。两项诊断各测一次，均未改动系统或分发配置。现有数据无法证明发生了无界泄漏。其他渲染后端和操作系统需要分别做长测。

## Method · 方法

Use the [numbered JPEG generator and X11 procedure](../../../TESTING.md#万图持续浏览). The six processes ran sequentially on Debian 13 x86-64, glibc 2.41, Xvfb, Openbox and Mesa llvmpipe, with a 980×680 client area. Each viewer used fresh configuration, state and cache directories. Both executables came from verified release archives. SHA-256 in the data identifies each executable and the concatenated binary JPEG digests. Hashing the inputs warms the file cache. No builds or other benchmarks ran during timed navigation.

使用[编号 JPEG 生成器与独立 X11 会话](../../../TESTING.md#万图持续浏览)。系统为 Debian 13 x86-64、glibc 2.41、Xvfb、Openbox 和 Mesa llvmpipe，客户区 980×680。六个进程逐个启动，分别使用独立的新配置、状态和缓存目录。两份可执行文件均从核验过的归档中解压。数据记录程序散列及按序拼接的二进制图片摘要的 SHA-256。读取散列会预热文件缓存。计时期间没有同时运行编译或其他性能测试。

The parent sampled its own child every 250 steps and at both ends of the 60-second idle interval. The chart uses the kernel's `VmRSS` and `RssAnon`. Its peak labels use `VmHWM`, which can exceed every point on the curve. The data file also records selected RSS totals for `[heap]` and unnamed mappings from `smaps`. They overlap the process counters and must not be added to them. No memory addresses or mapping paths are included.

父进程仅采样自己的查看器子进程，每 250 步记录一次，并记录静置 60 秒前后的状态。曲线取内核的 `VmRSS` 与 `RssAnon`，峰值使用 `VmHWM`，可以高于所有采样点。数据中另列出 `smaps` 的 `[heap]` 和无名映射常驻页合计，其范围与前述数字重叠，不能相加。记录不含内存地址或映射路径。
