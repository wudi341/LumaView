# Linux x86_64 · 5dd0700

[Build inputs and digests / 构建与摘要](contents.json) · [Test album / 验收图库](device-kit.json) · [Reproduction / 复测命令](../../../../../TESTING.md#paired-linux-builds--linux-同机交替对照)

**Local pre-release measurements.** This revision prevented a delayed writer from restoring a cleared path. A separate test found that an inactive instance could still display its previous menu after regaining focus. Disk contents stayed empty. Close older instances before switching versions. These observations cover Debian 13, Xvfb, Openbox and Mesa llvmpipe. They do not certify a device or a public release.

**本地预发布实测。** 此版本阻止了延迟保存写回已清空的路径。另一次测试发现，空闲进程重新获得焦点后仍能显示旧菜单，磁盘记录保持为空。升级前请退出所有旧实例。以下结果仅覆盖 Debian 13、Xvfb、Openbox 和 Mesa llvmpipe，实体设备和公开发布另行验收。

## Extracted default package · 默认配置成品

The two packaging masks yielded identical archives from the same binary. Changing the epoch changed the archive digest. Two invalid epochs failed and left the prior file intact. We verified all eight members, including the licenses, and the program's compiled features. The X11 format checks observed local sockets without IPv4 or IPv6 sockets or connections on the tested paths. The twenty-file device kit showed 19 images and the expected HEIC diagnostic. All input hashes matched.

同一程序以两种默认权限打包，归档摘要相同。改变时间戳后摘要变化，两次非法时间戳均被拒绝，已有归档未改动。逐项核对八个成员、许可和实际编译选项。X11 格式检查观察到本地套接字，未发现 IPv4 或 IPv6 套接字或连接。验收图库的 19 张图片正常显示，HEIC 按预期开关提示，全部源文件摘要一致。

The [X11 tests](x11.json) checked real menu and toolbar interactions, the two-process save order, watcher reloads on temporary copies, five DPI scales and large-image detail after fast navigation. X11 and Wayland also passed the file and folder portal, cancellation, Thunar selection and accessibility checks. The Wayland clipboard matched the Unicode path and all 192×192 RGBA pixels.

[X11 测试](x11.json)覆盖实际菜单和工具栏操作、双进程保存顺序、临时文件替换后的自动刷新、五档缩放和快速翻页后的大图细节。X11 与 Wayland 均通过文件及目录选择、取消、Thunar 定位和无障碍检查。Wayland 剪贴板中的中文路径与 192×192 全部 RGBA 像素匹配。

| Check / 项目 | Result / 实测 |
| --- | ---: |
| [10,000 files / 万图扫描](x11.json), two galleries, median of 11 each | 11.555 / 10.662 ms |
| [800 changes / 批量变更](x11.json), insert / move out | 127.690 / 124.364 ms |
| [1080p / 24 steps](warm.json), median / P95 | 20.36 / 59.70 ms |
| [Standalone 8K / 8K 单开](warm.json), first pixels / additional time to 1:1 / peak | 323.88 / 327.40 ms / 139.20 MiB |
| [8K / 96 steps](large.json), median / P95 / resume after rest | 24.18 / 47.13 / 202.53 ms |
| [8K gallery / 图库](large.json), peak / after rest | 252.09 / 211.88 MiB |
| [Idle after 24 steps / 切换后静置十秒](warm.json), RSS / one logical CPU | 154.55 MiB / 0.999% |

In [two more trials](idle-survey.json) after 24 steps each, idle CPU over 45 seconds averaged 0.378% with AT-SPI disabled and 0.466% with it enabled. The controls on either side of both periods produced XDamage events. Neither idle period did. The first invocation of the measurement helper stopped before launching the viewer because the disposable settings backend was missing. We ran it again with that backend configured in the private D-Bus session.

[另外两组](idle-survey.json)各翻页 24 次后，关闭与打开 AT-SPI 时的 45 秒静置平均占用分别为单个逻辑核的 0.378% 和 0.466%。前后对照均触发 XDamage 事件，静置期间均为零。首次运行测量脚本时，缺少临时设置后端，脚本在启动查看器前停止。随后在独立 D-Bus 会话中启用内存设置后端并完成两组测试。

[Two 1080p launch series](cold.json) used temporary copies, checked executable and image page residency and varied the Mesa shader cache. The timer starts at process creation and stops on matching client pixels. Shared libraries and other caches may be warm. We did not drop system caches.

[两轮 1080p 启动](cold.json)使用临时副本，检查程序和图片文件页驻留情况，分别控制 Mesa 着色器缓存。从创建进程计时至客户区出现正确像素。共享库与其他缓存可能已预热，未清空全机缓存。

| File and shader state / 文件与着色器状态 | n | Median map ms | Median first ms | P95 first ms |
| --- | ---: | ---: | ---: | ---: |
| Cold, new shaders / 文件冷、着色器空 | 30 | 232.14 | 1,099.34 | 1,521.31 |
| Cold, reused shaders / 文件冷、复用着色器 | 30 | 178.86 | 210.43 | 593.38 |
| Both reused / 均复用 | 30 | 152.44 | 195.45 | 566.37 |

## ThinLTO experiment · 链接优化对照

[A and B digests and statistics / 两组摘要与统计](paired.json)

Two clean builds used the same 66 local inputs, 457 compiled packages and 547 fresh compiler artifacts. A used the default release settings. B added `CARGO_PROFILE_RELEASE_LTO=thin`. Both used Rust 1.101.0, identical path remapping and stripping. The executable shrank from 38,691,352 to 38,384,496 bytes. The archive grew from 15,627,309 to 15,641,505 bytes. B was used only for measurement.

两组构建均使用 66 项相同的本地输入、457 个包和 547 项全新编译产物。A 使用默认发行配置，B 增加 `CARGO_PROFILE_RELEASE_LTO=thin`。两组均使用 Rust 1.101.0 和相同的路径映射及符号移除流程。可执行文件由 38,691,352 字节降至 38,384,496 字节，压缩归档由 15,627,309 字节增至 15,641,505 字节。B 只用于对照。

For each row below, the order was ABBA then BAAB. All trials used a fresh process and a private configuration directory. Launch medians pool 20 observations per build and condition. These trials were separate from the 90 launches above. The P95 column uses the nearest rank. All values are milliseconds.

各组先运行 ABBA，再运行 BAAB，每轮使用新进程和独立配置目录。每种启动条件各版本汇总 20 个样本，与上文 90 次启动相互独立。P95 采用最近秩，单位均为毫秒。

| JPEG / 条件 | A median | B median | A P95 | B P95 |
| --- | ---: | ---: | ---: | ---: |
| [1080p](paired-cold-fixtures-1.json) · cold, new shaders / 冷文件、空着色器 | 1,066.68 | 1,062.55 | 1,303.52 | 1,351.54 |
| 1080p · cold, reused shaders / 冷文件、复用着色器 | 210.21 | 195.66 | 467.51 | 248.35 |
| 1080p · both reused / 均复用 | 187.69 | 198.00 | 258.21 | 392.02 |
| [8K](paired-cold-large-1.json) · cold, new shaders / 冷文件、空着色器 | 1,139.50 | 1,087.07 | 1,384.99 | 1,396.27 |
| 8K · cold, reused shaders / 冷文件、复用着色器 | 303.79 | 288.63 | 384.89 | 347.70 |
| 8K · both reused / 均复用 | 277.75 | 273.43 | 367.18 | 312.16 |

Each browsing trial made three laps of 32 distinct 8192×5462 JPEGs with prefetch enabled, a 64 MiB cache and 100 ms dwell after confirming each title and pixel marker. All 1,536 steps also had a corresponding XDamage event. The test checked a five-second pause, resume and the result of seven reverse key presses. The last two columns are medians of four process measurements per build. Times are in milliseconds except for total navigation CPU time.

每轮 32 张不同的 8192×5462 JPEG 连续三圈，开启预取，缓存 64 MiB。逐张核对标题与像素标记，确认后停留 100 毫秒。1,536 次切换都观察到对应的 XDamage 事件。另测五秒暂停、恢复和七次反向连按后的最终选择。最后两列取各版本四次进程测量的中位数。除导航 CPU 时间外，其余时间单位为毫秒。

| Window / 窗口 | Build | Steps | Median | P95 | Max | Peak RSS MiB | CPU s |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [980×680](paired-browse-large-1.json) | A | 384 | 23.58 | 46.40 | 154.30 | 253.56 | 21.80 |
| 980×680 | B | 384 | 23.66 | 66.48 | 171.25 | 253.78 | 22.75 |
| [1960×1360](paired-browse-large-2.json) | A | 384 | 39.17 | 82.58 | 301.31 | 336.58 | 24.98 |
| 1960×1360 | B | 384 | 38.80 | 88.15 | 491.94 | 332.93 | 27.24 |

**Keep A for now.** B helped some launch conditions, but both P95 switching times and both navigation CPU medians rose. A also had a slow 2× resume at 426.09 ms. Four processes per build on a shared machine are insufficient to predict performance on Metal or Direct3D. Repeat on physical devices before changing compiler defaults.

**保留 A。** B 在部分启动条件下有改善，但两档切换 P95 及导航 CPU 时间中位数都增加。A 也有一次双倍缩放暂停后恢复耗时 426.09 毫秒的慢样本。共享主机上每个版本各四个进程的数据无法推断 Metal 或 Direct3D 表现。更改默认编译配置前应在实体设备复查。
