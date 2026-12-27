# Linux x86-64 · 8528d7d

[Source / 源码](https://github.com/wudi341/LumaView/commit/8528d7dead8cfe0c16eb52cb243da60e8c8b6dbf) · [Archive and member digests / 归档与文件摘要](contents.json) · [Test commands / 复测](../../../../../TESTING.md) · [Cross compilation / 交叉编译](../../cross-compile/8528d7d/README.md)

These are local measurements of the extracted Linux test package with zbus 6.9.0 and the recent-file refresh fix. We ran it on Debian 13, Xvfb, Openbox and Mesa llvmpipe. The [archive record](contents.json) pins this exact build. Other builds of the same version have different digests. No HEIC or native test feature was enabled.

本次在 Debian 13、Xvfb、Openbox 和 Mesa llvmpipe 上运行从本地测试包解出的程序，覆盖 zbus 6.9.0 和重新激活窗口时刷新最近记录的修复。版本号相同的其他包需另行校验。本次程序未启用 HEIC 和原生测试模式。时间截止到可读取的窗口像素，无法推断实体屏幕显示时间。

## Three laps of one folder · 同一相册连续三轮

**Every one of 30,000 steps matched both the filename and the image marker.** One process visited 10,000 generated JPEGs three times, wrapping back to the first image. The 980 × 680 window showed a mix of 640 × 400, 1080p, 4K and 8K files. All 10,000 original hashes matched after the session. The [record](endurance.json) includes aggregate samples every 250 images.

**30,000 次切换全部通过标题和像素编号双重检查。** 同一进程在 980 × 680 窗口浏览 10,000 张从 640 × 400 到 8K 的混排 JPEG，连续循环三轮。结束后 10,000 个原文件的摘要全部相符。[分段数据](endurance.json)每 250 张取样一次。

| Metric / 指标 | Result / 实测 |
| --- | ---: |
| Key to matching window pixels, median / 按键到画面匹配中位数 | 18.689 ms |
| P95 / maximum · 第 95 百分位 / 最大值 | 29.973 / 567.740 ms |
| Elapsed including 25 ms dwell per image / 含每张 25 ms 停留的总时间 | 1,298.556 s |
| Viewer CPU time / 查看器 CPU 时间 | 498.15 s |
| Process high-water mark / 进程峰值常驻内存 | 281.29 MiB |
| Median sampled RSS in each lap / 三轮取样常驻内存中位数 | 260.06 / 257.02 / 251.17 MiB |
| Sampled descriptors / threads · 采样文件描述符 / 线程 | 29 / 38 |
| After 120 s idle / 静置两分钟后 RSS | 251.64 MiB |
| Idle CPU as a fraction of one logical core / 空闲 CPU 占单核比例 | 0.392% |

The maximum was in the first lap. The 250-step records cannot attribute that delay to a particular file. The information panel and the next navigation produced damage events on either side of the idle interval. No damage events occurred during it. A bounded test cannot exclude leaks in other paths.

最长延迟出现在第一轮。250 步聚合记录不足以定位到具体文件。静置前打开信息面板和静置后翻页均检测到窗口更新，静置期间无更新事件。该结果仅覆盖这段会话。

## Startup · 启动与首图

Two independent sessions each launched the application 15 times per condition with a 1080p JPEG. The [90 samples](cold.json) include page residency, window mapping and first matching pixels. Cold files refer to temporary copies of the executable and JPEG only. We verified zero resident pages for both and left the machine's global page cache alone. Empty shader caches include software shader compilation. This is not a cold boot measurement.

两次独立会话各对三种情况运行 15 次，首图为 1080p JPEG。[90 份样本](cold.json)包含文件驻留页数、窗口出现和首图时间。冷文件组只针对可执行文件与图片的临时副本，启动前核验两者驻留页数均为零，未清空整机缓存。着色器缓存为空时还包括软件渲染的编译成本。没有测量整机冷启动。

| Condition / 条件 | Window median / 窗口中位数 | Pixels median / 首图中位数 | Pixels P95 / 首图 P95 | Maximum / 最长 |
| --- | ---: | ---: | ---: | ---: |
| Cold files, empty shaders / 文件冷、着色器缓存空 | 216.44 ms | 1,029.48 ms | 1,380.16 ms | 1,451.07 ms |
| Cold files, cached shaders / 文件冷、复用着色器 | 169.54 ms | 201.80 ms | 231.22 ms | 236.87 ms |
| Reused files and shaders / 文件与着色器均复用 | 141.46 ms | 171.18 ms | 424.22 ms | 497.92 ms |

## Other checks · 其他检查

| Trial / 场景 | Result / 实测 |
| --- | ---: |
| [Two 10,000-item scans](x11.json), 11 samples each / 两组万图扫描，各 11 次的中位数 | 10.808 / 10.405 ms |
| [800-file batch](x11.json), insertion / removal · 800 张批量移入 / 移出 | 245.362 / 139.631 ms |
| [24 full HD steps](warm.json), median / P95 · 1080p 切图中位数 / P95 | 21.92 / 98.31 ms |
| [8K single opening](warm.json), first pixels / additional time to sharp detail / peak · 8K 单开首图 / 另等原始细节 / 峰值 | 574.46 ms / 300.17 ms / 136.76 MiB |
| [32 large images](large.json), 96 steps with 100 ms dwell, median / P95 / maximum · 8K 连看 96 次 | 23.34 / 50.00 / 135.18 ms |
| [Large series](large.json), peak / after five seconds at rest · 多张大图峰值 / 停留五秒后 | 246.59 / 226.34 MiB |
| [Idle CPU](idle-survey.json), 45 s with AT-SPI off / on · 辅助功能关 / 开，空闲单核占用 | 0.555% / 0.532% |

The [image kit](device-kit.json) produced 19 frames and the expected rejection of a HEIC file. All 20 hashes were unchanged. X11 checks covered zoom at five display scales, the view after rapid navigation, animated formats, comparison, clipboard, history resets and window lifecycle. X11 and Wayland both passed selection, cancellation and reveal in Thunar. The Wayland clipboard matched a Unicode path and all 192 × 192 RGBA pixels. These sessions use virtual displays. [Device testing](../../../../ACCEPTANCE.en.md) is still required.

[验收图库](device-kit.json)中 19 张图片实际绘制，HEIC 样本按配置拒绝，20 份摘要均未变化。X11 复测了五档显示比例下的缩放、快速切图后细节、动画、对比、剪贴板、历史清理和窗口生命周期。X11 与 Wayland 均通过选择、取消及 Thunar 文件定位。Wayland 剪贴板的 Unicode 路径及 192 × 192 的全部 RGBA 像素一致。仍需[实体设备验收](../../../../ACCEPTANCE.md)。
