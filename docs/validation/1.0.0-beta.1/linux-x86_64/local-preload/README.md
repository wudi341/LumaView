# Linux test package · Linux 独立测试包

**Archive only. Do not run or distribute the older Linux builds. / 仅保留历史记录，请勿使用或分发旧 Linux 包。** [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html)

[Archive and file hashes / 归档及文件散列](contents.json) · [Source scope / 受测源码](../../CROSS-CHECKS.md) · [Long-run comparison / 长测对照](../../PREFETCH.md)

**Private test build only.** This archive was produced on Debian 13 x86-64 from the updated preloading code. It has its own SHA-256 and filename. The earlier [three-platform package set](../../a929dcc/README.md) remains unchanged. No release or tag was created for this build.

**仅供私有测试。** 此包在 Debian 13 x86-64 上由预载修正后的源码制成，使用单独文件名和校验值。[原三端构建](../../a929dcc/README.md)保持不变。没有为此包发布版本或创建标签。

## Package checks · 成品核验

- Built from the locked dependency graph with Rust 1.101.0 and a dedicated, initially empty Cargo target directory. Remapped build, toolchain and Cargo registry paths at compile time. The ELF requires GLIBC symbols up to 2.39.
- Recreated the third-party notices and matched them with the previously reviewed files. Verified all eight files in the archive, including the executable bit on the stripped program. The feature report has HEIC, runtime Metal shaders and the native window test harness disabled. A local targeted scan found no private build paths or matching personal identity markers in the inspected files.
- Ran the extracted viewer under Xvfb and Openbox. The complete format probe recorded local sockets with no observed IPv4 or IPv6 socket or connection calls. This observation covers the exercised paths. At 1×, 1.25×, 1.5×, 1.75× and 2×, the 4K PNG fit read exactly 13,929,374 bytes once per test.
- Confirmed actual image and folder selection, cancellation, Thunar selection, Unicode paths and unchanged originals on X11 and Wayland. Native Wayland clipboard content matched all 192×192 RGBA pixels. Clearing history, turning it off with another viewer open, restarting and opting back in passed.
- Rechecked the [device kit](device-kit.json). Nineteen images displayed and HEIC reported the expected disabled-codec condition. All twenty input hashes matched. Device acceptance is still required.

使用锁定依赖、Rust 1.101.0 及全新的独立 Cargo 构建目录，编译时重映射工作树、工具链和依赖源路径。ELF 引用的最高 GLIBC 版本为 2.39。重新生成第三方声明后与已审核文本核对，检查包内八个文件以及程序执行权限。HEIC、运行时 Metal 着色器和原生测试功能均关闭。针对性扫描未检出私密构建路径或匹配的个人身份信息。

解压后在 Xvfb、Openbox 环境执行格式测试。观察到本地套接字，未观察到 IPv4 或 IPv6 套接字和连接调用。该结论只覆盖实际路径。五档缩放下 4K PNG 分别一次读完 13,929,374 字节。X11 与 Wayland 桌面上的文件及目录选择、取消、中文路径、Thunar 定位均通过，Wayland 剪贴板中全部 192×192 RGBA 像素一致。另一进程仍在浏览时关闭历史、重启和重新开启的行为符合预期。验收图库显示 19 张，HEIC 按预期开关提示，20 个源文件散列保持一致。实体设备尚待验收。

## First visible pixels · 首图可见时间

Time runs from process creation to a matching window marker. The script used temporary copies of the program and an image and verified residency for both. Cold groups began with zero resident pages for these files. Driver data, libraries and the operating system may already be warm. The empty shader group used a fresh Mesa shader cache for each run. The tests never dropped the host page cache.

从创建进程计时，直到客户区出现正确图片标记。使用临时程序和图片副本，逐次核对两者的文件页驻留状态。冷文件组在启动前确认驻留页为零。操作系统、动态库与其他驱动缓存可能已经预热。空着色器组每轮使用新的 Mesa 缓存。未清空全机缓存。

| Median ms / 中位毫秒 | [1080p local, n=15](cold.json) | [8K a929dcc, n=10](paired-8k.json) | [8K local, n=10](paired-8k.json) |
| --- | ---: | ---: | ---: |
| Cold files, new shaders / 文件页冷，着色器空 | 927.34 | 1,056.52 | 983.10 |
| Cold files, reused shaders / 文件页冷，复用着色器 | 178.57 | 270.82 | 274.47 |
| Both reused / 均复用 | 171.25 | 259.02 | 245.23 |

In a [separate session](warm.json), after 24 changes of 1080p photos, RSS settled at 155.45 MiB after ten seconds. Idle CPU use was 0.60% of one logical processor. Opening one 8K photo in another process took 380.81 ms. Switching to its 1:1 detail took a further 264.19 ms, with a process peak of 140.03 MiB.

