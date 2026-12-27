# JPEG performance · JPEG 浏览性能

[English](#english) · [简体中文](#简体中文) · [Raw measurements / 原始数据](linux-x86_64/rapid-navigation.json) · [Test procedure / 复测方法](../../../TESTING.md#rapid-4k-navigation)

[6833d5c](https://github.com/wudi341/LumaView/commit/6833d5c8c2b928470683be55c8dc9f5a93b3d0c3) → [dd81cad](https://github.com/wudi341/LumaView/commit/dd81cad759092663852876487952dbe065f9935b) · 2026-12-27

![Time to first matching pixels and peak process memory during JPEG navigation / JPEG 首次匹配画面延迟与进程峰值](navigation.svg)

## English

On a 2× display with 25 ms between the first visible frame and the next key, the 4K median fell from 90.95 to 26.62 ms. P95 fell from 140.49 to 49.51 ms. The highest process peak fell from 426.70 to 312.78 MiB. Process CPU per transition fell from 117.81 to 88.54 ms. CPU time sums work on multiple cores.

**Time to detail matters.** At 2× the new viewer can present a smaller JPEG preview during key repeats, then restore full fit after the pause. In groups of six keys the final 192×96 pixel patch matched an independent direct open after a median 427 ms forward and 425 ms backward. The slowest of these checks took 649 ms. The old viewer usually presented full fit on the first visible frame. A separate native session compared every byte of a settled 4K texture with an uncached direct decode.

**Trade-offs.** At 1× and a 100 ms dwell on 4K, the median increased from 12.49 to 15.29 ms while P95 fell from 49.36 to 39.18 ms. Peak memory increased in both 1× 4K tests. The 8K path already had directional previews and shows a smaller difference. These tests support a faster first preview during rapid 4K browsing. They do not establish faster final detail or consistently lower memory for every input.

### Reproduction

- Rust Stable 1.101.0, locked local release builds, Debian 13 x86-64, 16 GiB limit, CPU quota of four cores, Openbox, Xvfb at 2560×1600 and llvmpipe. The JSON identifies the two local executables and all 96 JPEGs by SHA-256. CI packages have their own hashes.
- The same 32 different JPEGs at each resolution were checked before and after testing. Each condition ran in four fresh processes in the order control, updated, updated, control. Merge both runs of each build for the median and nearest-rank P95. The chart shows the higher process high-water mark before the reverse-key check. The default cache was 64 MiB.
- XTEST sent Right. The timer stopped when the window title and visible center marker matched. Seven reverse presses at the end checked that a late decode could not change the final selection. The marker alternates between red and green. The separate 10,000-image test checks each unique number.
- Each burst trial used five groups of six keys with a 25 ms dwell and 650 ms between groups. The median first step after a pause excludes the first group, giving eight measurements per build and direction. Reusing a smaller preload after a pause avoided a delay seen in an intermediate build. Rapid forward and backward P95 at 2× were 100.69 and 60.60 ms in the updated build.
- In the two-CPU check the test driver and viewer inherited an affinity mask of two CPUs. The X server remained outside that mask. The 2× 4K median fell from 102.33 to 49.25 ms and the higher process peak from 359.62 to 286.80 MiB. This reproduces a narrower scheduling budget on the same machine.

## 简体中文

在 2× 显示比例下，4K JPEG 首次出现正确画面后停留 25 毫秒再按下一键。切换中位数从 90.95 降到 26.62 毫秒，P95 从 140.49 降到 49.51 毫秒。两轮中的较高进程峰值从 426.70 降到 312.78 MiB。单次切换消耗的多核累计 CPU 时间由 117.81 降至 88.54 毫秒。

**完整清晰度需要额外时间。** 快速翻页时可以先看到较小的 JPEG 预览。每组连按六次，停止后将最后一张的 192×96 像素区域与另一进程直接打开的画面逐字节比较。2× 下完全一致所需的额外时间中位数为前进 427 毫秒、后退 425 毫秒，最慢约 649 毫秒。旧版本在这种情况下通常首帧就是完整适应分辨率。独立原生验收还比较了整份 4K 纹理与清空该项缓存后重新解码的结果。

**其他场景有取舍。** 1× 下每张 4K 图片停留 100 毫秒，中位数从 12.49 增至 15.29 毫秒，P95 从 49.36 降至 39.18 毫秒。两项 1× 4K 测试的最高内存都有增加。8K 原有定向预览，这次差异较小。上述结果主要支持快速浏览 4K 时预览出现更早，不能外推到所有图片的最终清晰时间或内存表现。

### 测试条件

- Rust Stable 1.101.0、本地锁定依赖的优化构建、Debian 13、16 GiB 限制和四核 CPU 配额。使用 Openbox、2560×1600 的 Xvfb 和 llvmpipe。JSON 保留两个本地程序及 96 张输入的 SHA-256，CI 另有独立清单。
- 每档分辨率取 32 张不同 JPEG。按旧、新、新、旧顺序分别启动进程。测试前后核对原图。每个版本合并两轮计算中位数和最近秩 P95，峰值取反向连按前记录的较高进程高水位。缓存 64 MiB。
- XTEST 派发右方向键，计时到窗口标题和红绿交替的中心标记同时正确。每轮结束追加七次反向键，复核最终画面没有被迟到的解码覆盖。万图验收另以逐图独立编号交叉核对。
- 短按组每轮 5 组，每组 6 次按键，停留 25 毫秒，组间预留 650 毫秒。去掉首组后，每版本每方向有 8 个暂停后首键样本。中间版本在暂停后重新解码产生了额外等待，最终版本会接手已启动的小预览。2× 下连按前进和后退的 P95 分别为 100.69 和 60.60 毫秒。
- 双核复测仅限定驱动脚本与被测程序的 CPU 亲和性，X 服务器保持原设置。2× 下 4K 中位数从 102.33 降到 49.25 毫秒，最高内存从 359.62 降至 286.80 MiB。这是同一云端机器的调度限制试验。

## Launch controls · 启动对照

Median milliseconds from process creation to the first matching client pixels. Values are control → updated. Each cell contains ten launches per version. Only temporary copies of the program and JPEG received file-page eviction hints. The cold groups reported zero resident pages in both copies immediately before launch. OS libraries and drivers remained available. No host-wide cache flush was used.

从创建进程计到客户区出现正确图像像素，单位为毫秒，按旧版 → 新版列出中位数。每格每个版本各 10 次，共 120 次。只对程序和图片的临时副本建议驱逐文件页，冷文件组每次启动前两者的驻留页数均为零。系统库与驱动保留原状态，没有清空整机缓存。

| Initial state / 初始状态 | 1920×1080 | 8192×5462 |
| --- | ---: | ---: |
| Cold files, empty shader cache / 冷文件、空着色器缓存 | 956.06 → 913.16 | 1055.87 → 999.94 |
| Cold files, reused shaders / 冷文件、复用着色器 | 178.55 → 182.80 | 269.69 → 263.60 |
| Reused files and shaders / 复用文件页与着色器 | 160.54 → 169.12 | 248.54 → 256.62 |

Startup varied in both directions. The change targets navigation. An empty Mesa shader cache had a larger effect on this host than switching builds. Results do not represent physical screen scanout, cold boot or battery use.

启动耗时有升有降。此次主要优化连续浏览，云端测试机上 Mesa 着色器缓存状态的影响更明显。未测物理屏幕扫描输出、整机冷启动或电池耗电。
