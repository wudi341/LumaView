# LumaView v1.0.0-beta.1 · 8528d7d

**[Download the public beta / 下载公开测试版](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1)** · [SHA-256](SHA256SUMS.txt) · [Source / 源码](https://github.com/wudi341/LumaView/commit/8528d7dead8cfe0c16eb52cb243da60e8c8b6dbf) · [CI](https://github.com/wudi341/LumaView/actions/runs/52150813845/attempts/2) · [Audit / 审计](https://github.com/wudi341/LumaView/actions/runs/52150813849/attempts/2)

The first public beta was published on 2026-12-27. The annotated tag resolves to the code tested on all three platforms. Both workflows passed on attempt 2. The release is marked **Pre-release**. It has no stable designation. The [build manifest](builds.json) identifies every job, executable, build archive and downloadable file.

首个公开测试版发布于 2026-12-27。带注释的标签指向三个平台共同验收的源码。两项工作流均在第 2 次运行通过。GitHub 标为 **Pre-release**，没有发布稳定版。[构建清单](builds.json)列出各端作业、程序、构建附件和下载文件。

## Package verification · 成品核验

We verified the three build ZIPs and two measurement archives against GitHub digests, staged the five packages twice, then [downloaded all six public files again](downloads.json) without signing in. The five packages and checksum file matched their respective staged files byte for byte. GitHub also generates two source archives. Those are outside the five-package manifest.

三个构建 ZIP 和两个测量归档均与 GitHub 摘要匹配。分别在工作树和干净检出中核验五个成品，发布后又[匿名下载全部六个附件](downloads.json)。五个安装包与校验文件均和验收文件逐字节相同。GitHub 自动生成的两份源码归档不在五项校验清单中。

| Platform / 平台 | Checks / 检查范围 |
| --- | --- |
| macOS 15 arm64 | Ad hoc signature, app ZIP, read-only DMG, Launch Services, native chooser and Metal readback. The nine app files and execute flags matched between DMG and ZIP. 临时签名、挂载、系统打开、对话框和渲染回读均通过。DMG 与 ZIP 中九个应用文件及执行权限一致。 |
| Windows Server 2025 x64 | Portable ZIP, per-user setup, Open With, existing default associations, uninstall, native chooser and Direct3D readback. All six installer payloads matched the ZIP. 用户级安装、打开方式、默认关联、卸载、对话框和渲染回读均通过。独立读取 Inno Setup 6.7.0 的六个文件，与便携 ZIP 对照一致。 |
| Ubuntu 24.04 x86-64 | Repeated packaging under two file modes, extracted X11 and Wayland tests, accessibility and local socket checks. 两种默认权限下重新打包，比较摘要。解压后验证 X11、Wayland、无障碍和本地图片打开时的网络行为。 |

The [earlier Linux build](../linux-x86_64/8528d7d/README.md) and the [GNU Windows compatibility tests](../cross-compile/8528d7d/README.md) used separate binaries built on Linux. The results below use the release jobs identified above. The Windows download is an MSVC build.

[同提交的 Linux 本地构建](../linux-x86_64/8528d7d/README.md)和 [Windows GNU 兼容性检查](../cross-compile/8528d7d/README.md)使用不同程序。下方数据来自本次发布所用作业。公开的 Windows 包使用 MSVC 工具链。

## Packaged programs · 随包程序

The first-frame timer starts at application entry and ends at a frame callback after painting the requested image. Each launch starts a fresh process with temporary preferences. Host file and shader caches were uncontrolled. The numbers do not measure physical screen latency.

首帧时间从应用入口计到指定图片绘制后的一次帧回调。每次启动独立进程并使用临时偏好，未控制托管主机的文件及着色器缓存。未测实体屏幕延迟。

| Median frame / peak RSS · 首帧中位数 / 峰值内存中位数 | 1080p · n=5 | 4K · n=3 | 8192 × 5462 · n=3 |
| --- | ---: | ---: | ---: |
| [macOS](macos-arm64/startup.json) | 200.8 ms / 73.31 MiB | 198.0 ms / 78.33 MiB | 353.5 ms / 72.78 MiB |
| [Windows](windows-x86_64/startup.json) | 73.1 ms / 52.03 MiB | 114.5 ms / 59.66 MiB | 280.6 ms / 58.84 MiB |

The 8K series uses 32 JPEGs with a 100 ms dwell outside each timing interval. The native jobs use one lap each. The downloaded Linux executable ran three laps on Debian 13 under Xvfb, Openbox and llvmpipe, using X11 window readback and a 64 MiB cache. Compare results within the same platform and timing method.

8K 相册含 32 张 JPEG，每步另停留 100 ms。原生作业各跑一轮。Linux 从已核验的下载包解出，在 Debian 13、Xvfb、Openbox、llvmpipe 下跑三轮，使用 X11 窗口回读和 64 MiB 缓存。建议在同平台、相同计时边界内对照。

| 8K JPEG | Steps / 次数 | Median / 中位 | P95 | Max / 最长 | Peak / 峰值 |
| --- | ---: | ---: | ---: | ---: | ---: |
| [macOS](macos-arm64/gallery.json) | 32 | 30.10 ms | 98.88 ms | 116.61 ms | 168.14 MiB |
| [Windows](windows-x86_64/gallery.json) | 32 | 18.42 ms | 110.87 ms | 112.47 ms | 131.85 MiB |
| [Linux X11](linux-x86_64/large.json) | 96 | 19.41 ms | 35.03 ms | 96.62 ms | 245.62 MiB |

## Large folders · 大目录

[macOS 1,000](macos-arm64/library.json) · [Windows 1,000](windows-x86_64/library.json) · [macOS readbacks / 回读](macos-arm64/readback.json) · [Windows readbacks / 回读](windows-x86_64/readback.json)

The 1,000-file trials used the packaged programs. The following 10,000-image sessions used **separate optimized test executables** with native readback support. We checked all input hashes, 10,001 textures including wraparound and 801 native readbacks on each platform. All 100 sampled cache byte counts and the post-idle sample stayed within the 64 MiB cache budget. The budget governs cached pixels. Process RSS and GPU allocation have different scopes.

千图测试运行随包程序。下表的万图测试使用**独立编译的优化测试程序**，开启原生回读。每端均核对输入摘要、含循环返回的 10,001 次纹理和 801 次原生回读。100 次缓存采样和空闲后采样均未超过 64 MiB。缓存预算仅约束缓存像素，进程常驻内存和显存另计。

| Host / 主机 | Median scan of 11 / 扫描中位数 | Median / 中位 | P95 | Maximum / 最长 | Peak / 峰值 | After ~5 s / 空闲后 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [macOS](macos-arm64/endurance.json) | 11.675 ms | 33.13 ms | 36.60 ms | 233.03 ms | 208.84 MiB | 204.50 MiB |
| [Windows](windows-x86_64/endurance.json) | 17.341 ms | 46.45 ms | 62.34 ms | 172.24 ms | 144.12 MiB | 39.88 MiB |

Both five-second idle CPU samples rounded to 0% at the recorded resolution. The ten sparse 8K steps took a median of 208.28 ms on macOS and 147.91 ms on Windows. The overall percentile hides this wait. These trials use no added dwell.

两端五秒空闲 CPU 在采样精度内均为 0%。混排中只有十张 8K 图片，单看这些步骤，macOS 和 Windows 的中位延迟分别为 208.28 ms 与 147.91 ms。整体百分位无法反映这段等待。本组没有额外停留时间。

## Downloaded Linux package · 下载的 Linux 程序

[Archive / 包内容](linux-x86_64/contents.json) · [X11](linux-x86_64/x11.json) · [45 launches / 45 次启动](linux-x86_64/cold.json) · [Warm and detail checks / 常规与细节](linux-x86_64/warm.json) · [Device kit / 样本](device-kit.json)

We measured process launch to matching window pixels with a 1080p JPEG, 15 times per condition. For cold files we verified zero resident pages on temporary copies of the executable and JPEG. We did not flush system caches. With cold files and an empty shader cache, first pixels took a median of 840.28 ms. With reused shaders, cold files took 158.55 ms and reused files 143.43 ms. The shader work is specific to the software renderer.

以 1080p JPEG 从启动进程量到窗口像素匹配，每种条件各 15 次。冷文件组只核对程序和图片临时副本的驻留页数为零，不清空系统缓存。程序和图片冷、着色器缓存为空时，首图中位耗时 840.28 ms。复用着色器后，冷文件 158.55 ms，复用文件 143.43 ms。软件渲染着色器成本取决于本次环境。

Two 10,000-file scans took a median of 9.845 and 9.853 ms across 11 samples each. Inserting and removing 800 photos took 125.96 and 123.78 ms. After 24 full HD steps and ten idle seconds the process used 148.67 MiB RSS and 0.30% of one CPU. The image kit produced 19 expected frames, one expected HEIC error and 20 unchanged hashes. Clearing or disabling history kept older windows from restoring paths after reactivation and restart.

两组万图扫描各 11 次，中位耗时 9.845 与 9.853 ms。批量移入、移出 800 张图各用 125.96 与 123.78 ms。连续切换 24 张 1080p 后静置十秒，进程常驻 148.67 MiB，单核占用 0.30%。样本包得到 19 个预期帧和一次预期 HEIC 提示，20 份摘要均相符。清空或关闭历史后，旧窗口重新激活和重启均未恢复旧路径。

**Still open / 待验收** · [Physical devices](../../../ACCEPTANCE.en.md) · [实体设备清单](../../../ACCEPTANCE.md). Multiple monitors, real touchpads, hardware GPUs, color-managed displays, Gatekeeper and SmartScreen still require hands-on tests. 多屏、真实触控板、硬件加速、色彩管理显示器与系统下载安全提示仍待实机验证。