[独立会话](warm.json)中切换 24 张 1080p 照片，静置十秒后 RSS 为 155.45 MiB，期间 CPU 占一个逻辑核的 0.60%。另起进程直接打开 8K 图片用时 380.81 毫秒，切换至原始尺寸恢复细节用时 264.19 毫秒，进程峰值 140.03 MiB。

## 8K comparison · 8K 切换对照

An [initial 96-step pass](large.json) at 1× had a median of 21.59 ms and P95 of 54.28 ms. The comparisons below used the same 32 JPEGs at 8192×5462 and a 64 MiB image cache. Each session made three laps with a 100 ms dwell after every confirmed image, checked damage events, rested for five seconds and checked the selection again after a reverse burst. The first series alternated the downloaded application and the new local package. The second used the same local Rust toolchain for both revisions. The JSON records run order, slow samples and program hashes.

[首轮 96 步](large.json)的一倍缩放中位数为 21.59 毫秒，P95 为 54.28 毫秒。后续使用同一批 32 张 8192×5462 JPEG 和 64 MiB 应用缓存。每轮三圈，逐次确认图像、检查重绘，观察成功后停留 100 毫秒，暂停五秒后验证恢复并反向连按。第一组交替运行下载的旧包和新本地包。第二组对两个版本使用相同的本地 Rust 工具链。数据保留进程顺序、慢样本及程序散列。

| Series / 系列 | Scale | Steps per build | Median ms | P95 ms | Peak MiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Packages / 成品](paired-8k.json) | 1× | 192 | 22.37 → 17.11 | 42.76 → 44.04 | 257.70 → 232.58 |
| [Packages / 成品](paired-8k.json) | 2× | 192 | 36.41 → 40.60 | 68.62 → 104.61 | 279.92 → 284.84 |
| [Local builds / 同工具链](same-compiler-8k.json) | 1× | 384 | 18.93 → 21.79 | 36.93 → 38.73 | 230.59 → 230.43 |
| [Local builds / 同工具链](same-compiler-8k.json) | 2× | 384 | 38.18 → 39.28 | 67.19 → 68.85 | 283.68 → 304.23 |

The higher 2× package P95 warrants further native device checks. The difference was smaller with matched build environments. The two series had different executable hashes and ran at different times. These results do not isolate a cause or establish a general speedup. The 2× local build comparison also had a higher maximum for the new executable, 309.54 versus 270.51 ms.

新包在双倍缩放下的 P95 增加，需要在原生设备上复查。统一工具链后差距较小。两组程序散列与测试时间不同，不能据此确定原因或断言普遍提速。同工具链的 2× 对照中，新版最慢一次为 309.54 毫秒，旧版为 270.51 毫秒。

## Three laps in one process · 同一进程连续三圈

[All 120 checkpoints / 全部采样](endurance.json) · [Procedure / 测试说明](../../../../../TESTING.md#linux-resident-memory--linux-常驻内存)

Using the extracted binary and 10,000 distinct numbered JPEGs, the test completed 30,000 forward steps in 1,200.60 seconds, including a 25 ms dwell after each matching title and client-area marker. It consumed 419.21 seconds of process CPU. The median, P95 and longest individual waits were 10.15, 25.81 and 224.87 ms. No source hash changed. The application ran through all three laps without restarting.

使用解压程序和一万张不同的编号 JPEG，同一进程完成 30,000 次前进操作。总耗时 1,200.60 秒，含每次核对标题和客户区编号后的 25 毫秒停留。进程累计 CPU 时间 419.21 秒。切换中位、P95 和最慢等待依次为 10.15、25.81、224.87 毫秒。三圈之间未重启，所有源文件的散列保持一致。

| Lap / 圈数 | Median sampled RSS MiB | Median anonymous MiB | Cumulative peak MiB | Slowest step ms |
| --- | ---: | ---: | ---: | ---: |
| 1 | 255.54 | 165.34 | 289.45 | 189.71 |
| 2 | 251.26 | 167.20 | 289.45 | 224.87 |
| 3 | 245.19 | 167.03 | 289.45 | 188.17 |

Every 250th step had 25 file descriptors, 40 threads and no swap. At rest for 120.08 seconds, RSS changed from 246.24 to 207.29 MiB and CPU use averaged 0.416% of a logical core. The information overlay and a subsequent navigation event each triggered a positive XDamage observation. No damage event occurred between them during the timed idle window. An unchanged high-water mark for two laps is a bounded observation. It does not establish stability on a physical GPU or over days of use.

每 250 步采样一次，文件描述符为 25 个，线程为 40 个，未记录到交换占用。静置 120.08 秒，RSS 从 246.24 降至 207.29 MiB，CPU 占一个逻辑核的 0.416%。静置前打开信息面板、静置后切图各触发一次 XDamage 事件，计时静置区间为零。后两圈峰值未再升高。实体 GPU 和跨天使用仍需另测。

```sh
python3 scripts/endurance_x11.py --binary "$BIN" --album /tmp/lv-numbered \
  --steps 30000 --dwell .025 --idle 120 --memory-map
```
