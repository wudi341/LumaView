# LumaView 1.0.0-beta.1 · a929dcc

**Archive only. Do not run or distribute the older Linux builds. / 仅保留历史记录，请勿使用或分发旧 Linux 包。** [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html)

[Source / 源码](https://github.com/wudi341/LumaView/commit/a929dccfa1f713070a31b1d12f78b1ffdb6033e0) · [Three desktop jobs / 三端构建](https://github.com/wudi341/LumaView/actions/runs/52099199887) · [Repository audit / 仓库审计](https://github.com/wudi341/LumaView/actions/runs/52099200036) · [Builds / 构建清单](builds.json) · [SHA-256](SHA256SUMS.txt)

**Private test build, 2026-12-27.** Both workflows passed on this exact commit. Use only this revision's checksum file. The [earlier build](../5358352/README.md) has the same filenames and different hashes. The [privacy review](../../../SECURITY-REVIEW.md) and [physical acceptance](../../../ACCEPTANCE.en.md) remain open.

**私有测试构建，2026-12-27。** 此提交的三端原生构建与仓库审计均通过。请核对此目录中的校验表，[上次构建](../5358352/README.md)的同名文件使用不同摘要。仓库仍待服务端隐私核查，稳定版仍需[实体设备验收](../../../ACCEPTANCE.md)。

## Packages · 成品

The desktop artifact digests matched GitHub. We checked each internal checksum, release feature report, executable hash, archive layout and license payload. The normal packages exclude the optional HEIC decoder and the native window test harness. Notice text matched the [per-target inventory](../README.md#license-inventory--许可明细). Each host's ordinary startup, gallery and library measurements used the executable from its package. Long native texture checks on macOS and Windows use separate optimized test binaries.

三个平台归档的摘要均与 GitHub 一致。逐项核对包内校验表、编译功能、程序散列、文件布局与[许可清单](../README.md#license-inventory--许可明细)。分发包未开启可选 HEIC 解码或原生测试功能。托管平台的普通启动、相册和千图测量均使用成品中的程序，万图纹理测试使用单独的优化测试构建。

| Target | Checks | 核验内容 |
| --- | --- | --- |
| macOS 15 arm64 | Ad hoc signature, read-only DMG, Launch Services, NSOpenPanel and Metal readback. All nine app files and execute flags also matched the ZIP in an independent unpack. | 临时签名、只读挂载、系统派发、选择器及渲染回读。独立解包比对九个文件、执行标志和 Applications 链接。 |
| Windows Server 2025 x64 | Portable ZIP, per-user install, Start menu, 14 Open With entries, native chooser, Direct3D readback and uninstall. All six Inno Setup payload files matched the portable files. | 便携包、用户级安装、菜单、14 项打开方式、原生对话框、渲染与卸载。独立读取安装器中的六个文件，保留默认应用。 |
| Ubuntu 24.04 x86-64 | Packaged viewer on X11 and Wayland. The format probe opened local sockets and no IPv4 or IPv6 sockets. | 验证真实分发程序、两种桌面后端及五档缩放。格式探针记录到了本地套接字，未观察到 IP 套接字调用。 |

Independent header checks used the executables identified in the build manifest. The arm64 Mach-O build command and Info.plist both specify macOS 12.0. Its SDK was 15.5 and all 18 linked library paths were in system directories. The numeric marketing version is 1.0.0 and the bundle build is 1.0.0b1. The x64 Windows GUI executable directly imports ICU, D3D11 and DXGI, with no dynamic MSVC runtime in its import table. The highest required GLIBC symbol version in the Linux ELF is 2.39. Header checks cannot establish that the app will run on every older system or identify every library loaded at runtime.

按构建清单中的程序散列独立核对文件头。Mac 的 Mach-O 构建命令和应用清单均指定最低系统 12.0，使用 SDK 15.5，18 个动态库路径均位于系统目录。数字版本为 1.0.0，构建标识为 1.0.0b1。Windows 图形应用直接导入 ICU、D3D11 和 DXGI，未见动态 MSVC 运行库导入。Linux ELF 的最高 GLIBC 符号版本为 2.39。静态信息不能覆盖运行时动态加载的所有组件，旧系统仍需实际验证。

The [device kit](../DEVICE-KIT.md) had [19 successful Linux renders](device-kit.json) plus the expected HEIC error. All 20 original hashes matched. In separate isolated desktop sessions the extracted program opened a Unicode path, selected it in Thunar, cancelled a directory chooser and navigated to the correct next image on both X11 and Wayland. Wayland clipboard bytes matched all 192×192 RGBA pixels. Clearing history, disabling it while another viewer was open, restarting and opting back in all passed.

Linux 解压程序重新验证了 20 份样本，19 份显示成功，HEIC 按预期提示未开启。原图散列均保持一致。两个独立桌面中，含中文、空格与井号的路径、文件管理器定位、取消目录选择及顺序浏览均通过。Wayland 剪贴板的 192×192 RGBA 像素一致。清空与关闭历史记录、旧进程继续切图、重启和再开启均通过。

## New regression checks · 新增回归

The [same-host comparison](../MIXED.md) covers 6,656 timed transitions and a separate detail test. At 2× the hosted tests on macOS and Windows confirmed that a 1080p image between two 4K JPEGs reached its full 1,920-pixel width without another scheduled read. The next 4K image used a 1,440-pixel preview. After stopping, its complete fit matched a fresh decode byte for byte. Checks included continuation to the last image with wrapping disabled, an unchanged 1,960-pixel 4K PNG texture, and 18 unchanged originals.

[同机性能对照](../MIXED.md)包含 6,656 次计时切换和一项独立细节测试。macOS 与 Windows 原生回归在两倍视图比例下确认，4K 之间的 1080p 一次显示完整 1920 像素，下一张 4K 使用宽 1440 的预览。停下后逐字节与独立解码结果比较，完整适应窗口画面一致。还检查了关闭循环时接手最后一张预览、4K PNG 的 1960 像素宽纹理保持不变，以及 18 张原图散列。

Both [Metal](macos-arm64/readback.json) and [Direct3D](windows-x86_64/readback.json) showed an increase from 0 to 207 in mean adjacent green-channel difference on the 8K detail strip when switching from fit to actual size. The Linux CI trace observed 753,309 bytes returned on a 753,300-byte JPEG after a 4K photo and a single 13,929,374-byte read pass for the 4K PNG at each of 1×, 1.25×, 1.5×, 1.75× and 2×.

两种原生回读中，8K 条纹测试区从适应窗口切换到原始尺寸后，相邻绿色通道平均绝对差值由 0 增至 207。Linux CI 记录了 4K 后的 1080p JPEG 只比文件大小多读 9 字节。五档缩放下，4K PNG 各自读取量均等于文件大小 13,929,374 字节。

## Startup and 8K browsing · 启动与大图切换

The first two rows show the median app-entry-to-frame-callback time followed by the median process peak. This closed-loop check uses temporary preferences and retains OS and driver caches. The hosted Windows device was Microsoft Basic Render Driver. The Mac test reported no specific GPU model. Neither test measures physical display scanout.

下表给出托管平台从应用入口到绘制后帧回调的中位耗时，以及进程内存峰值的中位数。测试使用临时偏好设置并保留系统与驱动缓存。Windows 使用 Microsoft Basic Render Driver，macOS 探针未报告 GPU 型号，均未测量实体显示器的扫描输出。

| Package / 成品 | 1920×1080 · n=5 | 3840×2160 · n=3 | 8192×5462 · n=3 |
| --- | ---: | ---: | ---: |
| [macOS](macos-arm64/startup.json) | 120.5 ms / 73.77 MiB | 130.4 ms / 78.78 MiB | 259.6 ms / 73.30 MiB |
| [Windows](windows-x86_64/startup.json) | 88.3 ms / 50.80 MiB | 195.9 ms / 58.44 MiB | 357.7 ms / 58.56 MiB |

For the 32-photo 8K series each step includes a separate 100 ms dwell outside the timed interval. The hosted tests made one pass using native frame callbacks. Linux X11 made three passes checking matching window titles and pixels. Timings between different runner allocations cannot isolate the effect of a code change. Use the [local paired trials](../MIXED.md) to compare releases under the same conditions.

以下使用 32 张 8K JPEG，每张确认显示后停留 100 毫秒，停留时间不计入切换延迟。托管平台用原生帧回调计时，一轮 32 步。Linux X11 按标题与画面确认，三轮 96 步。不同托管运行器之间的差异不能直接归因于代码改动。受控对照见[同机报告](../MIXED.md)。

| 8192×5462 JPEG | Median / 中位 | P95 | Peak / 峰值 | Idle / 空闲 |
| --- | ---: | ---: | ---: | ---: |
| [macOS](macos-arm64/gallery.json) | 27.84 ms | 56.22 ms | 183.09 MiB | 180.36 MiB |
| [Windows](windows-x86_64/gallery.json) | 71.96 ms | 110.06 ms | 134.19 MiB | 66.34 MiB |
| [Linux X11](linux-x86_64/browse.json) | 14.26 ms | 34.63 ms | 260.68 MiB | 188.01 MiB |

## Linux startup · Linux 启动

[Five per group / 每组 5 轮](linux-x86_64/cold.json) · [Fifteen more / 每组追加 15 轮](linux-x86_64/cold-extended.json) · [8K fit and idle / 原始尺寸与空闲](linux-x86_64/warm.json)

The downloaded program opened a 1080p JPEG on Debian 13, Xvfb, Openbox and Mesa llvmpipe. Time includes process creation and ends when the client shows the correct center marker. The two cold-file groups verified zero resident pages for temporary copies of the binary and image. No global caches were flushed. Column values are medians. The additional trials give the ranges in the last column.

在 Debian 13、Xvfb、Openbox 和 Mesa llvmpipe 下用下载程序打开 1080p JPEG。计时从创建进程开始，到客户区出现正确中央标记结束。两种冷文件条件都确认程序和图片临时副本的驻留页数为零。没有清空整机缓存。前两列为中位数，最后一列为追加测试的范围。

| Initial state / 初始状态 | n=5 | n=15 | Range / 范围 |
| --- | ---: | ---: | ---: |
| Cold files, empty shaders / 文件页冷，着色器空 | 1,038.22 ms | 980.23 ms | 856.26–1,222.97 ms |
| Cold files, reused shaders / 文件页冷，复用着色器 | 203.23 ms | 191.21 ms | 168.18–337.88 ms |
| Reused files and shaders / 均复用 | 193.28 ms | 182.27 ms | 155.19–284.94 ms |

After 24 changes of 1080p images, RSS fell from 215.39 to 158.17 MiB during ten seconds of idle time. CPU use was 0.70% of one logical CPU. In another launch an 8K image first appeared in 280.15 ms. Selecting actual size restored single-pixel detail in 310.70 ms, with a process peak of 140.77 MiB.

切换 24 张 1080p 照片后静置十秒，RSS 从 215.39 降至 158.17 MiB，CPU 为单个逻辑核的 0.70%。另一次直接打开 8K 图片耗时 280.15 毫秒，切换原始尺寸后用 310.70 毫秒恢复单像素细节，峰值 140.77 MiB。

## Long sessions · 万图浏览

Directory enumeration and natural sorting of 10,000 entries took a median of 9.703 ms on [macOS](macos-arm64/library.json), 18.048 ms on [Windows](windows-x86_64/library.json) and 10.389 ms on [Linux](linux-x86_64/scan.json) over 11 trials per platform. These times exclude decoding. The separate 1,000-image packaged runs recorded medians and P95s of 33.26 / 36.11 ms on macOS and 78.27 / 107.70 ms on Windows.

一万个文件的目录各做 11 轮枚举与自然排序，不计解码。macOS、Windows 与 Linux 的中位耗时依次为 9.703、18.048、10.389 毫秒。另用普通分发程序连续查看一千张图片，macOS 中位数与 P95 为 33.26 / 36.11 毫秒，Windows 为 78.27 / 107.70 毫秒。

Each long trial visited 10,000 distinct, visibly numbered JPEGs, wrapped and verified all source hashes. The hosted native-session builds made 10,001 texture checks and 801 Metal or Direct3D readbacks each. There was no added dwell. The Linux distribution binary ran with a 25 ms dwell after each confirmed 14-bit client pixel marker and title.

长测使用 10,000 张不同的编号 JPEG，回到首图后复核原图散列。托管原生测试各完成 10,001 次纹理验证和 801 次 Metal 或 Direct3D 回读，按键间不另加停留。Linux 使用原始下载程序，每次确认标题和 14 位像素标记后停留 25 毫秒。

| 10,000 changes / 万次切换 | Median | P95 | Maximum | Peak / 峰值 | Idle / 空闲 | CPU / 空闲单核 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [macOS](macos-arm64/endurance.json) | 33.10 ms | 36.33 ms | 163.62 ms | 267.62 MiB | 263.27 MiB | 0.198% |
| [Windows](windows-x86_64/endurance.json) | 77.91 ms | 94.09 ms | 139.89 ms | 139.44 MiB | 39.21 MiB | 0.312% |
| [Linux X11](linux-x86_64/endurance.json) | 7.96 ms | 25.12 ms | 260.39 ms | 416.45 MiB | 310.60 MiB | 0.466% |

![Native callback times grouped by input resolution / 按输入尺寸归类的帧回调耗时](by-size.svg)

On each hosted platform the 100 periodic image cache measurements stayed within the 64 MiB budget. The count of live base images fell from 59 to 14 during the pause. The corresponding buffer costs fell from 63.54 to 15.36 MiB. Process memory includes other allocations. The Windows working set fell from 104.71 to 39.21 MiB. Mac RSS moved from 263.39 to 263.27 MiB. The CPU sampling interval was approximately five seconds.

托管两端各 100 次缓存采样都未超出 64 MiB。静置后，存活基础图像从 59 张降至 14 张，缓冲计费从 63.54 降至 15.36 MiB。进程内还有其他分配。Windows 工作集从 104.71 降至 39.21 MiB，macOS RSS 从 263.39 降至 263.27 MiB。空闲 CPU 约取样五秒。

**Linux memory regression.** All 40 checkpoints in the first run showed 25 descriptors and 40 threads. Over 60 seconds of idle the RSS fell from 383.38 to 310.60 MiB. There were no idle damage events. Both positive controls generated one. [Six follow-up trials](../MEMORY-RECHECK.md) reproduced higher peaks and retained anonymous memory during small-image browsing. This is a limitation of this package.

**Linux 内存回归。** 首轮长测 40 个采样点均为 25 个文件描述符和 40 个线程。静置 60 秒后 RSS 从 383.38 降至 310.60 MiB。期间未检测到窗口重绘，前后两次主动操作都触发了重绘。[六轮复测](../MEMORY-RECHECK.md)确认此构建在以小图为主的图库中峰值升高，静置后保留的匿名内存也更多。

## What remains open · 待验收项目

Measurements from hosted runners, a software-rendered desktop or GPUI’s display scale override do not establish behavior on a physical screen. Real device testing still covers downloaded app warnings, multi-monitor scale changes, input hardware, display color, GPU memory and long-session stability. The macOS app is ad hoc signed and unnotarized. Windows files are unsigned.

托管运行器、软件渲染和 GPUI 缩放覆盖都不能替代实体设备。下载后系统警告、不同缩放的多屏切换、真实输入设备、色彩管理、显存和长时间运行仍待真机复核。macOS 应用仅有临时签名，未经公证。Windows 程序及安装器均未签名。
