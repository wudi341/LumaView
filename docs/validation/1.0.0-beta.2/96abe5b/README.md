# Gallery warmups · 图库预热

[96abe5b source / 源码](https://github.com/wudi341/LumaView/commit/96abe5b4ef501e87dc40c6ff62e27020cd418b4e) · [Native desktop / 三端 CI](https://github.com/wudi341/LumaView/actions/runs/52214675456) · [Repository audit / 仓库审计](https://github.com/wudi341/LumaView/actions/runs/52214675476)

**Partial run.** The Linux and Windows jobs and repository audit passed. The [Mac job](https://github.com/wudi341/LumaView/actions/runs/52214675456/job/161466384828) passed the viewer and DMG checks, the 22-image kit and the 10,000-image test with 10,001 texture checks and 801 native readbacks. The final comparison failed on different window heights. The issue concerns the experiment. These results do not establish device acceptance or a release.

**本轮仅部分通过。** Linux、Windows 和仓库审计通过。[Mac 任务](https://github.com/wudi341/LumaView/actions/runs/52214675456/job/161466384828)通过应用与 DMG 检查、22 张验收图库以及万图检查，匹配 10,001 份纹理与 801 次原生回读。最后的同机性能对照因窗口高度变化失败。这是实验条件问题，不能据此宣布完成实机验收或发布。

## Why the second check failed · 第二轮失败原因

After [3208c00](../3208c00/README.md), the harness reserved a separate 300-image warmup for each build. A is the verified public Beta 1. B uses the development package. The Mac's two warmups were 980 × 653 and 980 × 656. All eight mixed trials then measured 980 × 656, but the consecutive 8K trials reported heights of 656, 653, 654, 654, 653, 654, 654 and 653. We do not combine these sizes. The [next revision](https://github.com/wudi341/LumaView/commit/64de5b34b8b9ab456ffae6cf1fe91b55cdb8f69a) fixes a reference viewport before timing and logs unmatched attempts separately.

[上一轮](../3208c00/README.md)之后，对照脚本让 A、B 各预热一次 300 张图库。A 使用已校验的公开 Beta 1，B 使用开发包。Mac 两次预热为 980 × 653 和 980 × 656。随后 8 次混合图库均为 980 × 656，但连续 8K 组高度依次为 656、653、654、654、653、654、654、653。不同尺寸不能合并。[下一版脚本](https://github.com/wudi341/LumaView/commit/64de5b34b8b9ab456ffae6cf1fe91b55cdb8f69a)在计时前确定参考视口，尺寸不符的尝试单独保存。

## Results at one viewport · 固定视口数据

The viewer sources were identical to 3208c00. Changes covered tests, fixtures and documentation. Windows used its [packaged program](windows-x86_64/startup.json) with Microsoft Basic Render Driver. For [Linux](linux-x86_64/startup.json) we ran the new harness on the 3208c00 package using Xvfb and llvmpipe. The tarballs, all eight files and compiled features [match exactly](linux-x86_64/identical-packages.json). Linux measurements outside Actions have no runner SHA. Both platforms used 980 × 680 at 1× for all timed galleries. These are frame callbacks on generated images with uncontrolled OS caches.

应用源码与 3208c00 相同。本轮改动集中于测试、样本与文档。[Windows 成品](windows-x86_64/startup.json)使用 Microsoft Basic Render Driver。[Linux](linux-x86_64/startup.json) 在 Xvfb 与 llvmpipe 上运行新脚本和 3208c00 成品，两个提交的 tar.gz、内部 8 个文件与编译特性[完全一致](linux-x86_64/identical-packages.json)。Linux 本地测量没有 Actions 提交字段。两端的正式切图测量均为 980 × 680、1×。从生成图测量到帧回调，未控制系统缓存。

| Median ms / 中位毫秒 · A → B | [Windows](windows-x86_64/beta-comparison.json) | [Linux](linux-x86_64/beta-comparison.json) |
| --- | ---: | ---: |
| 1080p JPEG startup / 启动 | 65.00 → 69.15 | 122.60 → 108.65 |
| 4K JPEG startup / 启动 | 109.05 → 116.25 | 115.80 → 113.60 |
| 8K JPEG startup / 启动 | 249.70 → 250.90 | 251.70 → 254.70 |
| 24 MP TIFF startup / 启动 | 263.75 → 166.50 | 347.00 → 209.80 |
| 24 MP WebP startup / 启动 | 306.25 → 190.20 | 331.70 → 196.30 |
| Mixed, 8K only / 混合中的 8K | 171.20 → 54.27 | 143.95 → 55.94 |
| Consecutive 8K / 连续 8K | 18.40 → 32.34 | 27.75 → 27.73 |
| Consecutive 8K P95 / 连续 8K 的 P95 | 81.00 → 80.43 | 91.79 → 91.71 |
| Mixed idle end, MiB / 混合静置结束 | 68.18 → 68.11 | 190.28 → 202.53 |

Each build has eight starts per photo, four mixed 8K observations and 128 consecutive 8K steps. The Windows consecutive median worsened. Of 128 samples, 72 on A and 57 on B fell below 25 ms. The mean went from 29.45 to 30.59 ms. The previous Windows pair had medians near 33 ms on both builds. Linux mixed idle memory rose by 12.25 MiB in this run. Keep the individual distributions and retest on physical GPUs.

每版每张图启动 8 次，混合浏览中的 8K 切换 4 次，连续 8K 共 128 步。Windows 连续 8K 中位数变慢，128 次中低于 25 毫秒的次数从 72 降到 57，均值从 29.45 增至 30.59 毫秒。上次 Windows 对照中两版中位数均在 33 毫秒附近。本次 Linux 混合浏览静置结束内存增加 12.25 MiB。保留各次分布，在实体显卡复查。
