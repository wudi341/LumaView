# Memory while browsing · 连续浏览内存

[Source / 源码](https://github.com/wudi341/LumaView/commit/dd81cad759092663852876487952dbe065f9935b) · [CI run / 工作流](https://github.com/wudi341/LumaView/actions/runs/52089689444) · [Test procedure / 复测方法](../../../TESTING.md#gpu-readback-control)

## What is measured · 计量范围

For each optimized native test session we opened 10,000 distinct, numbered JPEGs, returned to the first image and verified the original file hashes. The diagnostics record the LRU cost in bytes and track decoded base images using weak references. Every 100 steps they discard expired references and sum the charged capacities of the remaining images. The two counters overlap. The live estimate excludes work in progress, metadata outside the charge, GPU objects, framework buffers and memory held by the allocator. It is possible for active photos to outlive cache eviction.

每轮独立原生测试连续查看 10,000 张编号 JPEG，回到首张并核对所有输入散列。记录 LRU 缓存计费字节数，同时用弱引用跟踪解码后的基础图像，每 100 步移除已失效的引用，对剩余图像的缓冲容量和计入缓存的元数据求和。两种统计有重叠。后者不含正在解码的临时内存、其余元数据、显卡资源、框架缓冲和分配器保留的空间。正在显示的图像可能在缓存淘汰后继续存活。

## macOS arm64

[Raw samples / 原始记录](macos-arm64/lifetime.json) · [Earlier readback comparison / 前一轮回读对照](README.md#metal-readback-control--metal-回读对照)

The hosted runner completed 10,001 numbered texture checks and 801 Metal readbacks. In all 100 application samples the live estimate equalled the cache charge. The largest observation was 63.96 MiB, within the 64 MiB limit. The last active sample recorded 59 images / 63.54 MiB. After the idle interval 14 images / 15.36 MiB remained. Process RSS moved from 242.97 to 242.84 MiB over the pause. Releasing decoded images does not imply a matching immediate RSS drop.

托管环境完成 10,001 次纹理编号检查和 801 次 Metal 回读。100 次应用内采样中，存活图片估算值均与缓存计费值相等，最高 63.96 MiB，未超过 64 MiB 预算。末次切图为 59 张、63.54 MiB，空闲后剩 14 张、15.36 MiB。此时进程 RSS 从 242.97 变为 242.84 MiB。解码图片释放后，进程常驻内存没有同步下降。

| Step / 步数 | RSS MiB | MALLOC* MiB | IOSurface MiB | IOAccelerator MiB | Physical footprint MiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| 500 | 207.45 | 148.66 | 7.69 | 0.13 | 37.4 |
| 5,000 | 237.23 | 178.31 | 7.69 | 0.13 | 34.4 |
| 9,500 | 241.28 | 182.37 | 7.69 | 0.13 | 34.2 |

RSS is read with ps. The other readings come from nearby vmmap summaries. MALLOC* covers the resident columns for recognized MALLOC and MALLOC_ categories. Physical footprint is a separate macOS accounting metric. These columns must not be summed. The selected malloc regions explain most of the observed RSS change between the samples. The measurements do not identify individual owners or prove the cause.

RSS 来自 ps，其余数值取自相近时间的 vmmap 汇总。MALLOC* 为识别出的 MALLOC 和 MALLOC_ 前缀分类的常驻页汇总。Physical footprint 为 macOS 另一种独立口径，各列不能相加。采样间 RSS 的变化主要见于已识别的 malloc 区域，不能据此确认是哪部分代码持有内存。

The three slowest steps were 531, 5,019 and 9,516 at 1,368.771, 598.982 and 553.440 ms. All followed a system inspection. All samples remain in the JSON. This profiling run is unsuitable for estimating normal worst-case latency. Use the separate navigation tests and repeat on a physical device.

最慢三步出现在第 531、5,019、9,516 步，分别为 1,368.771、598.982、553.440 毫秒，均紧随系统采样。所有记录原样保留。该分析轮不用于估算普通使用的最坏延迟。切换体验另见独立对照，仍需在实体设备复核。

## Windows x86-64

[Raw samples / 原始记录](windows-x86_64/lifetime.json)

The hosted Windows Server session used the Microsoft Basic Render Driver and two logical processors. It checked 10,001 numbered textures and 801 Direct3D readbacks. The application counters matched at all 100 observation points. The live estimate never exceeded 63.96 MiB. The final 59 images occupied 63.54 MiB, decreasing to 14 images / 15.36 MiB after idle. The process working set peaked at 138.09 MiB and fell from 101.00 to 40.45 MiB during the pause. The median, P95 and longest frame callbacks took 74.56, 94.17 and 329.55 ms.

The five-second CPU observation reported 2.50% of a single logical processor on Windows and 0.198% on macOS. The interval includes the delayed cache trim. A longer hardware test is needed for steady-state power use. No process memory maps were requested on Windows.

Windows Server 托管环境使用 Microsoft Basic Render Driver 和两个逻辑处理器，完成 10,001 次纹理编号检查和 801 次 Direct3D 回读。100 个采样点中，两项应用内计数始终一致。存活解码图片估算最高 63.96 MiB，末次 59 张占 63.54 MiB，空闲后剩 14 张、15.36 MiB。进程工作集峰值为 138.09 MiB，暂停时从 101.00 降到 40.45 MiB。帧回调中位、P95 与最长时间分别为 74.56、94.17 和 329.55 毫秒。

五秒 CPU 采样包含一次延迟缓存回收。Windows 和 macOS 分别占单个逻辑核的 2.50% 和 0.198%。稳定空闲功耗仍需在实体设备上延长观测。Windows 没有采集系统内存分类。

## Linux x86-64

[Downloaded application / 下载成品](linux-x86_64/lifetime.json) · [Earlier trials / 前两轮](README.md#one-full-pass-through-10000-photos--万图连续浏览)

The Linux measurement used the unmodified distribution binary from the same revision on a separate Debian 13 Xvfb and Openbox session with llvmpipe. The executable hash is in the JSON. A separate process sent 10,000 key events, checked the title and 14-bit number in the client pixels each time and verified the source files afterwards. The 25 ms dwell follows each timed step. The app contains no weak-reference instrumentation.

Linux 使用该提交的分发包，在独立的 Debian 13、Xvfb、Openbox 和 llvmpipe 环境运行。可执行文件的哈希见 JSON。外部进程派发 10,000 次按键，每次核对标题和窗口像素里的 14 位编号，最后复查全部原图。每步计时结束后停留 25 毫秒。分发程序中没有弱引用探针。

| Measurement / 项目 | Result / 结果 |
| --- | ---: |
| Median / 中位 | 8.77 ms |
| P95 | 25.63 ms |
| Maximum / 最慢 | 293.05 ms |
| Wall time including dwell / 含停留的总耗时 | 394.63 s |
| Process CPU / 进程累计 CPU | 139.15 s |
| Peak resident memory / 驻留峰值 | 274.96 MiB |
| RSS before and after idle / 空闲前后 | 248.12 → 246.94 MiB |
| CPU during 60.04 seconds idle / 60.04 秒空闲的单核占用 | 0.466% |
| XDamage before, during and after idle / 对照、静止、再对照 | 1 / 0 / 1 |

All 40 samples showed 25 descriptors and 40 threads. The earlier two package trials had medians of 22.56 and 22.31 ms with peaks of 270.15 and 276.33 MiB. This repeat is observational. See the [alternating comparisons](NAVIGATION.md) for a more controlled timing comparison.

全部 40 个采样点均为 25 个文件描述符与 40 个线程。较早的两轮分发包测量中位数为 22.56 和 22.31 毫秒，峰值为 270.15 和 276.33 MiB。本轮为独立复测。进一步比较请参阅[交替启动的对照测试](NAVIGATION.md)。
