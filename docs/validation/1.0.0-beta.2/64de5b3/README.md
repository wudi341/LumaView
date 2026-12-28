# Streaming previews and display checks · 条带预览与显示验证

[64de5b3 source / 源码](https://github.com/wudi341/LumaView/commit/64de5b34b8b9ab456ffae6cf1fe91b55cdb8f69a) · [Desktop jobs / 桌面任务](https://github.com/wudi341/LumaView/actions/runs/52218018632) · [Repository audit / 仓库审计](https://github.com/wudi341/LumaView/actions/runs/52218018593)

**Development measurements.** [Linux TIFF and PNG results](STRIPS.md) compare local optimized builds before and after the strip decoder. They include 336 launches of the two source revisions, 144 launches of intermediate experiments, two separate switching studies and all input digests. The [public download](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1) remains Beta 1.

**开发版实测。** [Linux TIFF 与 PNG 报告](STRIPS.md)对比条带读取改动前后的本地优化程序，包括两个提交版本的 336 次启动、中间实验的 144 次启动、两组切换实验及所有输入摘要。[公开下载](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1)仍为 Beta 1。

![Linux X11 switching and peak memory / Linux X11 切图及内存高水位](switching.svg)

## Hosted Mac · 托管 Mac

The [Mac job](https://github.com/wudi341/LumaView/actions/runs/52218018632/job/161477097610) passed the package, disk image, 22-sample kit, native window and 10,000-photo checks. The archived output shows 10,001 numbered textures and 801 native readbacks. The comparison stopped during the first photo's 16 launch checks. The display tuple varied. This version recorded only that the tuple changed. We cannot identify which of viewport, scale or device differed. Gallery calibration was never reached. **This workflow failed.**

[Mac 任务](https://github.com/wudi341/LumaView/actions/runs/52218018632/job/161477097610)通过应用包、磁盘镜像、22 个验收样本、原生窗口与万图检查。归档记录显示匹配 10,001 份编号纹理和 801 次原生回读。性能对照在第一张图的 16 次启动检查时停止。该版本只报告显示条件变化，未记录具体是视口、缩放还是设备不同。此时尚未运行切图校准。**这轮工作流失败。**

## Matched comparisons · 同机对照

The [Windows job](https://github.com/wudi341/LumaView/actions/runs/52218018632/job/161477097906) passed, including the install and uninstall checks. We verified the Action archive digest and independently extracted all six files from the Inno Setup installer. They matched the portable ZIP. On Windows the two builds ran under Microsoft Basic Render Driver. On Linux the verified public Beta 1 ran against the [local optimized binary](linux-x86_64/strips/manifest.json) with llvmpipe. The local run has no CI revision in its output. Each comparison used 980 × 680 at 1×.

[Windows 任务](https://github.com/wudi341/LumaView/actions/runs/52218018632/job/161477097906)通过，包括安装和卸载。核对 Actions 归档摘要后，另行解出 Inno Setup 安装包的 6 个文件，内容与便携 ZIP 一致。Windows 使用 Microsoft Basic Render Driver。Linux 使用 llvmpipe，以已核实的公开 Beta 1 与[本地优化程序](linux-x86_64/strips/manifest.json)对照，本地报告中 CI 提交字段为空。每组均为 980 × 680、1×。

| Beta 1 → 64de5b3, median unless marked / 未注明均为中位数 | [Windows](windows-x86_64/beta-comparison.json) | [Linux](linux-x86_64/beta-comparison.json) |
| --- | ---: | ---: |
| 1080p JPEG startup, ms / 首帧 | 79.20 → 72.15 | 120.90 → 120.90 |
| 4K JPEG startup, ms / 首帧 | 134.50 → 131.90 | 127.30 → 134.85 |
| 8K JPEG startup, ms / 首帧 | 310.15 → 300.25 | 268.25 → 251.75 |
| 24 MP TIFF startup, ms / 首帧 | 373.55 → 130.80 | 390.65 → 129.20 |
| 24 MP TIFF peak, MiB / 启动峰值 | 179.77 → 47.50 | 241.60 → 109.80 |
| 24 MP WebP startup, ms / 首帧 | 406.20 → 243.40 | 345.45 → 243.90 |
| 24 MP WebP peak, MiB / 启动峰值 | 198.56 → 198.57 | 246.16 → 246.28 |
| Mixed gallery 8K, ms / 混合中的 8K | 209.63 → 61.64 | 159.94 → 55.94 |
| Consecutive 8K, ms / 连续 8K | 33.10 → 32.77 | 27.73 → 27.74 |
| Consecutive 8K P95, ms / 连续 8K 的 P95 | 143.39 → 113.26 | 107.68 → 91.63 |

Startup measures main to the next frame callback after paint, eight launches per build and photo. Switching starts at key dispatch. Four mixed 8K observations per build and 128 consecutive 8K steps have different pacing and cannot be pooled. OS file and shader caches were uncontrolled. The earlier [Windows consecutive 8K slowdown](../96abe5b/README.md) did not repeat in this pair. Linux 4K startup increased by 7.55 ms. The TIFF memory savings do not extend to WebP.

启动从 main 计到首次绘图成功后的下一帧回调，每张图每版各 8 次。切图从派发按键开始计时。每版 4 次混合图库中的 8K 和 128 次连续 8K 节奏不同，不能合并。未控制文件或着色器缓存。上次 [Windows 连续 8K 变慢](../96abe5b/README.md)在本轮未复现。Linux 4K 启动中位数增加 7.55 毫秒。TIFF 的内存收益没有出现在 WebP 上。

### Numbered test build · 编号图库测试程序

| Separate 10,000-photo sessions / 独立万图会话 | [macOS](macos-arm64/endurance.json) | [Windows](windows-x86_64/endurance.json) |
| --- | ---: | ---: |
| Median scan, 11 trials, ms / 扫描中位 | 10.80 | 18.78 |
| Switch median / P95, ms / 切图中位及 P95 | 33.12 / 36.56 | 46.60 / 62.57 |
| Sparse 8K median, 10 steps, ms / 其中 10 次 8K 中位 | 158.19 | 46.37 |
| Peak / idle end, MiB / 峰值及静置结束 | 214.05 / 209.84 | 144.87 / 44.18 |

Native test builds checked 10,001 textures and 801 native readbacks each. These figures include validation overhead. Memory is process RSS on macOS and working set on Windows. The [Mac](macos-arm64/readback.json) and [Windows](windows-x86_64/readback.json) inventories list the image readbacks and file hashes.

每个原生测试程序核对 10,001 份纹理和 801 次原生回读，数据包含检查开销。macOS 使用进程 RSS，Windows 使用工作集。[Mac](macos-arm64/readback.json) 与 [Windows](windows-x86_64/readback.json) 清单列出画面检查与文件摘要。

## Local Linux · 云端 Linux

The locked default and release tests each passed 114 cases. The headless build passed 78. The optional HEIC configuration passed 18 file and format tests. One separate test checked the ICC timestamp of the generated color charts. These sets overlap. The viewer and its examples used Rust 1.101.0 with the locked dependency graph.

默认配置和优化配置各通过 114 项测试，无桌面配置 78 项，可选 HEIC 配置的文件与格式测试 18 项，另有 1 项测试检查生成色卡的 ICC 时间戳。各组有重叠。查看器与示例程序使用 Rust 1.101.0 和锁定依赖。

- X11 checked fit, 1:1 detail and fit again at 100%, 125%, 150%, 175% and 200% on JPEG, PNG and TIFF. An initial development check mistakenly used a legacy JPEG without fine lines. The direct pixel check showed no contrast. We regenerated it from this checkout and repeated the full test.
- An isolated Wayland session matched the Unicode clipboard path and every pixel of a 192 × 192 image. On both backends, AT-SPI, the GTK file and folder picker, cancellation, natural ordering, file manager selection and source integrity passed. The local setup used the workspace Weston library and module paths. The disposable portal bus used the standard data search path, with the test processes pointing to the workspace portal programs.
- The separate native test application checked navigation, transforms, image and path clipboard contents, gesture handling, playback, shortcuts, comparison, settings, drops, slideshow and restored detail. All 18 originals matched after shutdown. The distribution binary excludes this harness and the optional HEIC decoder.

- X11 在 JPEG、PNG、TIFF 上核对了适应窗口、原始尺寸细线与恢复适应窗口，覆盖 100%、125%、150%、175% 和 200%。首次开发检查误用了旧 JPEG 样本，独立读取像素确认指定位置没有细线。按本次源码重新生成后完整复测。
- 独立 Wayland 会话核对中文剪贴板路径及 192 × 192 图像的每个像素。X11 和 Wayland 均通过 AT-SPI、GTK 文件和目录选择、取消、自然排序、文件管理器选中目标及原图校验。Weston 使用工作区内的库和模块。测试总线沿用标准数据搜索目录，测试进程显式使用工作区的门户程序。
- 独立原生测试程序核对浏览、变换、图像与路径剪贴板、手势、播放、快捷键、对比、设置、拖放、幻灯片及恢复清晰细节。关闭后 18 份原图全部一致。分发版不含测试工具或可选 HEIC 解码器。

## Dependencies · 依赖

The [audit job](https://github.com/wudi341/LumaView/actions/runs/52218018593) checked 701 registry archives, 36,344 source files and two local adapters. The direct TIFF dependency reuses 0.11.3 from the existing lockfile. With [1,695 RustSec advisories](https://github.com/RustSec/advisory-db/tree/a2b2d223778c83426a56eee2f20ae3eb3127c50e), no listed vulnerability matched. Five indirect dependencies were flagged as unmaintained. Keep checking for compatible upstream updates.

[审计任务](https://github.com/wudi341/LumaView/actions/runs/52218018593)复核了 701 个注册表归档、36,344 个源文件和两个本地适配包。直接读取 TIFF 复用锁文件原有的 0.11.3 版。[1,695 条 RustSec 公告](https://github.com/RustSec/advisory-db/tree/a2b2d223778c83426a56eee2f20ae3eb3127c50e)中没有命中已列出的漏洞。五个间接依赖标记为停止维护，需持续关注兼容的上游更新。

| Crate / 包 | Version / 版本 | Advisory / 公告 |
| --- | --- | --- |
| paste | 1.0.15 | [RUSTSEC-2024-0436](https://rustsec.org/advisories/RUSTSEC-2024-0436.html) |
| ttf-parser | 0.25.1 | [RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192.html) |
| zbus_names | 4.3.5 | [RUSTSEC-2026-0371](https://rustsec.org/advisories/RUSTSEC-2026-0371.html) |
| zvariant | 5.15.1 | [RUSTSEC-2026-0370](https://rustsec.org/advisories/RUSTSEC-2026-0370.html) |
| zvariant_derive | 5.15.1 | [RUSTSEC-2026-0372](https://rustsec.org/advisories/RUSTSEC-2026-0372.html) |
