# Linux x86_64 · 23e9077

**Historical test only.** A later two-process experiment reproduced a delayed write that could restore a path after clearing recent files or switching history off and on. Keep history disabled across all running instances of this build and close them before enabling it again.

**仅供历史对照。** 两个实例同时运行时，清空记录或关闭后再开启记录，另一个实例延迟保存的路径可能重新出现。使用这一版时请保持历史记录关闭，退出所有旧实例后再开启。

## Scope · 范围

[Archive and member digests / 归档与成员摘要](contents.json) · [Test album / 验收图库](device-kit.json) · [Reproduction / 复测方法](../../../../../TESTING.md)

We ran the extracted release executable on Debian 13 x86_64, Xvfb, Openbox and Mesa llvmpipe. The archive was built locally, with zbus 6.9.0 and both optional HEIC and native test support disabled. Repacking the same files with the same tools under umask 077 and 022 gave identical SHA-256 values. A different epoch changed the digest. This covers packaging only. The test album kept all 20 original hashes, including the expected HEIC diagnostic. The format probe observed local sockets and no IPv4 or IPv6 sockets or connections along the tested paths.

在 Debian 13 x86_64、Xvfb、Openbox 和 Mesa llvmpipe 上运行解压后的本地发行配置程序。使用 zbus 6.9.0，未启用 HEIC 与原生测试入口。固定工具、文件和时间戳，在 077 与 022 两种权限掩码下重新打包得到相同 SHA-256，改变时间戳后摘要变化。此项仅验证打包可重复性。验收图库中的 HEIC 触发预期提示，全部 20 个原文件散列未改变。格式探测期间观察到本地套接字，未发现 IPv4、IPv6 套接字或连接。结果仅限实测路径。

## First image · 首图

[Two interleaved trials / 两轮交错样本](cold.json) used 1080p JPEGs. The clock starts at process launch and stops when the client area shows the expected marker. Each group pools two sets of 15 runs. Page residency was checked on temporary copies of the image and executable. A fresh shader cache was allocated per empty-cache launch. Shared libraries, OS and driver state could still be warm. We kept every observation and did not flush machine-wide caches.

从启动进程计时，直到客户区出现正确的 1080p JPEG 标记。各组汇总两轮各 15 次，保留慢样本。每次核对程序和图片临时副本的文件页驻留状态，空着色器组每次重新建缓存。动态库、系统与驱动仍可能已预热。未清空全机缓存。

| File pages / 文件页 | Shader cache / 着色器 | Median map ms / 映射中位 | Median pixels ms / 首图中位 | P95 pixels ms / 首图 P95 |
| --- | --- | ---: | ---: | ---: |
| Cold / 冷 | Empty / 空 | 255.65 | 1,194.54 | 1,560.65 |
| Cold / 冷 | Reused / 复用 | 197.06 | 242.31 | 455.82 |
| Reused / 复用 | Reused / 复用 | 177.96 | 208.88 | 614.62 |

## Browsing · 浏览

| Measurement / 实测项目 | Result / 结果 |
| --- | ---: |
| [Directory scans / 万图目录扫描](x11.json), 11 each, two fixture sets, median | 10.039 / 11.362 ms |
| [800 file burst / 批量变更](x11.json), insert / move out | 134.393 / 124.437 ms |
| [1080p / 24 steps](warm.json), median / P95 | 23.73 / 78.68 ms |
| [8K / 32 images, 96 steps](large.json), 1×, median / P95 | 28.42 / 129.99 ms |
| [8K standalone / 单独启动](warm.json), first / additional time to 1:1 / peak | 318.87 / 335.52 ms / 139.03 MiB |
| [8K gallery / 图库](large.json), peak / after 5 s / resume | 251.36 / 194.81 MiB / 81.76 ms |
| [30,000 steps / 连续三圈](endurance.json), median / P95 / max | 20.53 / 29.78 / 401.40 ms |

The 8K gallery used 8192×5462 JPEGs, a 980×680 window, a 64 MiB application cache and 100 ms dwell after each confirmation. In the long session, each of 30,000 forward changes checked the title and visible marker, followed by a 25 ms dwell. The same process took 1,357.99 s of wall time and 512.49 s of CPU. All 10,000 input hashes matched. The 120 checkpoints, taken every 250 steps, each had 29 file descriptors and 38 threads. Median sampled RSS by lap was 257.38, 252.51 and 251.77 MiB. Cumulative VmHWM reached 285.87 MiB during the first lap and stayed there.

8K 测试使用 8192×5462 JPEG、980×680 窗口和 64 MiB 应用缓存，每张确认后停留 100 毫秒。长测由同一进程连续前进 30,000 次，逐张核对标题和画面中的编号，再停留 25 毫秒。总用时 1,357.99 秒，累计进程 CPU 时间 512.49 秒。一万张源图散列均一致。每 250 步采样一次，120 次采样均为 29 个文件描述符和 38 个线程。每圈采样 RSS 中位数依次为 257.38、252.51、251.77 MiB。累计驻留峰值在第一圈达到 285.87 MiB，后两圈未再增加。

[After the three laps](endurance.json) 120.06 s at rest ended at 235.24 MiB RSS with 0.558% of one logical core. The shorter [1080p trial](warm.json) recorded 154.82 MiB and 2.798% over 10 s. In [two further 45 s trials](idle-survey.json) with AT-SPI disabled and enabled, CPU averaged 0.710% and 0.621% respectively. Both 45 s intervals and the 120 s interval saw zero XDamage events between successful redraw controls. CPU ticks still accrued on the main thread.

[三圈结束后](endurance.json)静置 120.06 秒，最终 RSS 为 235.24 MiB，平均占用单个逻辑核的 0.558%。[1080p 短测](warm.json)静置 10 秒测得 154.82 MiB 和 2.798%。[额外两次各 45 秒](idle-survey.json)分别关闭和开启 AT-SPI，测得 0.710% 和 0.621%。两次 45 秒和一次 120 秒观察均在前后成功触发重绘，静置期间 XDamage 事件均为零，主线程仍有 CPU 计时增长。

Cold start, 8K P95 and long-session median were slower than in the [earlier results](../local-preload/README.md). The measurements were taken at different times on a shared virtual host with software rendering. They cannot establish the cause or predict physical GPU performance. Do not rerun the superseded dependency graph.

冷启动、8K 切换 P95 和长测中位数均慢于[较早的测量](../local-preload/README.md)。各组在共享虚拟主机上分时运行，使用软件渲染，无法确定原因或推断实体 GPU 的表现。请勿重跑含旧依赖的版本。
