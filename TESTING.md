# Testing and acceptance · 构建和验收记录

[Public beta / 公开测试版](docs/validation/1.0.0-beta.1/8528d7d/README.md) · [Other results / 其他记录](docs/validation/1.0.0-beta.1/README.md) · [Local 30,000 steps / 本地三万次切图](docs/validation/1.0.0-beta.1/linux-x86_64/8528d7d/README.md) · [Cross compilation / 交叉编译](docs/validation/1.0.0-beta.1/cross-compile/8528d7d/README.md) · [Physical devices / 实体设备](docs/ACCEPTANCE.en.md)

## Numbered galleries on the development branch · 开发版编号图库

[Latest package verification and 2× reverse lap / 成品复核与 2× 反向万图实测](docs/validation/1.0.0-beta.2/33433e5/README.md) · [All 10,000 timings / 全部切换记录](docs/validation/1.0.0-beta.2/33433e5/linux-x86_64/reverse-2x.json)

[First development comparison / 第一轮开发版对照](docs/validation/1.0.0-beta.2/fe64528/README.md) · [CI run / 三端构建](https://github.com/wudi341/LumaView/actions/runs/52180938352)

Run these commands on a disposable 24-bit X11 desktop at least 2560 × 1600 with a window manager, XTEST, XDamage and Python Xlib. Build the optimized `measure` example first. Use a new directory, two trusted builds of this project and their independently verified SHA-256 values. Do not compile while timing.

在至少 2560 × 1600 的一次性 24 位 X11 桌面运行，需窗口管理器、XTEST、XDamage 和 Python Xlib。先编译优化版 `measure`，使用新目录。对照程序与候选程序均应来自本项目且已独立核验 SHA-256。计时时避免同时编译。

```bash
target/release/examples/measure target/numbered --endurance 1024
pair=(python3 scripts/bench_pair_x11.py --mode numbered --blocks 1
      --baseline "$BASE" --baseline-sha256 "$BASE_SHA"
      --candidate "$NEXT" --candidate-sha256 "$NEXT_SHA"
      --fixtures target/numbered --steps 4096 --dwell 0.025)
"${pair[@]}" >target/numbered-forward.json
"${pair[@]}" --scale 2 --reverse >target/numbered-reverse.json
```

Each group runs A, B, B, A. A second group reverses the order. Numbered tests require whole laps. Timing begins before the arrow key and ends when both the title and image marker agree. The per-step record also identifies key dispatch and the first matching title. The extra dwell follows the match. CPU time covers the entire navigation interval. The eight-second idle sample includes XDamage activity checks on both sides. Preserve every slow observation.

每组按 A、B、B、A 顺序执行，第二组次序相反。编号图库按整圈运行。计时从派发方向键前到文件名、序号和图像标记全部匹配，逐步保留按键发出和首次标题匹配时刻。额外停留时间放在匹配后。CPU 时间涵盖整个浏览区间。静置八秒，前后各用一次界面变化确认 XDamage 能收到更新。保留全部慢样本。

The native library and endurance reports also include `by_resolution` in their navigation results. They use the application's frame callback, with separate readback checks in the instrumented endurance build. The wrap to scene 0 counts as an 8K step. The initial frame is excluded. P95 uses the nearest rank. These clocks do not measure latency on a physical display.

原生千图与万图报告的导航结果也提供 `by_resolution`，计时到程序的帧回调，万图专用构建另做回读检查。首帧不计入切换，循环回到第 0 张算一次 8K。P95 取排序后第 ⌈0.95 × 样本数⌉ 项。这些时钟无法测得物理屏幕的显示延迟。

## Startup and orientation · 启动与自动方向

[Matched package comparison on all three desktops / 三端一致视口的成品对照](docs/validation/1.0.0-beta.2/f8a94c9/README.md) · [Native run / 原生回归](https://github.com/wudi341/LumaView/actions/runs/52223332679)

[480 Linux launches, initial comparisons and the Mac geometry failure / Linux 480 次启动、初次同机对照与 Mac 视口失败记录](docs/validation/1.0.0-beta.2/3208c00/README.md)

[Why two gallery runs failed / 两次图库对照的失败原因](docs/validation/1.0.0-beta.2/96abe5b/README.md) · [Strip decoding and 1:1 pixels / 条带读取与原始像素](docs/validation/1.0.0-beta.2/64de5b3/STRIPS.md) · [Device kit / 实机验收图库](docs/DEVICE-KIT.md)

### Same-host comparison · 同机交错测试

The [comparison script](scripts/bench_beta_native.py) checks the repository's annotated Beta 1 tag and its target, then downloads the corresponding archive from the public release. It verifies the recorded archive size, SHA-256 and executable digest. On macOS it also checks the bundle signature. The viewer performs no download. The run command works offline, with GitHub credentials removed, and checks the candidate against the earlier packaged startup report.

[对照脚本](scripts/bench_beta_native.py)先检查本仓库 Beta 1 的带注释标签和目标提交，再从公开发布页下载对应归档。按留存的大小、SHA-256 和可执行文件摘要核验。macOS 另验应用签名。查看器不下载文件。执行步骤离线运行，移除 GitHub 认证变量，并以此前成品启动报告的散列核对候选程序。

In Native desktop, select **compare_beta** on main or include `[compare-beta]` in a main push. The comparison runs on GitHub-hosted Mac and Windows machines only. A separate `[endurance]` selection adds the longer numbered texture tests. To reproduce locally, set BIN to the absolute path of an independently verified executable in the extracted candidate package. Build the release examples first. Use a fresh, disposable desktop and output directory. The first command below is the only one of the three that needs a network connection.

在 Native desktop 的 main 分支选择 **compare_beta**，或在推送到 main 的提交说明中加入 `[compare-beta]`，可在 GitHub 托管的 Mac 和 Windows 运行器上启用对照。`[endurance]` 另行开启万图纹理检查。本地复测先编译优化版示例，将 BIN 设为已独立验证、从候选包解出的程序绝对路径，使用一次性图形桌面和全新输出目录。下方三条命令仅第一条需要联网。

```bash
python3 scripts/bench_beta_native.py fetch target/verified-beta-1
python3 scripts/bench_native.py --binary "$BIN" --output target/packaged-startup.json
python3 scripts/bench_beta_native.py run target/verified-beta-1 --binary "$BIN" \
  --startup target/packaged-startup.json --output target/paired-startup-and-gallery.json
```

A is the published beta. B is the new package. Each image has 16 matched launches in fresh processes in four blocks alternating ABBA and BAAB. The trial stores the two programs' executable digests and input hashes. It checks the initial texture dimensions, device, viewport and scale. Compare distributions within each host. The test does not control file or shader caches.

A 为公开测试版，B 为候选包。每张图取 16 次符合显示条件的独立进程启动记录，分四组交替执行 ABBA 和 BAAB。记录程序与输入散列，核对初始纹理尺寸、设备、视口与缩放。只在同一台机器内比较分布。文件和着色器缓存未受控制。

The `--check-window` timestamps start at entry to main. The application records GPUI platform creation, the launch callback, first successful image paint and the next frame callback. Decoding overlaps window creation. The boundaries are cumulative. The timer for the whole process also includes launch and shutdown. On older builds, individual startup phases are absent.

`--check-window` 从 main 入口计时。记录 GPUI 平台创建、启动回调、首次成功绘制图片和下一次帧回调。解码与建窗可以重叠，各时刻都是从同一起点累计的耗时。进程总时间还包括进程创建和退出。旧版本没有分段记录。

Before measuring navigation, both programs run one complete 300-image gallery in A, B order. These two warmups are stored separately in `gallery_warmups`. On the [first hosted Mac comparison](https://github.com/wudi341/LumaView/actions/runs/52186263238/job/161375204396) the first gallery had a 980 × 653 viewport and the other fifteen reported 980 × 656. That comparison failed. All 16 measured runs still require exactly the same viewport. Device, scale, processor count and source hashes must also match during warmup. No latency threshold selects samples.

正式计时前固定按 A、B 顺序各完整浏览一次 300 张图库，两个预热过程单独保存在 `gallery_warmups`。[首次托管 Mac 对照](https://github.com/wudi341/LumaView/actions/runs/52186263238/job/161375204396)中，首个图库视口为 980 × 653，后十五次为 980 × 656，因此对照失败。全部 16 次正式测量仍要求视口完全相同。设备、缩放、处理器数量和原图摘要在预热期间也必须一致。耗时不影响样本选择。

The [second Mac run](https://github.com/wudi341/LumaView/actions/runs/52214675456/job/161466384828) passed all eight mixed trials at 980 × 656. The consecutive 8K trials reported heights of 656, 653 and 654. The validation rejected the entire comparison. One initial warmup per program alone did not stabilize the desktop.

[第二轮 Mac](https://github.com/wudi341/LumaView/actions/runs/52214675456/job/161466384828)的 8 次混合图库测量均为 980 × 656，但连续 8K 组出现 656、653 和 654 三种高度。整组对照再次被拒绝。单独给每个程序预热一次无法保证桌面尺寸稳定。

A [third Mac run](https://github.com/wudi341/LumaView/actions/runs/52218018632/job/161477097610) reached the timing step after successful package and endurance tests. The first set of launch comparisons had inconsistent display information, before the gallery calibration ran. That revision did not log the differing fields, so the exact cause is unknown.

[第三轮 Mac](https://github.com/wudi341/LumaView/actions/runs/52218018632/job/161477097610)通过成品和万图测试，进入性能对照。首组启动记录已出现显示条件不一致，尚未进入切图校准。该版本没有记录具体差异字段，因此原因未能确定。

The harness now fixes one viewport before running either comparison. At least two of the three independent packaged 8K startup checks must agree on height. Width, device and scale must be identical. Every accepted launch and gallery must use this exact viewport. On macOS each process starts after a four-second pause outside the timer. A different height is recorded in full in `other_launch_viewports` or `other_viewports`, with the input, position and build. Only that slot may be repeated, at most twice per slot, 16 times across all 80 launch positions and six times across all 16 gallery positions. Other platforms never repeat a mismatched slot.

脚本在两项对照开始前就固定视口。独立的 3 次 8K 成品启动检查中，至少 2 次的高度须一致。宽度、设备与缩放须全部相符。所有纳入对照的启动与切图记录都必须与这个视口完全一致。macOS 每次启动进程前额外等待 4 秒，计时不含等待时间。高度不符时把该次完整记录、输入、位置与构建标识写入 `other_launch_viewports` 或 `other_viewports`。仅复测同一位置，每个位置最多补测两次，80 个启动位置累计最多补测 16 次，16 个切图位置累计最多补测 6 次。其他平台不会重测尺寸不符的记录。

Device, scale, width and reported processor count changes fail immediately. There is no retry for performance, image, digest or process failures. Incomplete runs fail the job and can leave a separate `*.incomplete.json` diagnostic file. Never use that file as a successful benchmark.

设备、缩放、宽度或已报告的处理器数量变化立即判为失败。性能高低、图像错误、摘要不符或进程失败均不会触发复测。未完成的对照会使任务失败，可能留下独立的 `*.incomplete.json` 诊断文件。该文件不能作为通过的性能报告。

Each gallery runs in two blocks. The numbered one has 300 JPEGs with no added dwell. The second has 32 consecutive 8K JPEGs with 100 ms between display and the next request. The two cases have different sample counts and pacing. Never pool their results. These package checks use the frame callback. Native texture readback uses the separate test build.

每组图库按两组顺序交错运行。第一组为 300 张编号 JPEG，显示后不另加停留。第二组为 32 张连续 8K JPEG，显示后额外停留 100 毫秒。两者的样本量和节奏不同，不能混合汇总。成品检查计时至帧回调，原生纹理回读使用独立的测试构建。

### Portrait cold starts on Linux · Linux 竖图冷启动

`measure --portraits` writes a generated 6000 × 4000 RGB raster to uncompressed TIFF and lossless WebP, both tagged for a clockwise quarter-turn. In a 1× X11 session, the cold test waits for both color marks in the expected positions on the 4000 × 6000 portrait. It samples the child process high-water mark immediately after detecting those pixels. Only temporary file copies receive the page-cache advice. Verify zero resident pages for both files in the cold trials.

`measure --portraits` 将同一张 6000 × 4000 RGB 测试图写为未压缩 TIFF 和无损 WebP，两者均标记顺时针旋转 90 度。1× X11 测试等待两个色块同时出现在 4000 × 6000 竖拍画面的正确位置，随后立即读取子进程的内存高水位。缓存提示只作用于临时副本。冷文件组必须核对程序和图片的驻留页数均为零。

```bash
target/release/examples/measure target/portraits --portraits
for format in tiff webp; do
  python3 scripts/bench_pair_x11.py --mode cold --portrait "$format" \
    --baseline "$BASE" --baseline-sha256 "$BASE_SHA" \
    --candidate "$NEXT" --candidate-sha256 "$NEXT_SHA" \
    --fixtures target/portraits --blocks 2 --runs 3 >"target/cold-$format.json"
done
```

### Large TIFF strips and PNG · 大幅 TIFF 条带与 PNG

For a 44.75 MP landscape use the same generated pattern in both formats. Run the following in the isolated desktop described above. The test checks the red center of the displayed image. It times the chart separately from the portrait with its two orientation markers. Run `scripts/ci-x11.sh` with `--check-dpi` on a dedicated 2560 × 1600 X11 display to also test fine lines at actual size across five scale factors.

横图对照使用两种格式存储同一幅约 4,475 万像素的图案。在上述隔离桌面执行以下命令，等待中心红块出现。与检查两处方向标记的竖图分开计时。使用独立的 2560 × 1600 X11 桌面运行 `scripts/ci-x11.sh` 并传入 `--check-dpi`，可额外核对五档缩放比例下原始尺寸的细线。

```bash
for format in tiff png; do
  target/release/examples/measure "target/landscape-$format" "--$format"
  python3 scripts/bench_pair_x11.py --mode cold --chart "$format" \
    --baseline "$BASE" --baseline-sha256 "$BASE_SHA" \
    --candidate "$NEXT" --candidate-sha256 "$NEXT_SHA" \
    --fixtures "target/landscape-$format" --blocks 2 --runs 3 >"target/landscape-$format.json"
done
```

### Tiled TIFF and high-depth color · 分块 TIFF 与高位深颜色

[Tiled TIFF and high-DPI panning / 分块 TIFF 及高 DPI 拖拽](docs/validation/1.0.0-beta.2/2e3b820/TILES.md) · [Three-host results and limitations / 三端结果与限制](docs/validation/1.0.0-beta.2/2e3b820/README.md)

Run `cargo test --locked --test tiff_tiles --test tiff_strips` and `cargo test --locked --lib decode::`. The [independent LZW input](tests/fixtures/README.md) has a horizontal predictor, 16-bit big-endian samples and a short right tile. Check every pixel after EXIF rotation and a crop across the tile boundary. A counting reader also checks the bytes read for rectangles touching one, two or four tiles. The filter tests include half-level rounding and a saturated 65,535-pixel row.

在仓库根目录运行上述命令。[独立编码的 LZW 样本](tests/fixtures/README.md)采用水平预测和大端 16 位颜色，右侧图块包含填充。测试逐像素核对 EXIF 转正与跨图块裁剪。用读取字节计数确认裁剪仅需相交的 1、2 或 4 个图块，另外检查颜色舍入和宽度 65,535 的全白扫描行。

On an isolated graphical desktop, run `python3 scripts/probe.py --binary "$NEXT" --formats` with a verified distribution build and the release `measure` example. The fixture must produce a single 128 × 208 frame and retain its file hash. On Windows use `python` and the executable path. This checks the application's paint callback. Color and edge fidelity need separate pixel tests.

在一次性图形桌面中，使用已验证的分发程序和 release 模式的 `measure` 运行上述探针。Windows 可用 `python` 并指定实际 EXE 路径。该样本必须产生一帧 128 × 208 的画面，文件散列不变。回调仅用于确认已绘制，颜色和边缘细节另做像素检查。

When comparing the 22-image [device kit](docs/DEVICE-KIT.md) across hosts, check the four `Kit member` digests in each job. The digest of the uncompressed `SHA256SUMS.txt` covers the names and hashes of all 22 images. The other three describe the enclosed documents. Use the digest of the ZIP itself when checking a download.

跨平台比对 [22 张验收图库](docs/DEVICE-KIT.md)时，核对每个任务的四条 `Kit member` 摘要。解压后的 `SHA256SUMS.txt` 摘要覆盖 22 张图片的名称和散列，其余三条对应随附文档。校验下载文件时使用整个 ZIP 的摘要。

Only the temporary copy of the bundled SVG is normalized to LF. Changing the checkout's line endings must leave the manifest unchanged. To check the X11 window test on its own, generate the standard album with the current release `measure` example. Run `python3 scripts/lifecycle_x11.py --binary "$NEXT" --fixtures "$ALBUM" --cycles 90` on an isolated X11 desktop with an EWMH window manager. Each new-window command requires both X11 input focus and window manager activation. Closing ends when only the original photo window remains visible. The additional time until focus is confirmed is recorded as `focus_wait_ms`.

仅将图库内 SVG 的临时副本统一为 LF。检出目录的换行差异不应影响清单。单独复测 X11 多窗口时，先用当前 release 版 `measure` 生成默认图库，再在支持 EWMH 的独立 X11 桌面执行上述命令。每次发出新建窗口快捷键前同时核对键盘焦点与窗口管理器的活动窗口。关闭计时止于仅原图窗口可见，之后确认焦点的耗时记入 `focus_wait_ms`。

## Reproducing the beta checks

### Recent file privacy · 最近记录隐私

Before the fix two new Rust tests failed. In an isolated X11 session, one viewer was paused with one pending path while the other used Settings. Leaving history off kept the list empty. Clearing or turning history off and back on each allowed one stale path to return. All 24 source hashes matched.

With the fix all three scenarios passed. The 95 optimized tests, 67 headless tests and 18 optional HEIC integration tests passed, with some overlap. The [Mac and Windows checks](docs/validation/1.0.0-beta.1/history-cross-checks.json) cover compilation through type checking and Clippy only.

The [two-process check](scripts/verify_history_x11.py) runs from `scripts/ci-x11.sh` on a disposable Openbox desktop. It delays a save under the settings lock, suspends only its own child process, checks the second process has saved the change, resumes the first and confirms an atomic replacement. Two further file changes use temporary copies with distinct visible markers. The test also checks the next explicit open, file permissions, unknown settings, original hashes and clean shutdown.

修复前两项新增 Rust 测试失败。在隔离 X11 桌面暂停一个有一条待保存路径的进程，另一个实例通过设置修改记录。保持关闭时列表为空。清空以及关闭后重新开启两种情况下均恢复了一条旧路径。24 张源图散列保持一致。

修复后三种场景均通过。优化构建、无桌面、可选 HEIC 集成测试分别通过 95、67 和 18 项，各组存在重叠。[Mac 和 Windows 检查](docs/validation/1.0.0-beta.1/history-cross-checks.json)仅覆盖类型检查和 Clippy。

[双进程检查](scripts/verify_history_x11.py)由 `scripts/ci-x11.sh` 在一次性 Openbox 桌面运行。使用设置文件锁延迟保存，仅暂停自行启动的子进程，核实另一实例已保存后恢复并检查文件确实发生了原子替换。再用两次带不同像素标记的临时副本替换验证自动刷新。另查下一次主动打开、配置权限、未知键、原图散列和正常退出。

### Returning to a viewer · 切回窗口

[Window samples / 窗口实测](docs/validation/1.0.0-beta.1/focus-windows.json) · [Mac and Windows type checks / 两端类型检查](docs/validation/1.0.0-beta.1/focus-cross-checks.json)

The final focus revision passed 99 default and 99 optimized tests. A headless run passed 68 tests. The two optional HEIC integration suites passed 18 tests and Python passed 32. The Rust configurations overlap. The separate X11 native session passed, including mixed detail and verification of all 18 original hashes.

焦点修复的默认和优化构建各通过 99 项测试。无桌面配置通过 68 项，可选 HEIC 两组集成测试通过 18 项，Python 通过 32 项。各 Rust 配置有重叠。独立的 X11 原生流程通过，覆盖混合分辨率细节及 18 份输入散列。

In 5dd0700 an idle viewer still displayed the previous list after a second process cleared it, turned recording off, or turned it off and back on. The file stayed empty in all three cases. After the fix, the returning viewer displayed the empty-list notice and left the settings file untouched. We first verified that the shortcut drew the list in the same screen region. The three independent delayed-save tests also passed.

The first focus fix mistook an immediate keyboard selection for Back during a pending read. A 20-cycle control passed on 5dd0700. The intermediate executable failed on cycle 3 of the instrumented rerun. With the corrected menu, 90 open, select and close cycles passed. All checkpoints had 29 descriptors and 38 threads. RSS went from 149.03 MiB to 218.37 MiB and stayed at 218.37 MiB for the final 30 cycles. Close latency was 5.02 ms at the median and 11.29 ms at P95. A separate 96-step run observed 96 XDamage events in the active window and none in its idle neighbor. The neighbor produced a positive control on demand. The local release executable was checked by digest before and after each run. The diagnostic rerun logged the cycle number and used a shorter four-second wait for the selected file. The workflow now also runs 12 cycles with the standard driver.

在 5dd0700 中，第二个进程清空、关闭或关闭后再开启记录，原先空闲的窗口仍显示旧列表。三次磁盘记录均为空。修复后先确认快捷键能在对应屏幕位置显示菜单，再验证窗口切回时出现空列表提示，配置文件未改动。三项独立的延迟保存测试也均通过。

初版焦点修复在读取期间会把快速键盘选择误当作“返回”。5dd0700 对照通过 20 轮，增加轮次记录的复测在中间版本第 3 轮复现失败。修正后连续开窗、选图和关闭 90 轮均通过。各采样点均为 29 个文件描述符和 38 个线程。RSS 从 149.03 MiB 升至 218.37 MiB，最后 30 轮保持在 218.37 MiB。关闭窗口的中位数为 5.02 毫秒，P95 为 11.29 毫秒。另测双窗口连续切换 96 次，活动窗口收到 96 个 XDamage 事件，静置窗口为零。静置窗口能在主动操作时产生事件。每轮测试前后均核对本地发行程序摘要。诊断复测额外记录轮次，选图等待缩短为四秒。工作流另用常规脚本复测 12 轮。

### Desktop dependencies · 桌面依赖

[Linux zbus 6 measurements and limits / Linux 更新依赖后实测与限制](docs/validation/1.0.0-beta.1/linux-x86_64/23e9077/README.md)

**Linux dependency update.** The older Linux test packages below are retained for historical comparisons. Do not run them. See the [security review](docs/SECURITY-REVIEW.md), [desktop adapter sources and test commands](platform/linux/README.md) and [updated graph and target checks](docs/validation/1.0.0-beta.1/desktop-dependencies.json).

**Linux 依赖更新。** 下方旧 Linux 测试包仅保留为历史对照，请勿运行。参见[安全审查](docs/SECURITY-REVIEW.md)、[适配层来源及复测命令](platform/linux/README.md)和[更新后的依赖与目标核验](docs/validation/1.0.0-beta.1/desktop-dependencies.json)。

The updated graph passed 91 ordinary tests, 91 optimized tests, 63 headless tests and the 18 tests selected by the headless HEIC command. These suites overlap. The two additional workspace members passed 8 accessibility and 2 portal tests, including property reads on a private D-Bus daemon. The Python suite passed 26 tests. No distribution build enables HEIC or native-session.

依赖更新后，默认、优化、无桌面配置分别通过 91、91、63 项测试，可选 HEIC 命令选中的 18 项也已通过，各组存在重叠。两个 Linux 工作区成员另通过 8 项无障碍与 2 项门户测试，其中包含从独立 D-Bus 服务读取属性。Python 检查通过 26 项。分发配置关闭 HEIC 与原生测试入口。

One complete X11 debug session hit the outer 180-second timeout. The runner buffered its output, so the exact step was unavailable. A short rerun and a complete rerun on fresh desktops passed, including mixed-resolution fits, the GPUI scale override and all 18 original file hashes. During the first run a concurrent Cargo test replaced the default debug path. The reruns used a separate link to the test-enabled executable and checked its SHA-256 first. A link replacement does not establish why an already running process stalled.

一次 X11 调试完整回归触发 180 秒外层超时，脚本当时缓存输出，无法确定停在哪一步。另开独立桌面，短流程与完整流程各复测通过，覆盖混合尺寸恢复、GPUI 比例覆盖及 18 份输入文件散列。首轮期间并行的 Cargo 测试替换了默认调试路径。复测对开启测试功能的程序单独保留链接，并先核对 SHA-256。路径替换无法解释已运行进程停滞的具体原因。

The revised driver checks the test feature and executable SHA-256 before and after a session. Frame waits report the affected action after 30 seconds. The outer timeout reports the last completed check when available. One full and eight short isolated X11 runs passed. All 18 original hashes in the full run matched. A distribution executable was rejected before any test input. The Python suite passed 28 tests.

新版驱动在运行前验证原生测试功能，在执行前后核对程序 SHA-256。等待平台帧超过 30 秒时指出对应操作，外层超时则尽可能保留最后通过的检查。隔离 X11 桌面的一次完整和八次短流程均通过，完整流程的 18 份源文件散列全部匹配。分发版在输入操作前被拒绝。Python 检查通过 28 项。

[Windows and macOS cross-checks / Windows 与 macOS 交叉检查](docs/validation/1.0.0-beta.1/CROSS-CHECKS.md)

[Small JPEG preloading and long sessions / 小图预载及万图长测](docs/validation/1.0.0-beta.1/PREFETCH.md)

[Extracted Linux test build, cold starts and 8K trials / Linux 测试包、冷启动和 8K 复测](docs/validation/1.0.0-beta.1/linux-x86_64/local-preload/README.md)

The prefetch revision passed 91 default tests, 63 headless tests, 91 Release tests and 22 Python tests. In the extracted Linux package, the [30,000-step trial](docs/validation/1.0.0-beta.1/linux-x86_64/local-preload/README.md#three-laps-in-one-process--同一进程连续三圈) kept the first lap's 289.45 MiB high-water mark across the next two laps.

预载修正后的默认与 Release 测试各 91 项，无桌面 63 项，Python 22 项。Linux 解压包在同一进程中连续浏览三圈万图，后两圈峰值没有超过首圈的 289.45 MiB。

When comparing local copies of the same Cargo package, give each checkout its own target directory. After switching builds, inspect the generated `.d` files for both the application and the fixture generator. In one local build a shared directory retained a library from a decoder experiment. We discarded that result, cleaned the project's release outputs and checked the source paths again before measuring the new build. The downloaded CI packages were separate.

对照同名 Cargo 包的不同源码副本时，应分开构建目录。切换版本后核对应用和图库生成器的 `.d` 文件。一次本地构建因共享缓存引用了解码实验的库。该轮结果已作废，清理本项目的 Release 生成物后重新构建、核对来源并复测。CI 下载包保存在独立目录。

Run the Rust checks below from the project root. Use `cargo test --locked --no-default-features` for the headless suite and `python3 -m unittest discover -s scripts` for packaging and audit regressions. The [native workflow](.github/workflows/native.yml) builds release binaries and fixtures, verifies the packaged feature set and tests the extracted programs. The [repository workflow](.github/workflows/audit.yml) checks all fetched Git history, credentials, licenses, sources and RustSec advisories.

Use a disposable desktop, a clean data directory, original fixtures and the exact archive being measured. Do not run clipboard, input or installer automation on a personal machine. The Mac and Windows hosted probes use a normal packaged binary first. Texture readback and input injection use a separate build with `native-session`. The latter never enters the distribution binary.

### AT-SPI integration · 无障碍集成

Run `/usr/bin/python3 scripts/verify_accessibility.py --binary "$BIN"` on a Linux test host with the workflow dependencies. Each backend gets a private Xvfb display, home directory and D-Bus daemon with in-memory settings. Identify the process through the registry. Verify the three welcome buttons, extents and available actions. Deactivate and reactivate accessibility, open Settings by AT-SPI action, change tabs, switch to Chinese and return to the translated viewer.

The debug run passed on X11 and on Weston. A negative control caught two flattened cache notifications. The repaired service sends a single structure for each add or removal, and separate fields for object events. Weston's kiosk shell can defer updates in the covered viewer until Settings closes. We checked the foreground viewer after closing Settings and also observed both windows translating in a separate Weston desktop-shell session. These tests cover the protocol. Physical screen reader workflows still require acceptance.

脚本为每种后端创建独立 Xvfb、主目录和 D-Bus 会话，设置仅保存在临时环境。按进程号核对注册项，检查欢迎页三个按钮、位置与动作，停用并重新开启无障碍，再通过接口打开设置、切换标签页、切换中文并返回已更新的看图窗口。

调试构建已通过 X11 和 Weston 测试。负向验证捕获了两种展开为多个参数的缓存通知。修复后，增加和移除控件各发送一个结构体参数，对象事件仍发送多个字段。Weston 全屏模式下被遮挡的窗口可推迟刷新，关闭设置后核对前台主窗口。另用普通桌面模式确认两个可见窗口同时更新。屏幕阅读器的实际操作仍需设备验收。

### XDG file and folder selection · 文件与目录选择

Run `python3 scripts/verify_portal.py --binary "$BIN" --thunar` with the path to the extracted viewer in BIN. The script starts its own disposable X11 and Wayland sessions. It needs the desktop tools listed at the top of the script and Thunar for the optional reveal check. The Linux test build passed three real portal requests per backend. It opened a file, cancelled the directory picker without losing the selection and then opened another folder with a Unicode path. Copying the full path after each step verified the natural order of files numbered 3 and 12. The five original file hashes were unchanged on both backends.

将 BIN 指向解压出的程序，按上述命令运行。脚本会创建独立的 X11 和 Wayland 临时会话，依赖列在脚本开头。附加的文件管理器定位需要 Thunar。两种后端分别验证三次实际请求，先选择文件，然后取消目录对话框并确认原选择保留，最后打开另一个中文目录。复制当前路径核对第 3 号先于第 12 号。两轮各五份原图的散列均保持一致。

### Linux X11 measurements

On an isolated X11 display with a window manager, Python Xlib and vmtouch, use the following commands. Build the optimized examples first. The paths below assume a fresh working directory for generated material. Replace BIN with the extracted executable. The first generator prints eleven timed directory scans and creates the 1080p set, the 8K image and a 10,000-file directory.

```sh
cargo build --release --locked --bins --examples
target/release/examples/measure target/bench-1080
target/release/examples/measure target/bench-8k --large 32
python3 scripts/bench_cold_x11.py --binary "$BIN" --fixtures target/bench-1080 --runs 5
python3 scripts/bench_x11.py --binary "$BIN" --fixtures target/bench-1080 --runs 5 --idle 15 --dwell 0.2
python3 scripts/bench_large_x11.py --binary "$BIN" --fixtures target/bench-8k --steps 96 --dwell 0.1 --rest 5 --cache-mib 64 --damage
```

Repeat the idle command three times. The cold script checks residency of file copies, leaving global caches untouched. The regular startup timer includes process creation and detects the first client pixel marker. The idle result measures RSS at both edges and CPU relative to one processor. The large test checks a visible marker and the displayed filename, with independent measurements for detail after stopping. Preserve raw samples and note OS, display server, driver and physical scale.

### Paired Linux builds · Linux 同机交替对照

Use two trusted builds in separate Cargo target directories. Check each package against its own provenance first, then supply the executable digests as `BASE_SHA` and `NEXT_SHA`. The two paths point to the extracted programs. Use only generated galleries, an isolated X11 display of at least 2100×1500 at scale 2, Openbox and the tools listed above. Avoid concurrent builds or other heavy work. The [5dd0700 comparison](docs/validation/1.0.0-beta.1/linux-x86_64/5dd0700/README.md) changed only the Cargo release LTO setting.

分别在独立 Cargo 目标目录构建两个可信程序，先核验各自包的来源。两个路径指向解压的程序，`BASE_SHA` 和 `NEXT_SHA` 分别为其可执行文件摘要。仅使用生成的图库、独立 Openbox 桌面及上文列出的工具。双倍缩放时 X11 桌面至少为 2100×1500。测试期间避免并发编译和其他重负载。[5dd0700 同机对照](docs/validation/1.0.0-beta.1/linux-x86_64/5dd0700/README.md)仅切换 Cargo 的发行配置 LTO 选项。

```bash
pair=(python3 scripts/bench_pair_x11.py --blocks 2
      --baseline "$BASE" --baseline-sha256 "$BASE_SHA"
      --candidate "$NEXT" --candidate-sha256 "$NEXT_SHA")
"${pair[@]}" --mode cold --fixtures target/bench-1080 >target/pair-cold-1080.json
"${pair[@]}" --mode cold --fixtures target/bench-8k >target/pair-cold-8k.json
"${pair[@]}" --mode browse --fixtures target/bench-8k --scale 1 >target/pair-browse-1.json
"${pair[@]}" --mode browse --fixtures target/bench-8k --scale 2 >target/pair-browse-2.json
```

Each command alternates A and B in ABBA then BAAB order. Cold trials make five launches per condition. Browsing trials check 96 advances with 100 ms after each confirmation, a five-second rest, a resume and a reverse burst. P95 uses the nearest rank over the pooled observations. A failed input hash, unexpected window size, missing damage event or incorrect final selection invalidates the browsing comparison.

每条命令依次使用 ABBA 和 BAAB 顺序。每轮冷启动的每种条件各测五次。每轮浏览验证 96 次前进，每次确认后停留 100 毫秒，另测五秒暂停、恢复与反向连按。P95 使用全部样本按最近秩计算。输入摘要不符、窗口尺寸不符、缺少画面变化事件或最后选图错误时，浏览对照失效。

### macOS and Windows measurements

On a disposable native desktop use `scripts/bench_native.py` and `scripts/bench_gallery_native.py` with `--binary` and `--output`. The latter accepts `--library` to check a 10,000-entry scan and 1,000 separate image inputs. Timing ends at a native frame callback. It does not measure physical display scanout or a whole-machine cold boot. The sample counts, program hashes and raw JSON appear in the beta report above.

### Rapid 4K navigation

Use an isolated 24-bit X11 desktop with XTEST, XDamage and a window manager. The following commands create 32 different 4K JPEGs in a new directory. They test the distributed binary at 2×. Repeat the first measurement at 1×, then with a 100 ms dwell. Use a fresh viewer process for each trial and avoid concurrent compilation. The timing boundary is the first matching window title and visible color marker. In the burst test each group must settle to the same 192×96 patch as a separate direct open of its last image.

```sh
target/release/examples/measure target/rapid-4k --large-4k 32
(cd target/rapid-4k/browse && sha256sum photo*.jpg) > target/rapid-4k.sha256
GPUI_X11_SCALE_FACTOR=2 python3 scripts/bench_large_x11.py --binary "$BIN" \
  --fixtures target/rapid-4k --steps 96 --dwell .025 --cache-mib 64 --damage
GPUI_X11_SCALE_FACTOR=2 python3 scripts/bench_bursts_x11.py --binary "$BIN" \
  --fixtures target/rapid-4k --groups 5 --keys 6 --dwell .025 --gap .65 --reverse
(cd target/rapid-4k/browse && sha256sum -c --quiet ../../rapid-4k.sha256)
```

The native test with `--large-detail` also disables prefetch for one test group, overrides the view scale to 2×, inspects the transient texture and waits for full fit. After invalidating the cache it independently opens the same file. Every byte of the settled texture must match the new decode. The scale override tests application behavior. Actual native display scaling still requires separate device coverage.

在专用的 24 位 X11 桌面生成 32 张不同的 4K 图片。上面的命令使用两倍显示比例。另以一倍比例、100 毫秒停留时间复测。每轮启动独立进程，计时到标题和颜色标记正确。反向连按时，每组末张的 192×96 像素区必须与直接打开的画面一致。独立原生回归另在临时禁用预载、覆盖视图比例的条件下验证预览，再清除该项缓存重新打开同一文件，对比完整像素缓冲。仍需在实体显示器检查真实缩放。

### Mixed-resolution navigation · 混合分辨率切换

[6,656 timed steps and recovery after a burst / 6,656 次切换及暂停后细节恢复](docs/validation/1.0.0-beta.1/MIXED.md)

[60,000 numbered transitions and Linux process memory / 60,000 次编号切换和 Linux 进程内存](docs/validation/1.0.0-beta.1/MEMORY-RECHECK.md)

Generate 32 distinct JPEGs in repeated groups of four. Each group contains 1080p, 4K, 1080p and 8K in that order. The generator uses the same pixel pattern and seed as the corresponding index in `measure --galleries`. Use an empty, isolated X11 display with a window manager and Python Xlib. Set BIN to an absolute path. For a comparison use the same files and run the original, changed, changed and original executable in that order. Run one process at a time. Repeat with scale 1 and retain individual samples, including outliers.

用新的空目录生成 32 张独立 JPEG，每组依次为 1080p、4K、1080p、8K，图案及种子与原有分辨率图库中同编号的文件一致。在独立 X11 桌面使用窗口管理器和 Python Xlib，BIN 指向被测程序绝对路径。比较两版时按旧、新、新、旧的顺序逐个运行，再以一倍缩放重复，保留全部慢样本。

```sh
target/release/examples/measure target/bench-mixed --mixed 32
(cd target/bench-mixed/browse && sha256sum photo*.jpg) > target/bench-mixed.sha256
GPUI_X11_SCALE_FACTOR=2 python3 scripts/bench_large_x11.py --binary "$BIN" \
  --fixtures target/bench-mixed --steps 96 --dwell .025 --cache-mib 64 --damage
GPUI_X11_SCALE_FACTOR=2 python3 scripts/bench_bursts_x11.py --binary "$BIN" \
  --fixtures target/bench-mixed --groups 5 --keys 3 --dwell .025 --gap 3
(cd target/bench-mixed/browse && sha256sum --quiet -c ../../bench-mixed.sha256)
```

The first test times the display of a matching title and center marker. Report the incoming size for step `i` using `i % 4`, starting at step 1. The second compares each final 192×96 patch against a direct open. The native test starts with prefetch disabled, verifies that an intervening 1080p image fits in one decode, then enables prefetch for the next 4K images with wrapping off. On X11 the separate strace check disables prefetch throughout and measures bytes returned by read calls for just the 1080p input.

第一组按标题和中央像素标记计时。从第 1 步开始，步号除以 4 的余数为 1 时是 4K、3 时是 8K，其余是 1080p。第二组将每组末张的 192×96 像素与直接打开的结果比较。原生回归先关闭预载，验证两张 4K 之间的 1080p 以完整尺寸显示，再打开预载，在关闭循环的情况下检查末尾两张 4K 的预览和恢复。X11 另在全程关闭预载时用 strace 只统计目标 1080p 图片的读取字节数。

In two local X11 comparisons in original–changed–changed–original order, the same 753,300-byte JPEG returned 1,637,690 bytes per original run and 753,309 per changed run. An earlier control also returned 818,845 bytes once. The extra decode was timing dependent. The native test independently observed a 1,200-pixel transient texture and a pending refinement before the fix, then a 1,920-pixel texture with no pending work afterwards. In the Linux read trace, allow up to 4 KiB of decoder lookbacks. This catches a second format probe that would otherwise reread the 64 KiB input buffer. Read calls do not measure physical disk traffic.

本地 X11 两次按旧、新、新、旧交叉复测。同一张 753,300 字节的 JPEG，旧程序四轮各返回 1,637,690 字节，新程序四轮各返回 753,309 字节。早期另一次对照读到 818,845 字节，说明重复解码与时机有关。独立原生回归在修改前观察到宽 1200 的临时纹理且已排队补细节，修改后直接为 1920 且无待执行的补读。JPEG 读取检查允许解码器回看最多 4 KiB，足以识别重复读取 64 KiB 文件头缓冲的情况。统计的是读取调用返回值，实际磁盘流量还取决于文件页缓存。

### Exact PNG fit · PNG 适应窗口

To check the 4K PNG rounding case, use `scripts/verify_x11.py --check-dpi` with strace on a disposable X11 display. It generates a local 3840×2160 PNG with `measure --png-4k`. At each of five scales the trace covers only the generated file and counts bytes after allowing time for an unwanted second pass. The native test separately checks that the texture remains identical by reference after the resize delay. See [the two measurements](docs/validation/1.0.0-beta.1/NAVIGATION.md#a-second-read-of-the-same-png--适应窗口时的重复读取).

使用装有 strace 的独立 X11 桌面复查 4K PNG。开启 `--check-dpi` 后，脚本在五档缩放下只跟踪生成的测试文件，覆盖可能触发二次读取的延迟区间，检查字节数与文件散列。独立原生回归用两倍视图比例检查纹理引用在等待后是否仍相同。

### GitHub credentials and tests

Separate authenticated metadata or download commands from test commands. The Python testing CLI entry points and shell package scripts remove GitHub access, Actions runtime, OIDC, Git password helper and Cargo registry credential variables before launching a viewer. A test uses inert sentinel values to verify that a subprocess receives none of the eight listed variables while retaining ordinary configuration. This is defense in depth. Use a fresh, credential-free session for custom scripts and native tests.

下载、仓库查询与运行程序分步进行。Python 测试脚本、命令行测试和打包程序在运行查看器前排除八项构建与 GitHub 认证变量。回归测试只传无敏感内容的占位值，验证实际子进程无法读到这些变量且普通配置保留。自定义脚本和原生测试仍应使用无凭据的新会话。

### GPU readback control

The separate endurance executable tracks stable decodes with weak references. It records the decoded LRU cost and estimated bytes of all still-live base images after every 100 steps and again after the idle interval. The estimates include the frame capacity and the metadata vector charged to each image. Cached images also appear in the live set. Do not add these two values or use them as a measure of GPU allocation. The production executable contains no lifetime probe.

To investigate process memory, use the `mac_vmmap` workflow input on a disposable hosted Mac. It runs `vmmap -summary` on the test child near steps 500, 5,000 and 9,500. Only numeric aggregates for recognized categories enter the report. Missing or denied access is recorded as unavailable. The profiling trial showed three long stalls near the sampling points. Preserve those samples and compare latency using separate runs. Both the normal endurance job and the four-run comparison below omit this inspection.

独立耐久测试程序用弱引用跟踪已确认文件版本的解码结果。每 100 步及空闲期结束后记录一次解码缓存开销和仍存活的原始缓冲估算值，包括帧容量及元数据。两组数据重叠，不能相加，也不代表显存。分发程序不包含此探针。选择 `mac_vmmap` 时，macOS 单轮耐久任务在约 500、5,000、9,500 步尝试用系统工具对被测子进程分类采样。仅保留识别出的数值汇总，权限不足时报告不可用。分析轮在采样附近出现过三次长延迟，原始样本全部保留。常规测试与四轮对照均不启用这项额外采样。

Use only a disposable native desktop. The normal endurance test samples a GPU readback for large images and the following small image. To inspect whether that readback affects memory, run the same optimized test binary four times on one album. The order is on, off, off, on. Each process must still verify every texture and the wraparound frame. The gallery is hashed again after every trial. Review each viewport and DPI before comparing samples.

```sh
cargo build --release --locked --bins --examples
cargo build --release --locked --features native-session --bin lumaview
python3 scripts/bench_gallery_native.py --endurance 10000 --compare-readback \
  --binary target/release/lumaview --output target/validation/readback.json
# Restore the distribution configuration before any subsequent packaging.
cargo build --release --locked --bins --examples
```

On a hosted Apple Silicon runner the `mac_readback` workflow input or `[mac-readback]` in a main push requests the comparison. The control affects only `native-session`. An ordinary distribution binary cannot enter it. The first trial remains under `navigation` in the JSON. The remaining three appear in `additional_trials`. If the viewport, GPU or scale differ, `same_display_conditions` is false. Treat those measurements as separate observations.

仅在可丢弃的原生桌面使用。macOS 可选择工作流参数 `mac_readback` 或在 main 推送中标记 `[mac-readback]`。同一个优化测试程序对相同的一万张图片分别开启、关闭、关闭、开启 GPU 回读，每轮仍逐一核对纹理编号和循环末帧，轮后复查输入散列。默认分发程序不含这项测试。若窗口尺寸、设备或缩放不一致，报告会明确标记，不能直接归因。测试后须恢复常规发布配置，再打包。

## 常规检查

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

[v1.0.0](#v100) · [基线成品](#下载包实测) · [v0.5.7 本地记录](#v057) · [设备验收清单](docs/ACCEPTANCE.md) · [大 PNG 对照](#大-png-对照) · [v0.5.4 三轮测量](#三轮窗口测量) · [界面截图](docs/screenshots/README.md)

## 1.0.0-beta.1 本地预检

[三端 CI 成品与散列](docs/validation/1.0.0-beta.1/a929dcc/README.md) · [仓库审查](docs/SECURITY-REVIEW.md) · [实体设备要求](docs/ACCEPTANCE.md)

混合分辨率与文件头缓冲修正后，默认和 Release 各 88 项测试，无桌面 63 项，可选 HEIC 另测 18 项，Python 20 项。使用新的 `--mixed 32` 生成图库，与 `--galleries` 对应尺寸和编号的 32 张 JPEG 逐字节一致。混排要求四张一组，数量不完整时拒绝生成。独立原生优化构建验证了 18 张原图与暂停后的像素。

Debian 13 云端 x86_64，Rust 1.101.0。首个私有候选包默认与 Release 各 78 项测试，无桌面 59 项。增加快速切换、预取恢复与整数像素边界测试后，默认与 Release 各 83 项，无桌面 61 项，Python 检查 20 项。可选 HEIC 的 files 与 modern 两套测试另跑 18 项。格式、三个功能组合的严格 Clippy、release 程序与示例构建、许可和来源检查通过。版本及功能由二进制的 `--build-info` 确认。默认依赖图不含 HEVC 解码器。

从本地归档解压后，在独立的 Xvfb、Openbox、Weston 和软件渲染会话验证 JPEG 与 PNG 在 1、1.25、1.5、1.75 和 2 倍缩放下的适应与原始像素细节。切换、动画、万图目录、损坏恢复、工具栏、文件选择和取消、Thunar 定位、Wayland 剪贴板回读通过。独立 AVIF 窗口的 strace 未观察到 IPv4 或 IPv6 套接字与连接。上述结果未覆盖实体屏幕、无线网络中的其他服务或所有文件类型的系统调用。

## 已验证的 v1.0.0 私有包

以下是历史验收资料。当前版本和使用说明见项目首页。归档名、测量记录和当时的短 ID 保持原样，历史链接指向文件树完全一致的当前源码。历史工作流链接已经移除。旧版 bench_x11.py 的 idle_mib 在空闲计时开始前读取，后续测量将起止样本分列。

[成品报告与实测数据](docs/validation/1.0.0/f0e4943.md) · [最新归档校验值](docs/builds/v1.0.0-f0e4943-SHA256SUMS.txt) · [当前快速指南](QUICKSTART.md)

[历史构建 f0e4943 对应源码](https://github.com/wudi341/LumaView/commit/f1db510d30547b6691c648eb274c13ae51762710) 修复了暂停后继续翻看大 JPEG 的延迟。三端通过 76 项默认测试、58 项无桌面测试、Release 构建与分发包验证。macOS 与 Windows 托管运行器分别核对 10000 张图片的纹理序号和抽样画面。Linux 下载包在一个窗口连续显示 10000 张，外部客户端逐一检查实际像素。详细时序和限制见[最新报告](docs/validation/1.0.0/f0e4943.md)。

此前[成品记录](docs/validation/1.0.0/README.md)对应[构建 5d8bbb8 对应源码](https://github.com/wudi341/LumaView/commit/e233790425ad6c21e06a60e5e90c895898323ebc) 的 macOS、Windows、Linux 作业全部通过。三份下载包都已经解压核对。初版在 macOS 暴露的[失败退出状态](#诊断退出状态回归)已修复。下面按开发顺序保留历史记录，最新版本的验证与限制以成品报告为准。

Linux 下载包使用独立的 X11 桌面，以 `strace -f -qq -e trace=socket,connect` 跟踪普通进程。通过真实键盘事件切换四个扩展名不同的 JPEG 共八次，并检查缩放、缩略图、信息和对比。只观察到本地 AF_UNIX，运行前后四份输入散列相同。见[本次记录](docs/benchmarks/v1.0.0-offline.json)。

## 历史基线

[v0.5.7 构建 fc56557 对应源码](https://github.com/wudi341/LumaView/commit/f3e16647a5ac765ec1a6a9025f657f9556b61e79) 的三台 GitHub 托管运行器均通过格式、严格 Clippy、47 个默认测试和 Release 打包。三份归档下载后对照 [GitHub SHA-256](docs/builds/v0.5.7-SHA256SUMS.txt)，检查外层 ZIP 与各包内校验文件。没有公开发布。

| 运行器 | 自动检查通过的范围 |
| --- | --- |
| macOS 15 · arm64 | 解压应用后验证 ad hoc 签名，命令行和 Launch Services 两次绘制 HEIC。第二次通过系统文件事件打开带中文、空格、井号的文件。只读挂载 DMG，对比应用程序、Info.plist、图标和声明并验证 Applications 链接 |
| Windows Server 2025 · x86_64 | 核对版本、8 档图标、PerMonitorV2 和外部 VC 运行库依赖。便携及安装后的 EXE 均用 Microsoft Basic Render Driver 绘制 HEIC。临时账户环境完成安装、文件内容与开始菜单核对、14 种扩展名注册，Windows Shell 显式用 LumaView 打开中文路径并核对进程和窗口标题，卸载后专属关联移除且原默认应用不变 |
| Ubuntu 24.04 · x86_64 | 解压后在 X11 检查实际像素、五档 DPI、动画、色彩、透明细节、快速浏览、损坏恢复、文件事件、对比、键盘与多窗口。AVIF 首帧未观察到 IP 套接字。Weston 原生 Wayland 下外部读取中文路径及整张 192×192 RGBA 图片 |

macOS 与 Windows 的绘制检查确认 GPUI 提交了图像并收到下一帧回调。系统文件派发和人工双击分开验收。没有操作个人电脑，尚未测量实体 GPU 与屏幕的帧时间、触控板、跨屏 DPI、下载安全提示、实际相机图库长期使用，以及两端所有原生对话框与剪贴板组合。Linux 实测过 GTK 后备选择器，真实 XDG Portal 成功路径仍未覆盖。

下文按时间保留各阶段快照。当时的限制可能已在后续版本解决。

## v0.1.0

云端 Debian 13 x86_64、Rust 1.101.0，开发构建、格式、Clippy 和 2 个单元测试通过。测试覆盖 BGRA 通道顺序与透明度、损坏和未知格式。Xvfb 1440×960、Xfwm4、Mesa llvmpipe 25.0.7 上实际运行了 GPUI 窗口，检查了欢迎页、JPEG 命令行打开、F11/Esc、Ctrl+W、损坏文件错误提示。隔离环境的 XDG Portal 无法读取调用进程信息，已通过 Ctrl+O 和 GTK 后备对话框 yad 实际选择并显示 JPEG。

尚未验证原生门户成功路径、外部拖放、Wayland、硬件 GPU、macOS 和 Windows。未录入性能数字。虚拟显示测试不代表硬件加速性能。

## v0.2.0

- 同一 Linux 云端环境，fmt、Clippy（所有目标，警告视为错误）、13 个默认测试、12 个无桌面测试、release 构建通过。v0.1.0 的 release 构建也已完成。
- 七种格式分别编码后通过实际文件系统读取，比较解码前后原文件字节。验证超限输入、GIF 延时、非 ASCII 名称、自然排序、首尾边界、视口锚点、变换组合和文件 URL。
- 用三张可区分的 PNG/GIF 测试图验证 1、2、10 自然顺序、循环、快速连续 22 次切图后的标题和可见画面。X11 实测顺时针与垂直翻转、滚轮、拖动、双击、信息显示，采样三帧 GIF 的屏幕像素验证播放、暂停、逐帧。键盘操作后从 Thunar 拖入带空格的中文文件名也已成功显示。
- 尚未验证触摸屏、触控板、Finder 关联、Windows 关联、Wayland 和高 DPI 真机。当前静态输出最长边 4096，GIF 限 128 MiB 帧缓冲与 2000 帧。超限会提示失败。

## v0.3.0

22 个默认测试与 20 个无桌面测试通过，fmt、Clippy 和 release 均通过。大图细节测试比较完整解码与局部像素，覆盖旋转和反射。缓存测试验证同一缓冲复用、清晰度提升、文件替换、淘汰和计数溢出。实测在运行中向目录插入、改名和替换图片，序号与像素同步更新。

### 复现

使用独立 X11 虚拟显示器与 EWMH 窗口管理器，24 位色、XTEST、可用 Vulkan 驱动、Python 3 与 python-xlib 0.33。仅在专用测试会话中运行，脚本会发送键盘事件。临时 fixture 使用 Rust 生成的可辨别图案与实际 JPEG 编解码，结果从原生窗口与 Linux 进程读取。

```sh
cargo build --release --locked --bins --examples
python3 scripts/bench_x11.py
```

[原始测量](docs/benchmarks/v0.3.0-linux-x11.json) 来自 Debian 13 x86_64、Rust 1.101、4 核 CPU 配额、16 GiB 容器、Xvfb 1440×960、Xfwm4、Mesa llvmpipe 25.0.7。980×680 窗口。约 1 ms 一次检查像素，包含 X11 读取和调度开销。

| 项目 | 实测 |
| --- | --- |
| 新进程启动到窗口可见，7 次 | 中位 112.3 ms，首次 152.4 ms |
| 新进程到首张 1920×1080 JPEG 中央标记可见，7 次 | 中位 182.7 ms，首次 1092.0 ms |
| 连续切图，24 张 1080p JPEG，每次可见后停留 200 ms | 中位 13.0 ms，P95 31.0 ms |
| 浏览完 24 张后静置 5 秒 | RSS 211.46 MiB，CPU 占用 0.6% 单核 |
| 8192×5462 JPEG，单次独立进程 | 首个可见标记 467.2 ms，适应窗口时 VmHWM 159.21 MiB |
| 同一进程切换 1:1，检测到交替像素细线 | 261.6 ms，VmHWM 160.53 MiB |
| 10,000 张有效 JPEG，同级过滤与自然排序，11 次 | 中位 10.12 ms |

每次测试套件使用独立 Mesa 着色器目录，首次为空。未清空主机文件系统页缓存，未量测重启系统后的冷盘启动。窗口可见按 X11 映射状态计算，首图按目标像素计算。VmHWM 指进程生命周期峰值常驻集，软件光栅化占用主存。数据不代表独显、macOS、Windows 或真实摄影图库表现。

## v0.4.0

同一 X11 虚拟环境，25 个默认测试，23 个无桌面测试，fmt、严格 Clippy 和 release 构建通过。测试涵盖设置缺省和范围、损坏配置保护、最近记录、快捷键重复和冲突。

- 实际切换中英、深浅、停用最近记录，检查两窗口即时同步与本地 TOML。把打开改为 Ctrl+K 后成功打开 GTK 后备选择器，重置快捷键可用。
- 文件夹选择器选中万图目录，验证 1/10000、10000/10000、循环返回。检查 380×320 小窗口、悬浮工具栏、右键菜单、最近记录重开、GIF、幻灯片与信息面板。
- X11 外部程序 xclip 回读中文路径和旋转后的 PNG，核对尺寸 360×640 与两个角的颜色。Ctrl+E 打开 Thunar 所在目录。窗口重开后 xwininfo 返回与 TOML 相同的客户区坐标和尺寸。
- XDG Portal 成功路径、Wayland 剪贴板与定位、其他平台的剪贴板和窗口管理仍需单独验证。

## v0.4.1

Linux 28 个默认、26 个无桌面测试，fmt、严格 Clippy 和 release 构建通过。测试读取 [x265 与 AOM 独立编码样本](tests/fixtures/README.md)，核对两个预览尺寸、颜色、格式和原文件内容。X11 窗口中实际切换 HEIC 与 AVIF，另用 release 构建检查项目 SVG 图标的透明度和缩放。自动测试验证 EXIF 方向、SVG 无外部文件访问、错误 XML 与损坏 HEIF。未覆盖所有相机变体、HDR、HEIF 序列或复杂 SVG 效果。

## v0.4.2

29 个默认测试、27 个无桌面测试、fmt、严格 Clippy、Linux release 构建通过。X11 实测按 C 固定左侧，滚轮放大后两栏独立裁剪。点击缩略图使右图切到 GIF，左图保持，验证暂停与退出。再次以 release 打开 10,000 张小 JPEG 的目录，从 5000 连续发送 100 次右方向键，最终标题与选中项为 5100。该次运行进程 VmHWM 128,784 KiB。跳到末尾并点击首个可见缩略图后选中 9988，符合 13 项上限。此项检查只针对 16×16 目录测试样本。

## v0.5.0

云端 Linux 已通过 cargo fmt、严格 Clippy、29 个默认测试、release 程序和示例构建。已运行 desktop-file-validate，校验生成的 SHA-256，在新目录解压 tar.gz，运行内部二进制检查版本并实际打开 AVIF。检查了 PNG 图标、ICO 的 8 档尺寸和 Info.plist 结构。通过 Apple Silicon 依赖树确认 GPUI macOS 启用了 font-kit。跨平台构建记录与系统图形验收分开更新。

[首次三平台构建 对应源码](https://github.com/wudi341/LumaView/commit/b39084aa24df278186eb536b3c3f22e7c9056f76) 使用提交 f5ccf4e。macOS 15 arm64、Windows Server 2025 x86_64 和 Ubuntu 24.04 x86_64 均通过 fmt、严格 Clippy、29 个默认测试和 Release 构建，已上传私有测试包。macOS 通过架构、plist、ad hoc 签名和磁盘映像验证。Windows 通过 PE 架构检查、版本命令退出码和安装器编译。Linux 通过 Xvfb 窗口像素检查。该轮 macOS 与 Windows 未检查图形窗口。

## v0.5.1

云端 Linux 已通过 fmt、严格 Clippy、31 个默认测试、27 个无桌面测试、Release 构建、actionlint 和隔离 X11 回归。历史条目描述当时的版本，后续实测补充如下。

- 在 Xfwm4 下用鼠标从损坏的首张切到第二张。分别显示 CMYK JPEG、渐进式 JPEG、16 位 PNG 和 TIFF。外部替换左图后仍显示原来的对比帧。两幅 8192×5462 JPEG 原始尺寸对比时，两侧相邻细线的亮度差均约 207。
- 2 倍 X11 缩放下，560×380 逻辑窗口对应 1120×760 物理像素。原始尺寸下 640 像素宽的图像正好覆盖 640 个物理像素。最小化 2.7 秒期间，间隔 2 秒的幻灯片未前进，恢复后继续。手动暂停的 GIF 在恢复后仍暂停。
- 在嵌套 Weston 14 的 Wayland 会话中取消 DISPLAY 后运行，检查换图、缩略图、对比、信息、滚轮和 GIF 暂停逐帧。该环境和 X11 都是虚拟显示器。
- 专用 X11 测试会话中运行下列脚本。检查实际标题与像素、选图稳定性、目录插入删除、连续导航、设置、新建窗口和重启前的记录保存。仅操作临时文件副本。

```sh
cargo build --release --locked --bins --examples
xvfb-run -a -s '-screen 0 1440x960x24 -nolisten tcp' dbus-run-session -- bash scripts/ci-x11.sh
python3 scripts/bench_x11.py --idle 10
```

最后一条需要另一个运行中的专用 X11 桌面，环境与[早期方法](#复现)相同。[本轮原始数据](docs/benchmarks/v0.5.1-linux-x11.json) 来自 Debian 13、Rust 1.101、4 核 CPU 配额、16 GiB、1440×960 Xvfb、Xfwm4、Mesa llvmpipe 25.0.7、980×680 窗口。

| 操作与边界 | 本轮观察 |
| --- | --- |
| 启动新进程至窗口可见，7 次 | 中位 120.5 ms，首次 205.4 ms |
| 至首张 1920×1080 JPEG 目标像素，7 次 | 中位 203.8 ms，首次 1077.3 ms |
| 24 张 1080p JPEG 连续切换，每张可见后停留 200 ms | 中位 20.4 ms，P95 25.1 ms，最大 70.6 ms |
| 浏览后静置 10 秒 | RSS 211.20 MiB，单核 CPU 0.3% |
| 8192×5462 JPEG，独立新进程 | 首个目标像素 427.8 ms，适应窗口 VmHWM 163.85 MiB |
| 同一进程切换到原始尺寸，直到细线可分辨 | 273.8 ms，VmHWM 163.85 MiB |
| 10,000 张 16×16 JPEG 过滤与自然排序，11 次 | 中位 10.82 ms |

首次使用空的 Mesa 着色器缓存，未清空主机页缓存。其余启动保留着色器缓存。未测试重启系统后的冷盘启动和物理显卡性能。数据来自实际生成的编码测试图，文件系统扫描不含解码或创建文件。

`lumaview --check-window IMAGE` 使用临时设置，不写历史记录，成功调用图像绘制并收到下一个系统帧回调后退出。损坏文件已实测非零退出。CI 的 `scripts/probe.py` 要求 HEIC 的实际尺寸和成功标记，macOS 在无 Metal 设备时明确警告并跳过，Windows 运行可捕获输出的调试程序。此检查不证明用户能看到正确颜色。

[三平台回归 对应源码](https://github.com/wudi341/LumaView/commit/df23d11bbb621d246d592e5b60f6b8cae131341a) 使用提交 79bfc2f。三台运行器均通过 31 个默认测试、严格 Clippy、fmt、Release 和打包。均实际绘制了 64×48 HEIC 并收到下一帧回调。macOS 使用 Release，有 Metal 设备，GPUI 未报告具体型号。Windows 用调试版及 Microsoft Basic Render Driver，Linux 用 Release 和 llvmpipe。Linux 还验证了原生窗口的实际像素与切图操作。

### 当时尚待验证的项目

- macOS 的 Finder 双击、应用菜单、Gatekeeper、触控板、Retina 多屏、系统对话框、剪贴板与真实 Metal 设备。
- Windows 的资源管理器双击、安装与卸载、系统对话框、剪贴板、跨显示器缩放与真实显卡。
- Linux 的真实 XDG Portal 选图成功路径、Wayland 剪贴板和文件定位。多厂商 HEIC、HDR、ICC 色彩与长时间实际图库使用也需要更多验证。

## v0.5.2

云端 Linux 通过 33 个默认测试和 28 个无桌面测试、fmt、严格 Clippy、Release 构建和 actionlint。新测试覆盖按当前图像大小限制相邻图数量、GIF 累计帧开销、六种栅格格式和 SVG 的预取分配限制。X11 回归覆盖损坏后切图、文件修复、380×320 窗口中键盘选到末项打开设置，随后 Tab 和 Enter 切换主题并核对设置落盘。

### 缓存选择依据

在 v0.5.1 上只改缓存设置，逐次发出方向键，直到标题与中央的红绿交替标记均符合预期。每 60 次记录一次内存。每个目录是 24 个不同的编码测试图各复制 10 份，共 240 个不同路径。1080p 组每次图像可见后停留 55 ms，4K 组为 250 ms。前者使用上文的 Xfwm4 环境，后者使用 3840×2160 Xvfb、Openbox、2 倍缩放和 1960×1360 物理窗口。两组均使用软件渲染。

| 文件与切换次数 | 缓存和原始数据 | 切换中位 | P95 | 进程峰值 | 结束后静置 2 秒 RSS |
| --- | --- | ---: | ---: | ---: | ---: |
| 1080p，1200 次 | [192 MiB](docs/benchmarks/v0.5.1-192mib-soak.json) | 27.0 ms | 44.4 ms | 409.16 MiB | 381.57 MiB |
| 1080p，1200 次 | [64 MiB](docs/benchmarks/v0.5.1-64mib-soak.json) | 26.1 ms | 45.3 ms | 250.60 MiB | 226.73 MiB |
| 4K，120 次 | [192 MiB](docs/benchmarks/v0.5.1-192mib-4k.json) | 38.4 ms | 85.1 ms | 716.76 MiB | 716.76 MiB |
| 4K，120 次 | [64 MiB](docs/benchmarks/v0.5.1-64mib-4k.json) | 38.0 ms | 64.5 ms | 575.03 MiB | 519.21 MiB |

较小预算在两组都能节省常驻内存，故新设置默认 64 MiB。每种配置只跑过一轮，延迟受调度影响。反复回看多张高分辨率图时更大的缓存仍有价值。这些数字不表示应用总内存会限制在解码缓存大小内。

在专用 X11 桌面上复现，输出目录必须尚不存在。最后两条命令对应 4K 组。

```sh
target/release/examples/measure /tmp/lumaview-photos
python3 scripts/soak_x11.py --fixtures /tmp/lumaview-photos --cache-mib 192
python3 scripts/soak_x11.py --fixtures /tmp/lumaview-photos --cache-mib 64
target/release/examples/measure /tmp/lumaview-photos-4k --4k
GPUI_X11_SCALE_FACTOR=2 python3 scripts/soak_x11.py --fixtures /tmp/lumaview-photos-4k --cache-mib 64 --steps 120 --dwell .25
```

### 新默认设置复测

[原始测量](docs/benchmarks/v0.5.2-linux-x11.json)沿用 v0.5.1 的七次进程启动、24 次换图、10 秒空闲、一次大图与 11 次目录扫描方法。进程首次窗口可见 230.0 ms，首次目标像素 1133.7 ms。七次启动中位分别为 128.4 和 198.0 ms。换图中位 18.9 ms，P95 38.0 ms。空闲 RSS 205.07 MiB，CPU 0.5% 单核。8192×5462 JPEG 首个标记 504.3 ms，原始尺寸细节出现 275.4 ms，进程峰值 165.39 MiB。万图扫描中位 9.976 ms。未清空系统页缓存。

[4K / 120 次复测](docs/benchmarks/v0.5.2-64mib-4k.json)的中位为 37.9 ms，P95 为 87.9 ms，峰值为 562.69 MiB。延迟分布随运行波动。

另以 libheif 的公开 [HEIC](https://github.com/strukturag/libheif/blob/master/examples/example.heic) 和 [AVIF](https://github.com/strukturag/libheif/blob/master/examples/example.avif) 文件核对首帧，分别为 1280×854 和 800×533，与 heif-info 的主图尺寸一致。文件未纳入仓库。Git 对象分别为 829384037820e545467a4af49aa6414c2b0f2885 和 c2decefeedd53b204967ec3496f109f1a2115b2c。另见[实际截图和 CC0 图片来源](docs/screenshots/README.md)。

[三平台打包验收 对应源码](https://github.com/wudi341/LumaView/commit/7c48748e419b33a95cb626ffe2a8e615c0972ca7) 对应 cb0f3e1。三端各 33 个默认测试通过，校验了产物 SHA-256 并实际运行包内 Release 读取 64×48 HEIC。macOS 从 ZIP 解压应用后检查 ad hoc 签名，并分别通过命令行、Launch Services 打开。后者使用带中文、空格和井号的临时文件名，诊断会话没有传入位置参数。Windows 直接运行便携 EXE，设备为 Microsoft Basic Render Driver。Linux 从 tar.gz 解压后运行窗口像素和键盘测试。系统文件事件已测，未由人在 Finder 双击。Windows 安装器尚未实际安装。

## v0.5.3

云端 Linux 格式、严格 Clippy、36 个默认测试、31 个无桌面测试、Release 和完整 X11 回归通过。Windows 资源脚本另用 MinGW windres 编译并反读，检查组图标编号和版本。Windows 宿主程序和真实显示器的检查需分别记录。

色彩测试使用独立的 Little CMS 2.16 计算参考值。在新目录生成嵌入 Display P3 配置的位图及色卡。

```sh
cargo run --locked --no-default-features --example profile_chart -- /tmp/lumaview-p3 > /tmp/lumaview-patches.txt
transicc -i/tmp/lumaview-p3/p3.icc '-o*sRGB' -t1 -s -q < /tmp/lumaview-patches.txt
cargo test --locked --test color
```

| P3 输入 | Little CMS 输出 | PNG 的 X11 窗口像素与 xclip 回读 |
| --- | --- | --- |
| 192, 94, 40 | 206, 87, 13 | 207, 87, 13 |
| 56, 200, 134 | 0, 203, 128 | 0, 203, 128 |
| 57, 73, 200 | 53, 74, 208 | 53, 74, 208 |
| 128, 128, 128 | 128, 128, 128 | 128, 128, 128 |

PNG、TIFF 和 WebP 自动测试的每通道允许差值为 2，同时检查原 alpha、64 KiB 边界和原文件字节。JPEG 对比同一位置的降采样、完整和局部缓冲。损坏和超过 1 MiB 的 ICC 跳过转换。未验证印刷 CMYK 管理、显示器配置、HDR 或所有相机配置。

[三平台验收 9e787bc 对应源码](https://github.com/wudi341/LumaView/commit/807d895758daa14481c83e1ff7f2b47d8e9c3e77) 通过。三端各 36 个默认测试，均已验证打包后的首帧。Windows 从 PE 读取产品版本 0.5.3、组 1 的 8 档图标和 PerMonitorV2 清单。macOS 通过带特殊字符路径的 Launch Services 回归。Linux 从打包窗口读取四个色块并通过对照。Ubuntu 运行器这次诊断首次 HEIC 帧回调用了 5000.8 ms，后续单次进程到 1080p JPEG 首个目标像素为 997.5 ms。两次测量的文件、初始化状态和判定方式不同，不应直接比较。

## v0.5.4

云端 Debian 上的 fmt、严格 Clippy、43 个默认测试、38 个无桌面测试和 Release 构建通过。新增 PNG 覆盖面积与透明度、调色板、16 位舍入、EXIF 与八种显示变换、截断输入、宽幅动画、缺失路径插入顺序等回归。

在隔离的 X11 会话验证每种[动画样本](tests/fixtures/README.md)的红绿蓝实际播放顺序、暂停和双向步进。半透明 PNG 从适应窗口到原始细节可分辨，中心 RGB 维持在 242, 163, 144。清单里已移走的图片没有占用错误的序号，关闭循环浏览仍可到下一张。文件恢复后自动回到正确画面。

### 大 PNG 对照

使用同一测试程序和同一张非隔行 RGB8 PNG。输入 8192×5462，SHA-256 为 `a7b40d72f15b3e581357d70c6302e56e8e5547d49d4062d28fc5b6549d4a30f3`。环境同上一版的 Debian 13、Xfwm4、Xvfb 和 llvmpipe，保留已有着色器与页面缓存。每组各 3 个新进程，以下为中位数。

| 处理方法 | 首次目标像素 | 适应窗口时峰值 | 按 1 到原始细线可辨 | 进程峰值 |
| --- | ---: | ---: | ---: | ---: |
| [改动前的整图解码](docs/benchmarks/v0.5.4-png-before.json) | 678.1 ms | 248.88 MiB | 3 次均超过 5 秒未达到阈值 | 510.85 MiB |
| [逐行缩小与原始区域](docs/benchmarks/v0.5.4-png-rows.json) | 575.3 ms | 128.99 MiB | 303.1 ms | 143.91 MiB |

改动前是同一开发阶段接入逐行读取前的本地 Release，仍受整图输出预算限制。JSON 中的 null 指阈值未达到。改动后数据取自启用新路径后的首次对照。测试依据相邻 64 个像素的绿色通道平均差值大于 130，不用 UI 中显示的缩放百分比推断清晰度。PNG 压缩流仍需从头读取到裁剪区域。对照不代表全部 PNG、硬件 GPU 或并行多窗口。

```sh
cargo build --locked --release --bins --examples
target/release/examples/measure /tmp/lumaview-png --png
python3 scripts/bench_png_x11.py /tmp/lumaview-png
```

### 三轮窗口测量

[第一轮](docs/benchmarks/v0.5.4-linux-x11.json) · [第二轮](docs/benchmarks/v0.5.4-linux-x11-2.json) · [第三轮](docs/benchmarks/v0.5.4-linux-x11-3.json)。在同一台 Debian 13 x86_64 云端计算机中，Rust 1.101.0、4 核 CPU 配额、16 GiB、Xvfb 1440×960、Xfwm4、llvmpipe 25.0.7、客户端 980×680，新配置默认 64 MiB。按[复现方法](#复现)依次执行三次 `python3 scripts/bench_x11.py --idle 15`。每轮单独生成实际编码的文件，使用新的设置目录和空 Mesa 着色器缓存。第一个进程退出后复用着色器缓存，始终新建应用进程。未清空主机页缓存，未测重启系统后的冷盘延时。

以下统计合并原始样本。P95 取升序第 ceil(0.95×样本数) 个值。可见窗口取 X11 映射状态，首图和切图依据窗口目标像素，切图还核对标题。

| 项目 | 样本 | 中位 | 范围或 P95 |
| --- | ---: | ---: | ---: |
| 空着色器缓存，进程启动到窗口映射 | 3 | 241.8 ms | 198.2–246.9 ms |
| 空着色器缓存，到首张 1080p JPEG 可见 | 3 | 1090.8 ms | 1048.2–1331.5 ms |
| 已有着色器缓存，进程启动到窗口映射 | 18 | 123.1 ms | 112.0–378.4 ms |
| 已有着色器缓存，到首张 1080p JPEG 可见 | 18 | 211.8 ms | 184.8–477.6 ms |
| 连续切图，每张可见后停留 200 ms | 72 | 18.0 ms | P95 69.4 ms，最大 142.4 ms |
| 浏览完 24 张后静置 15 秒，RSS | 3 | 204.53 MiB | 203.34–204.79 MiB |
| 同一静置期间，单核 CPU | 3 | 0.466% | 0.333%–0.533% |
| 8192×5462 JPEG，首次目标像素 | 3 | 458.0 ms | 450.5–658.6 ms |
| 同一 JPEG，按 1 到原始细线可辨 | 3 | 285.8 ms | 244.8–352.8 ms |
| 大 JPEG，进程总峰值 | 3 | 164.96 MiB | 164.12–165.55 MiB |
| 10,000 张 JPEG 同层目录过滤与自然排序 | 33 | 10.239 ms | P95 14.649 ms |

软件渲染下的切图尾延迟、首次着色器编译仍是性能改进方向。这些时间不代表 macOS、Windows 或硬件加速的体验。

[三平台验收 69fa343 对应源码](https://github.com/wudi341/LumaView/commit/527b9d733741cc0e80b86162170075e3b3c3b4af) 通过，每端 43 项默认测试。Apple Silicon 再次通过两种启动方式，Windows 完成 PE 版本、图标、DPI 及首帧检查，Linux 包内程序通过大 PNG 透明度、三种动画、色彩、键盘、目录变化和多窗口回归。随后在本地独立 Weston 中发现该版本在没有数据控制协议时只能复制文本路径，下一版已增加后备程序。

## v0.5.5

Linux fmt、严格 Clippy、44 个默认测试、38 个无桌面测试和 Release 构建通过。新增测试在选中预览后替换磁盘上的文件，确认复制仍使用已显示的内容。X11 通过 xclip 回读 192×192 透明 PNG，逐像素比较没有差异。

在单独的 Xvfb 里启动 Weston 14 的 kiosk-shell。仅 Weston 连接 X11，查看器和 wl-paste 均取消 DISPLAY，只连接新建的 Wayland 套接字。Weston 提供 wl_data_device_manager，无数据控制协议。用 wl-clipboard 2.2.1 验证原生图片写入失败时可以通过标准输入传递 PNG，外部命令读取带中文和空格的路径，核对 192×192 所有 RGBA 字节。修正测试脚本的焦点时序后额外连续通过 3 轮。另实测 600×400 照片原图复制无像素差异，旋转后复制得到 400×600。去掉测试进程 PATH 中的 wl-copy 后，应用明确提示缺少 wl-clipboard。

以下命令需要独立的空显示器、Weston、wl-clipboard、python3-pil、python3-xlib、Xvfb、xauth、D-Bus 和可用的 Vulkan 驱动。脚本会发送键盘事件，勿在日常桌面上直接运行。可以用 `--binary` 指定解压后的可执行文件。

```sh
xvfb-run -a -s '-screen 0 1280x800x24 -nolisten tcp' dbus-run-session -- /usr/bin/python3 scripts/verify_wayland.py
```

[三平台验收 4d69f21 对应源码](https://github.com/wudi341/LumaView/commit/424b0dc5475c203ca04b104269ca107451e48af0) 通过，每个平台各 44 个默认测试。Ubuntu 上的打包程序通过 X11 与原生 Wayland 检查。三份私有 ZIP 下载后重新核对了 GitHub 归档 SHA-256、ZIP 完整性与各自内部校验文件。macOS 应用包含 arm64 Mach-O 和最低系统版本 12.0，Linux ELF 需要 glibc 2.39。Windows 0.5.5 的 PE 导入表包含 VCRUNTIME140.dll，在没有对应运行库的机器上可能无法启动。

[云端 Debian 本地解压程序](docs/benchmarks/v0.5.5-linux-x11.json)用新配置、默认 64 MiB 缓存、15 秒空闲测量，方法同 v0.5.4。空着色器缓存首图 1146.2 ms，7 次新进程启动的首图中位 192.2 ms，24 次切换中位 18.8 ms、P95 27.6 ms。空闲 RSS 203.40 MiB、单核 CPU 0.4%，大 JPEG 峰值 164.32 MiB，万图扫描中位 10.398 ms。

[连续导航压力测试](docs/benchmarks/v0.5.5-64mib-soak.json)使用 240 个路径，实际显示 1200 次 1080p 切换，每张停留 55 ms。用标题和红绿标记确认。中位 31.8 ms，P95 46.3 ms，最大 240.3 ms。前后 600 次各 10 个 RSS 样本的中位数为 235.66 和 235.88 MiB，进程峰值 254.44 MiB。不能据此排除所有长期资源泄漏。

## v0.5.6

本地 Linux 通过格式、严格 Clippy、44 个默认测试、38 个无桌面测试和 Release 构建。目标专用静态链接设置只对 x86_64-pc-windows-msvc 生效。交叉读取 Cargo 的目标编译器参数已看到 `-C target-feature=+crt-static`。[三平台工作流 对应源码](https://github.com/wudi341/LumaView/commit/c0b013f3dcae16eb1971a569bc9450897083be19) 全部通过，每个平台各通过 44 项默认测试。Windows 运行器完成链接、打包及便携程序窗口检查，Microsoft Basic Render Driver 上绘制 64×48 HEIC 后收到了下一帧回调。下载归档后校验 GitHub 摘要与内部 SHA-256，并用独立的 MinGW objdump 检查 PE 导入表。便携 EXE 为 x86_64，已无 VCRUNTIME、MSVCP 或 CONCRT 动态库依赖，仍需系统 ICU 和 Direct3D。安装器已生成，安装与卸载检查在下一版加入。

构建 12aa060 的 macOS 和 Linux 测试包已下载并独立核对归档哈希、内部校验文件和架构。macOS 包含最低版本为 12.0 的 arm64 程序，18 项动态库依赖均为系统路径。应用成功绘制 HEIC，Launch Services 也通过了特殊文件名测试。Linux 包需要 GLIBC_2.39。解压后在另一套 Debian 13 环境通过 X11 和 Weston 回归。使用 strace 跟踪这个程序的 socket 与 connect，打开照片、信息、缩略图、切换、对比、缩放、旋转、翻转及重新加载期间仅见本机 X11 和 D-Bus 的 Unix 域套接字。此观察范围不包含所有系统和交互。

- [Linux Actions 程序](docs/benchmarks/v0.5.6-linux-action.json)沿用前述 7 次启动、24 次换图、15 秒空闲和大 JPEG 方案。空着色器缓存首图 1272.9 ms，首图中位 201.8 ms。换图中位 21.9 ms，P95 39.8 ms。空闲 RSS 203.81 MiB，CPU 占单核 0.866%。8192×5462 JPEG 进程峰值 164.39 MiB。万图枚举过滤与排序由同提交构建的 measure 示例独立执行 11 次，中位 10.718 ms。
- [三次大 PNG](docs/benchmarks/v0.5.6-large-png.json)切换到原始尺寸后细线出现的中位时间 297.1 ms，进程峰值中位 143.56 MiB。
- [4K 120 次换图](docs/benchmarks/v0.5.6-64mib-4k.json)中位 38.7 ms，P95 150.0 ms，峰值 550.53 MiB。单文件用 strace 跟踪 openat，3840×2160 JPEG 在 1960×1360 物理窗口的适应状态下被打开了两次。初次 2400 像素预览已足够，仍请求了覆盖全图的原始区域。
- 后续同一程序[第二轮](docs/benchmarks/v0.5.6-64mib-4k-2.json)和[第三轮](docs/benchmarks/v0.5.6-64mib-4k-3.json)的 P95 为 73.5 ms 和 82.9 ms，内存峰值分别为 550.24 MiB 和 570.77 MiB。分组记录每轮分位数，未将三轮 P95 取平均作为总体 P95。

## v0.5.7

本地离线运行 fmt、严格 Clippy、默认和无桌面测试、Release 测试及构建。默认和 Release 测试各通过 47 项，无桌面 40 项。新增 2 倍缩放下的细节请求、超大图边界和带滤镜 SVG 缓存复用测试。X11 回归和 Weston 路径与图像复制均通过。X11 新增本地 AVIF 首帧测试，未观察到 IPv4 或 IPv6 套接字或连接。Linux 打包脚本为 496 个依赖收集声明，未列出缺失项。该检查不替代完整许可审查。

在同一专用 3840×2160 X11 桌面上，按上文 4K 方法运行本地初版优化构建。文件打开次数在适应窗口、按 1、按 0 三个阶段累计分别为 1、2、2。原版为 2、2、2。[120 次初测](docs/benchmarks/v0.5.7-preview-4k.json)中位 38.1 ms，P95 79.9 ms，进程峰值 310.78 MiB。该二进制使用本地工具链，与上一版的 Actions 程序构建环境不同。

### 启动与文件页缓存

在独立 X11 测试会话中安装 python-xlib 和 vmtouch，使用本机可执行的临时目录。第二行要求目标目录尚未创建。测量下载包时在最后一行追加 `--binary` 和解压后的程序路径。

```sh
cargo build --release --locked --bins --examples
target/release/examples/measure /tmp/lumaview-startup
python3 scripts/bench_cold_x11.py --fixtures /tmp/lumaview-startup --runs 5
```

程序与一张 1920×1080 JPEG 先复制到专用目录。每组从新进程、新应用配置启动，按窗口映射与中央目标像素出现计时。每轮前两次对临时副本执行 POSIX_FADV_DONTNEED，通过 vmtouch 确认两文件驻留页都为 0 才开始。第一次使用新的空 Mesa 着色器目录，第二、三次复用。第三次保留文件页，同时记录实际驻留量。全程不清空系统缓存。这个方法仍可能复用共享库、字体、磁盘和宿主缓存，不能代表整机刚启动的情况。

[本地 Release 原始数据](docs/benchmarks/v0.5.7-cold-local.json)包含 5 轮、15 个进程。对应三组的窗口映射时间中位为 176.8、133.6、115.9 ms。首图中位为 1157.1、207.2、182.3 ms。文件页冷启动时每次验证程序 0/13541 页、JPEG 0/196 页。

### 高 DPI 图形回归

使用 `examples/measure` 生成包含交替明暗细线的 8192×5462 JPEG 与 PNG。先显示适应窗口的图像，按 1 后读取原生窗口中心右侧一段 64 像素的细线，再按 0 还原。检查窗口物理尺寸、相邻像素绿通道差异与回到预览的状态。首次尝试误用了未包含细线的早期 JPEG，确认样本后重新生成。自动脚本直接调用同一版本的生成器，完整回归可在装好工作流列明的依赖后执行。

```sh
xvfb-run -a -s '-screen 0 2560x1600x24 -nolisten tcp' dbus-run-session -- bash scripts/ci-x11.sh target/release/lumaview --check-dpi
```

本地解压程序在 100%、125%、150%、175% 和 200% 五档缩放的 10 组窗口测试通过。逻辑尺寸 980×680，最大物理尺寸 1960×1360。适应状态下相邻像素平均差异不超过 0.6，原始尺寸下 JPEG 为 207，PNG 为 205。该测试每档重开进程，未涉及在两台物理显示器间实时移动窗口。

### 下载包实测

使用上面链接的 Ubuntu 构建，解压后在 Debian 13 x86_64 的专用 X11 测试会话中运行。程序 SHA-256 为 `e999febc63448d4e554ec84b0179e8ffd1b0bd0d534ba9fc0d84b95e3febd8da`。使用 Mesa llvmpipe 25.0.7、Xvfb 1440×960、Xfwm4 和 980×680 客户区。默认解码缓存 64 MiB。各组串行运行。以[原有方法](#复现)生成真实编码的 JPEG，测量到窗口像素变化。万图扫描使用同提交的本地 Release 示例。软件渲染占用进程主存，结果只代表这个测试环境。

| 项目 | 样本 | 观察结果 |
| --- | --- | --- |
| [冷文件页、空着色器缓存](docs/benchmarks/v0.5.7-actions-cold.json) | 5 次 | 窗口映射中位 180.1 ms，首图中位 1041.4 ms |
| 只复用着色器缓存，程序和 JPEG 的页面均不驻留 | 5 次 | 窗口映射中位 134.9 ms，首图中位 205.3 ms |
| 文件页与着色器缓存均保留，新进程 | 5 次 | 窗口映射中位 114.6 ms，首图中位 176.5 ms |
| [常规 1080p 套件](docs/benchmarks/v0.5.7-actions-linux.json) | 7 个进程 | 窗口映射中位 120.1 ms，首图中位 198.3 ms，含首轮空着色器缓存 |
| 换图，每次图像可见后静置 200 ms | 24 次 | 中位 19.9 ms，P95 41.0 ms，最大 68.1 ms |
| 连续换图后的空闲 | 15 秒 | RSS 194.39 MiB，单核 CPU 0.466% |
| 8192×5462 JPEG，独立进程 | 1 次 | 首图 466.5 ms，按 1 后 261.3 ms 出现细线，进程峰值 163.79 MiB |
| [8192×5462 PNG](docs/benchmarks/v0.5.7-actions-png.json) | 3 次 | 首图中位 627.4 ms，按 1 后细线中位 256.2 ms，进程峰值中位 143.47 MiB |
| 10,000 张 JPEG 同目录筛选和自然排序 | 11 次 | 中位 10.403 ms，不含建库和解码 |

[静止窗口额外检查](docs/benchmarks/v0.5.7-actions-idle.json)使用独立进程打开 24 张图片目录中的首张。以 XDamage 监听该客户区的原始变化矩形，打开信息面板和换图各收到 2 条通知。在两次交互之间关闭信息面板，等待 3 秒后静置 60.02 秒，期间 0 条通知。进程前后 RSS 均为 144.15 MiB。由 /proc 进程 CPU 时间读得 350 ms，占单核 0.583%。变化通知只能观察窗口提交结果，不能计量所有后台活动。

[万图目录窗口检查](docs/benchmarks/v0.5.7-actions-directory.json)在 measure 生成的临时目录内把第 1、2、10000 张换成带有红、绿、绿中心标记的 1080p JPEG，余下文件保持 16×16。一次新进程直接打开目录至首个目标像素 240.4 ms。结合标题和像素验证 End 到第 10000 张、右方向键循环到第 1 张、再到第 2 张。批量加入 800 张排序在前的 JPEG 并移出目录，选中项从 2/10000 变为 802/10800 并恢复。两段含文件操作在内分别用时 134.8 ms 和 122.7 ms。三个标记文件前后哈希一致。

### 4K 高 DPI 对照

两个版本均使用各自私有 Actions 的 Ubuntu x86_64 下载包，在相同的 Debian、Xvfb 3840×2160、Openbox、2 倍缩放和 1960×1360 物理窗口上串行测试。使用[相同的 4K 生成与切换方法](#缓存选择依据)，默认 64 MiB 缓存。每轮为不同的 240 个路径，其中有 24 种实际编码画面。每次显示后等待 250 ms，连续切换 120 次，按标题和目标像素同时确认。峰值取进程退出前的 VmHWM。

| 版本与轮次 | 换图中位 | P95 | 峰值 RSS |
| --- | ---: | ---: | ---: |
| [0.5.6 第一轮](docs/benchmarks/v0.5.6-64mib-4k.json) | 38.7 ms | 150.0 ms | 550.53 MiB |
| [0.5.6 第二轮](docs/benchmarks/v0.5.6-64mib-4k-2.json) | 38.0 ms | 73.5 ms | 550.24 MiB |
| [0.5.6 第三轮](docs/benchmarks/v0.5.6-64mib-4k-3.json) | 38.5 ms | 82.9 ms | 570.77 MiB |
| [0.5.7 第一轮](docs/benchmarks/v0.5.7-64mib-4k-1.json) | 36.9 ms | 75.0 ms | 374.70 MiB |
| [0.5.7 第二轮](docs/benchmarks/v0.5.7-64mib-4k-2.json) | 38.4 ms | 63.6 ms | 365.82 MiB |
| [0.5.7 第三轮](docs/benchmarks/v0.5.7-64mib-4k-3.json) | 38.4 ms | 69.5 ms | 359.66 MiB |

三轮进程峰值中位数从 550.53 降到 365.82 MiB，下降 33.55%。换图中位数相近，P95 随调度变化较大。用下载包重新跟踪单张 4K JPEG 的 openat，预览、原始尺寸、再次适应窗口累计打开次数为 1、2、2。仅在放大时补充原始细节。

### Linux 双击与只读检查

在独立 D-Bus 会话中，使用临时 HOME 和 XDG 目录，将解压包内 bin 加入该测试进程的 PATH，复制原始桌面入口和图标，临时指定 PNG 的处理器。用 XTEST 在 Thunar 中向含中文、空格与井号的 Coffee 照片副本发送双击，核对启动进程的命令行、窗口标题和[实际画面](docs/screenshots/README.md#文件关联和右键菜单)。原始尺寸截图中 240,000 个 RGB 像素与文件完全一致。选择菜单“复制路径”，xclip 读取值与原路径相同。退出后检查原图 SHA-256 无变化，关闭历史时配置中的最近列表为空。此操作没有修改工作区外的默认文件关联。

## v0.6.0

[审查记录](docs/REVIEW-0.5.7.md) · [冷启动及大图切换全部样本](docs/benchmarks/v0.6.0-comparison.json)

同机本地 Release 对照。Debian 13、四核 CPU 配额、Rust 1.101.0、Xvfb 1440×960、Xfwm4、Mesa llvmpipe、980×680 客户区、默认 64 MiB 缓存。按旧版、新版顺序重复两轮。每轮每版先测 5 组文件页及着色器缓存组合，后测两档大图浏览。启动观测点为窗口中第一个有效标记像素，数据页清理只作用于测试副本，未清理系统缓存。每次切换都以标题和中心标记同时符合预期为准，每轮最后快速反向发送 7 个按键，再次核对选图。每档的中位数与 P95 用合并后的逐次延迟计算。

| 测量 | 每版样本 | 0.5.7 | 0.6.0 |
| --- | ---: | ---: | ---: |
| 冷文件、空着色器缓存，窗口映射中位 | 10 | 177.6 ms | 188.8 ms |
| 冷文件、空着色器缓存，1080p 首图中位 | 10 | 1040.8 ms | 939.5 ms |
| 冷文件、复用着色器，首图中位 | 10 | 205.5 ms | 173.2 ms |
| 文件及着色器缓存保留，首图中位 | 10 | 182.3 ms | 147.7 ms |
| 44.7 MP JPEG，每张停留 450 ms，中位 / P95 | 24 | 270.1 / 330.9 ms | 15.0 / 66.4 ms |
| 同组两轮峰值 RSS | 2 | 322.96、323.48 MiB | 185.51、191.02 MiB |
| 每张停留 100 ms，中位 / P95 | 24 | 255.5 / 328.5 ms | 120.6 / 168.6 ms |
| 同组两轮峰值 RSS | 2 | 325.25、323.68 MiB | 237.75、217.97 MiB |

冷文件组窗口映射略晚，实际图片更早出现。大图收益依赖浏览节奏、图像压缩方式和设备性能。默认停留时间让预载有时间完成。短停留组会遇到仍在解码的文件。上述结果不适用于所有图库。

在专用 X11 显示器会话运行，需要 python-xlib 与 vmtouch。使用新目录。对旧版复测时通过 `--binary` 传入旧程序路径，运行当前版的测试脚本和生成器。

```sh
cargo build --locked --release --bins --examples
target/release/examples/measure /tmp/lv-normal
target/release/examples/measure /tmp/lv-large --large
python3 scripts/bench_cold_x11.py --fixtures /tmp/lv-normal
python3 scripts/bench_large_x11.py --fixtures /tmp/lv-large --dwell .45
python3 scripts/bench_large_x11.py --fixtures /tmp/lv-large --dwell .1
```

通过本地 fmt、严格 Clippy、51 个默认测试、43 个无桌面测试和 Release 构建。X11 图形回归覆盖五档缩放、大 JPEG 与 PNG 的原始尺寸细线、色彩、动画、损坏文件、设置与多窗。Wayland 在独立 Weston 上回读路径及完整透明图片。

[首次 CI 对应源码](https://github.com/wudi341/LumaView/commit/a92676a9e0f24113d575677d1e26d2c51c82962e) 在 macOS 发现 Linux 专用的 AppContext 导入，在修复提交 fdefdf3 推送后由工作流并发策略替代。[修复后 CI 对应源码](https://github.com/wudi341/LumaView/commit/88e105f11563a1b136320d45423df25449dd3827) 的 Apple Silicon 与 Windows 两个作业通过，均实际运行了打包程序。Ubuntu 作业在软件包安装阶段长时间等待。Linux 本地验证结果单独列于上文。

## v0.7.0

新增独立的原生交互回归和成品测量。准备专用桌面会话，以下命令会在测试时覆盖该会话的剪贴板。macOS 如需运行时编译着色器，在两次构建中同时开启 runtime-shaders。Windows 使用 python，给可执行文件名追加 .exe。测量成品时把第一条脚本的程序路径改成解压后的程序，图形回归用单独的开发构建。

```sh
cargo build --locked --release --bins --examples
python3 scripts/bench_native.py --binary target/release/lumaview --output target/validation/startup.json
cargo build --locked --features native-session --bin lumaview
python3 scripts/native_session.py --binary target/debug/lumaview --frames target/validation
```

- 成品计时从应用入口到首图绘制之后的下一个 GPUI 帧回调。每个文件使用新进程，记录到退出为止的外部时间。macOS 使用 wait4 返回的进程峰值常驻集，Windows 每约 3 ms 读取该子进程的峰值工作集计数器，最后一次取样至进程退出有短窗口。5 次 1080p、3 次 4K 和 3 次 8192×5462 JPEG。未清空系统缓存，不能当作整机冷启动或物理扫描输出时间。
- 交互回归覆盖自然排序、顺逆时针、镜像与翻转、锚点缩放、捏合、拖动、双击、动画暂停和双向逐帧、缩略图、对比、信息、菜单、设置及第二窗口。先从剪贴板读取特殊文件名，再读回旋转后的图片，要求尺寸和上下颜色正确。进程退出后校验三个源文件的 SHA-256。macOS 和 Windows 还要求原有帧与旋转后帧通过 RGBA 读回。
- Linux 此回归在独立 X11 的五档窗口缩放下通过。首次运行定位到按键后没有移动指针会丢失捏合事件，改用捕获阶段的手势坐标后通过。正式程序的 X11 窗口像素回归与 Weston 检查也已通过。默认 51 项、无桌面 43 项测试，严格 Clippy、独立测试特性构建和默认 Release 构建通过。

[私有运行 52043773541 对应源码](https://github.com/wudi341/LumaView/commit/f11a24185f72b1a8d2f0e5f3dfd486463a407b6f) 的三个作业均成功，构建提交 e0b5598。下载验证归档并核对散列后，在两端重查距窗口中心 16 像素处的样本。旋转前左右分别为 RGBA (176,55,36,255) 和 (18,110,157,255)，顺时针旋转后上下顺序相同。macOS 的纹理为 980×653，Windows 为 980×680。Windows 装机检查通过 14 种打开方式，Shell 启动后向该进程的窗口发送左右键，确认带中文、空格与 # 的三个文件按自然顺序双向循环，卸载后默认程序未变。macOS 从明确指定的应用打开特殊文件名，通过只读 DMG 内容比对。

| 平台和原始记录 | 1920×1080 | 3840×2160 | 8192×5462 |
| --- | ---: | ---: | ---: |
| [macOS arm64](docs/benchmarks/v0.7.0-macos-arm64-native.json) | 99.8 ms / 80.22 MiB | 100.0 ms / 110.11 MiB | 242.0 ms / 117.92 MiB |
| [Windows x86_64](docs/benchmarks/v0.7.0-windows-x86_64-native.json) | 92.5 ms / 52.30 MiB | 147.2 ms / 63.80 MiB | 319.4 ms / 62.64 MiB |

每格分别列帧回调与进程峰值的中位数。macOS 的 Metal 可用，GPUI 未报告设备名。Windows 使用 Microsoft Basic Render Driver。平台计数器与运行器条件不同，不能横向评价系统或物理 GPU。

## v0.8.0

在隔离的 X11 桌面先复现 v0.6.0 的两处退化。浏览 8192×5462 JPEG 的 1:1 细线图时，批量写入 320 个同目录文件使画面回到适应窗口。批量写入期间以长度和修改时间都相同的另一张 JPEG 替换当前图，屏幕仍保留旧颜色。修复后加入 scripts/verify_x11.py，同时要求标题中的计数和客户区的像素正确。新增单元测试在解码途中改动文件，检查第一次改动后重新读取，持续变更时返回错误。

scripts/probe.py 现在分别启动一张 HEIC 和一组 HEIC、PNG、SVG。要求三个独立窗口返回 64×48、192×192、512×512 的绘制记录。macOS 应用包还要通过 Launch Services 直接接收文件 URL，诊断命令行禁止携带图片路径。独立的 native-session 验证取消拖放、按键后投递三个外部文件、独立关闭其他窗口以及原图散列。

本地默认 54 项、无桌面 44 项均通过。格式检查、两个特性组合的严格 Clippy、默认 Release 构建、独立 native-session、工作流语法和文档链接检查通过。Linux 以 Xvfb、Openbox 与 llvmpipe 检查三窗绘制、批量变更、五档 DPI 和原有回归，在 Weston 检查原生 Wayland 路径与透明剪贴板。

[构建 e5cc791 对应源码](https://github.com/wudi341/LumaView/commit/7b16c603e57a8a370228569b07cde8627ace875c) 三平台通过。Apple Silicon 上明确指定解压后的应用，由 Launch Services 先后交付一张和一组三张，三窗的尺寸正确。Windows 的便携和安装版均从三个独立窗口收到相同尺寸集合。两端独立测试版本均验证取消和提交多文件拖放、独立关窗和原图不变。此项拖放使用 GPUI 输入事件，尚未由人工从 Finder 或资源管理器拖入。

## v0.8.1

隔离的 X11 配置复现旧进程覆盖问题。先写入未知的顶层键，以当前进程打开图片，再将临时配置改为暗色并关闭历史，最后切图、等待写入并退出。v0.8.0 丢失未知键与新主题，恢复了两条最近路径。v0.8.1 保留未知键与暗色，关闭状态不变，最近路径为零。scripts/verify_x11.py 还启动两个独立进程，验证相同配置下的三条打开记录都能保留，并在关闭历史后检查落盘结果。

默认 58 项、无桌面 48 项测试通过，包含四个写入者同时开始保存、其他进程清空历史、无效配置、写出超限保护。格式、严格 Clippy、Release 构建、独立窗口回归、X11 五档缩放及 Weston 剪贴板检查通过。为超过缓存容量的大图测试，measure 的 --large 可接受 4 到 128 之间的偶数，省略时生成 12 张。

[私有运行 52046219657 对应源码](https://github.com/wudi341/LumaView/commit/9db4ef56251a84d8277cd76c92917315768ff105) 在 macOS arm64、Windows x86_64、Linux x86_64 上通过。三个作业都包含配置并发测试，Linux 额外启动了共享配置的两个独立进程。

## v0.9.0

在同一个 Xvfb、Xfwm4、llvmpipe 会话中，使用 980×680 物理像素窗口和默认 64 MiB 缓存。测试集包含 96 个独立编码的 8192×5462 JPEG，文件共 1,640,697,392 字节。第一张稳定 800 ms 后开始计时，XTEST 注入方向键，标题和实际客户区颜色都匹配才记录。每张完成后停留 100 ms，正向一圈之后间隔 15 ms 反向连按七次，验证目标及 800 ms 后仍显示正确图像。记录导航期间的进程 CPU 时间及包括反向操作在内的进程峰值 RSS。系统和着色器缓存均未清空。

[方案比较和逐张数据](docs/benchmarks/v0.9.0-large-experiments.json)保留了开发阶段的可执行文件散列和所有样本。以下每组均按试验、原版、原版、试验的顺序在同一台机器交替运行。每行合并 192 次切换，P95 按向上取整的顺位计算。试验二之后独立整理了预取模块和取消逻辑。

| 方案 | 中位数 | P95 | 两轮峰值 MiB | 两轮 CPU 秒 |
| --- | ---: | ---: | ---: | ---: |
| 试验一对照 v0.8.1 | 107.12 ms | 163.48 ms | 320.98 / 360.15 | 20.34 / 21.31 |
| 流式读取并跟踪逻辑位置 | 92.35 ms | 164.44 ms | 223.20 / 230.99 | 20.78 / 20.83 |
| 试验二对照 v0.8.1 | 107.85 ms | 155.72 ms | 331.96 / 322.61 | 21.31 / 21.02 |
| 加入快速同向预取 | 21.46 ms | 48.04 ms | 217.65 / 229.34 | 19.28 / 19.27 |

另有三种单轮观察。直接使用标准文件缓冲时中位数升至 1106 ms。对同一张 photo0.jpg 的单图诊断用 strace -f -qq -c -e lseek 单独统计，整个进程共调用 404342 次，跟踪缓冲位置后 306 次，整文件读入的 v0.8.1 为 285 次。系统调用跟踪不参与上表计时。复用大输入缓冲的候选版本峰值为 247.51 MiB，最终选择按需读取。整理模块后另外测了 32 次切换，32 MiB 缓存中位 107.89 ms，关闭预取中位 204.92 ms，两种设置都停在 photo25.jpg。

在专用 X11 桌面复测。measure 要求使用新的输出目录。

```sh
cargo build --release --locked --bins --examples
target/release/examples/measure /tmp/lv-large96 --large 96
python3 scripts/bench_large_x11.py --fixtures /tmp/lv-large96 --dwell .1
python3 scripts/bench_large_x11.py --fixtures /tmp/lv-large96 --dwell .1 --steps 32 --cache-mib 32
python3 scripts/bench_large_x11.py --fixtures /tmp/lv-large96 --dwell .1 --steps 32 --no-prefetch
```

### 成品连续浏览测量

```sh
python3 scripts/bench_gallery_native.py --binary target/release/lumaview --output target/validation/gallery.json
```

脚本为每种分辨率生成 32 个 JPEG 文件，使用临时配置、默认缓存并开启预取。--check-gallery DELAY_MS DIRECTORY 直接向本进程 GPUI 窗口发送右方向键，计时到加载完成、绘制该索引后的下一个平台帧回调。静态目录含 2 到 128 张图片，延时范围为 0 到 1000 ms。要求逐项浏览并循环到首图。检查的是索引、加载完成状态、原图尺寸和帧回调，与上面的独立屏幕像素观察分开记录。最后静置两秒，在随后六秒内抽取约五秒的 CPU 和 RSS。CPU 按一个逻辑处理器的百分比报告。macOS 从 ps 读取空闲样本，Windows 使用子进程的进程时间与工作集计数器，Linux 读取该进程的 procfs。短期采样会受计数器精度和运行器噪声影响。峰值方法同 v0.7.0。

本地默认 62 项、无桌面 50 项、格式、两个特性组合的严格 Clippy 和 Release 构建通过。X11 五档 DPI、同名替换、双进程和动画回归、独立 GPUI 输入会话及 Weston 剪贴板通过。错误命令行参数、损坏的单图和损坏的目录样本均及时以失败状态退出。

[Linux 本地 Release 逐帧测量](docs/benchmarks/v0.9.0-linux-gallery.json)使用四个可用逻辑处理器与 980×680 的 llvmpipe 窗口。100 ms 停留下，1080p、4K、8192×5462 的帧回调中位数分别为 27.80、27.77、27.76 ms，相应 P95 为 43.18、101.05、113.71 ms。大图改为停留 450 ms 后，中位数 29.77 ms、P95 为 45.35 ms。此组记录的 revision 为空，散列对应源码提交前完成的本地构建。

### v0.9.0 提交对应的 Release 验证

[交替复测原始记录](docs/benchmarks/v0.9.0-release96.json)使用与方案试验相同的 Linux 环境、96 张图和顺序，各版本 192 次。v0.8.1 中位 107.89 ms，P95 为 162.02 ms，两轮峰值为 342.62 和 325.20 MiB。v0.9.0 中位 21.18 ms，P95 为 103.71 ms，峰值 227.89 和 233.41 MiB。两轮 v0.9.0 的 P95 分别是 28.51 和 134.43 ms，长尾存在波动。不可把最快一轮代替合并结果。

[私有运行 52047512483 对应源码](https://github.com/wudi341/LumaView/commit/a0e7b5a0cd950285803f7a6491bbb1d6e429d79d) 三端作业全部成功。下载并复核两个验证归档。每个平台的启动、持续浏览记录均来自相同版本和二进制散列。下表按先后顺序列出应用入口到首次绘制后的帧回调中位数、切图中位数与 P95、浏览进程峰值及静置后的常驻集。每轮持续浏览含 32 个独立 JPEG，计时 32 次，最后一次返回第一张。macOS 运行器可用五个逻辑处理器，Windows 运行器有两个，未进入要求四个可用逻辑处理器的额外预载分支。

| 托管系统与分辨率 | 停留 | 启动 | 切图中位 / P95 | 峰值 / 空闲 MiB | 空闲单核 CPU |
| --- | ---: | ---: | ---: | ---: | ---: |
| macOS 1080p | 100 ms | 100.3 ms | 33.52 / 36.76 ms | 183.62 / 182.02 | 0.396% |
| macOS 4K | 100 ms | 103.4 ms | 29.43 / 37.49 ms | 215.86 / 211.34 | 0.794% |
| macOS 8192×5462 | 100 ms | 239.7 ms | 30.02 / 34.47 ms | 185.34 / 182.61 | 0.795% |
| macOS 8192×5462 | 450 ms | 同上 | 28.20 / 38.42 ms | 178.03 / 177.97 | 0.000% |
| Windows 1080p | 100 ms | 80.1 ms | 63.54 / 94.65 ms | 129.69 / 118.52 | 0.000% |
| Windows 4K | 100 ms | 145.4 ms | 63.92 / 93.97 ms | 138.64 / 117.91 | 0.312% |
| Windows 8192×5462 | 100 ms | 341.1 ms | 95.54 / 139.90 ms | 124.00 / 112.59 | 0.000% |
| Windows 8192×5462 | 450 ms | 同上 | 55.52 / 94.12 ms | 125.56 / 114.37 | 0.000% |

[macOS 启动](docs/benchmarks/v0.9.0-macos-arm64-startup.json) · [macOS 浏览](docs/benchmarks/v0.9.0-macos-arm64-gallery.json) · [Windows 启动](docs/benchmarks/v0.9.0-windows-x86_64-startup.json) · [Windows 浏览](docs/benchmarks/v0.9.0-windows-x86_64-gallery.json)

macOS 使用 Metal，Windows 使用 Microsoft Basic Render Driver。均为 1 倍缩放，系统缓存未受控。0.000% 表示取样期间没有测得计数器变化。用户实际机器的 DPI、GPU、显示刷新率和照片组成会改变结果。

### 万图持续浏览

[Linux X11 长测数据](docs/benchmarks/v0.9.0-endurance-x11.json)来自 v0.9.0 本地 Release，使用 v0.9.1 引入的生成器和观察脚本。环境同上述 96 张 JPEG 试验。目录中有 9600 张 640×400、360 张 1920×1080、30 张 3840×2160、10 张 8192×5462。每张独立编码，用 16 个高反差方格记录序号和参考值。按右键前进，直到标题、目录位置与实际像素编号都符合才记录完成，每次停留 25 ms。一圈结束后再次核对全部 10000 个文件的 SHA-256 均未改变。

- 打开目录到窗口映射 200.9 ms，到首张 8192×5462 JPEG 出现测试色块 289.8 ms。449.0 秒完成 10000 次切换，含停留时间。切换中位 21.51 ms，P95 为 34.14 ms，最大 423.89 ms。耗用进程 CPU 时间 175.07 秒。
- 每 250 次记录一次，40 个采样点有 25 至 26 个文件描述符，均为 39 个线程。RSS 范围 209.46 至 248.14 MiB，内核记录的峰值 252.30 MiB。前十次与后十次采样的 RSS 中位数为 229.77 和 223.12 MiB。这段观察未发现持续上升趋势。
- 静置 60.05 秒，RSS 从 218.42 到 218.21 MiB，CPU 约占单核 0.383%。XDamage 报告 0 个重绘事件，静置前的信息面板与静置后换图分别触发 2 个与 1 个事件。静置后再次核对目标编号。
- 这是自动化混合尺寸负载。大型相机照片占比较低，大图密集切换见前一节。尚未覆盖多天运行或实体设备电池消耗。

在专用 24 位 X11 会话中复现，需 XTEST、DAMAGE 与 python-xlib。生成器使用空闲磁盘空间约 1.5 GiB。当前版本的脚本还会在启动前与退出后分块计算 SHA-256 并核对整个编号序列。散列检查会预热文件页，以下测试不用于估算冷盘读取。

```sh
target/release/examples/measure /tmp/lv-numbered --endurance
(cd /tmp/lv-numbered && sha256sum scene*.jpg) > /tmp/lv-before.sha256
python3 scripts/endurance_x11.py --album /tmp/lv-numbered
(cd /tmp/lv-numbered && sha256sum -c --quiet /tmp/lv-before.sha256)
```

### Linux resident memory · Linux 常驻内存

The [six package sessions](docs/validation/1.0.0-beta.1/MEMORY-RECHECK.md) used the same 10,000-file directory and disposable X11 display. To repeat the measurements, build the `measure` example, generate the directory above and set OLD and NEW to the absolute paths of the two verified Linux executables. Run each command separately on a glibc system with no allocator overrides. Save stdout from each trial to a different JSON file outside the source directory. The parent checks all numbered JPEG hashes before and after each run. The input-set identifier in the report hashes the raw SHA-256 digests in lexicographic filename order.

复测[六轮成品内存](docs/validation/1.0.0-beta.1/MEMORY-RECHECK.md)时，按上文用 `measure` 生成一万个编号文件。OLD 和 NEW 分别指向两版经过核验的 Linux 程序绝对路径。使用独立 X11 桌面和无自定义分配器配置的 glibc 系统，逐条运行，将各轮标准输出分别保存到源码目录外的 JSON 文件。每轮前后均检查所有编号 JPEG 的散列。报告中的图库标识对按文件名字典序拼接的原始 SHA-256 摘要再次计算 SHA-256。

```sh
python3 scripts/endurance_x11.py --album /tmp/lv-numbered --binary "$OLD" --memory-map
python3 scripts/endurance_x11.py --album /tmp/lv-numbered --binary "$NEW" --memory-map
python3 scripts/endurance_x11.py --album /tmp/lv-numbered --binary "$NEW" --memory-map --max-arenas 2
python3 scripts/endurance_x11.py --album /tmp/lv-numbered --binary "$NEW" --memory-map --no-prefetch
python3 scripts/endurance_x11.py --album /tmp/lv-numbered --binary "$NEW" --memory-map
python3 scripts/endurance_x11.py --album /tmp/lv-numbered --binary "$OLD" --memory-map
```

The optional memory probe gives the viewer fresh state and cache directories. It records only selected numeric `/proc` counters for its direct child. A missing or restricted `smaps` yields `null` for that breakdown. Use the kernel's `VmHWM` for peak RSS. Mapping totals and anonymous memory overlap. The diagnostic arena limit sets `MALLOC_ARENA_MAX` in the viewer child only. The prefetch switch uses a temporary preferences file. Neither option changes system or installed viewer settings.

可选内存测试为查看器临时建立新的状态和缓存目录，只记录本轮直接子进程的部分 `/proc` 数值。若系统缺少 `smaps` 或限制读取，映射分类为 `null`。峰值按内核 `VmHWM` 计算。映射统计与匿名页存在重叠。分配区上限只为子进程设置 `MALLOC_ARENA_MAX`，关闭预载使用临时偏好文件，两者均不改变系统配置或已安装应用的设置。

## v0.9.1

新增渐进 JPEG 的采样和系数估算、实际解码和局部 1:1 对照，包含 65×49、4:2:0 测试素材。SVG 检查深层嵌套、输入上限、滤镜复杂度与图案颜色。JPEG EXIF 摘要同原容器解析结果比对。默认 65 项和无桌面 53 项测试、格式、两组严格 Clippy、默认 Release 和独立图形回归特性构建通过。
Linux 专用桌面的 X11 交互和五档 DPI、Weston 剪贴板、独立 native-session 也通过。

[私有运行 52049047590 对应源码](https://github.com/wudi341/LumaView/commit/c0ac80e9014aba99940c8976b90085f9c8749a47) 的三个作业均通过，覆盖成品、连续浏览和独立的原生图形检查。

## v0.9.2

[空闲回收对照数据](docs/benchmarks/v0.9.2-idle-cache.json)在同一 Linux X11 会话、980×680 物理像素和 64 MiB 预算下，对每种分辨率依次运行候选、v0.9.1、v0.9.1、候选。候选为加入回收逻辑时的本地 Release。前两组目录各 24 张，第三组 96 张，均为 JPEG。每次先切换 32 次，每张停留 100 ms。结束一秒后记录 RSS，再静置六秒，核对当前图片后再测下一张首次可见像素。最后一次反向连按后重新核对画面。

| 分辨率 | 两轮候选释放 RSS | 候选恢复用时 | v0.9.1 恢复用时 |
| --- | ---: | ---: | ---: |
| 1920×1080 | 52.47 / 66.33 MiB | 93.93 / 43.12 ms | 71.58 / 32.68 ms |
| 3840×2160 | 60.25 / 15.63 MiB | 87.69 / 41.03 ms | 97.93 / 106.47 ms |
| 8192×5462 | 58.21 / 22.93 MiB | 22.70 / 38.50 ms | 69.17 / 112.26 ms |

对照组的 RSS 在六秒内无变化。候选的六轮均观察到下降。恢复样本很少，1080p 两轮较慢，其余四轮较快，不能据此断言恢复延时一定改善。使用 scripts/bench_large_x11.py 并传入 --steps 32 --dwell .1 --rest 6 可复现。

本地默认 66 项、无桌面 54 项测试，格式、两组严格 Clippy、Release、X11 五档 DPI 与独立 Weston 检查通过。独立会话在 1、1.25、1.75 和 2 倍缩放检查幻灯片实际切换、停止、F11 与 Esc 的全屏状态。XDG Portal 缺失的隔离 Linux 桌面使用 YAD 0.40.0，实际双击文件列表中带中文、空格和 # 的 AVIF 后，再取消目录选择，窗口保留该图，测试素材散列不变。未据此推断 XDG Portal 的正常交付。

[万图重跑](docs/benchmarks/v0.9.2-endurance-x11.json)使用相同的编号图库，运行前后 10000 个文件散列一致。445.75 秒完成一圈，中位 21.33 ms，P95 为 35.37 ms，最大 275.18 ms。40 个采样点全部为 25 个文件描述符和 39 个线程，进程峰值 247.99 MiB。60.05 秒静置期间，RSS 从 236.52 降到 187.21 MiB，单核 CPU 0.416%，无重绘，前后各捕获一个有效的对照事件。

[运行 52049891181 对应源码](https://github.com/wudi341/LumaView/commit/02abb08c24e488b93c6a07488aeefb074402576d) 的 macOS 作业通过，Launch Services 验证启动时单文件、启动时三文件和已有欢迎窗口接收三文件的三条路径，还验证了全屏进出和幻灯片。Linux 的四写入者测试出现 350 ms 等锁超时。Windows 成品计时和安装检查通过，独立会话已成功通过系统选择框打开 AVIF，随后测试脚本误要求取消目录对话框也必须出现文件名组合框，未发出取消。v0.9.3 调整了两处逻辑，复测结果单独记录。

## v0.9.3

- 选择器回归只向测试进程 PID 所属的可见系统文件选择框发消息。选择文件要求唯一文件名输入框和确认按钮，取消只要求唯一的取消按钮。
- 模拟配置写入者持有锁 500 ms，在释放前改变主题并关闭历史，检查另一写入者保留这些更改。八项配置测试包含四写入者用例，连续运行八轮通过。
- X11 五档缩放逐一读取 --check-window 的 8192×5462 JPEG 首张纹理报告，1 倍为 1024×683，1.25 倍为 1225×817，1.5、1.75、2 倍为 2048×1366。在 2 倍、1960×1360 客户区用 strace -f -e trace=openat -P 限定到一张独立的 3840×2160 JPEG。v0.9.2 在初次适应窗口、进入 1:1 和返回适应时的累计打开次数为 2、3、3，v0.9.3 为 1、2、2，均为只读。跟踪未参与计时。
- 通过 GPUI 键盘事件切换到快捷键页并测试冲突、分配和重置。首次驱动只有 KeyDown，GPUI 的按钮在 KeyUp 激活。补上完整按键后在 1 倍和 2 倍专用桌面通过。实际双击 Linux 后备文件选择框的中文 AVIF、取消目录选择、原始素材散列也通过。
- 本地默认 69 项、无桌面 57 项测试、格式、两组严格 Clippy、Release 构建、工作流语法、文档链接、X11 像素及 Weston 回归通过。

[运行 52051307621 对应源码](https://github.com/wudi341/LumaView/commit/7fa0415ee6c57b7f988920666165a24a695b7ed7) 的 Linux 和 Windows 作业通过。Linux 四写入者与慢同步测试通过，五档 DPI 首帧复核成功。Windows 验证了实际的系统文件选择和目录取消，以及冲突、快捷键分配与重置。Mac 的成品启动、运行中打开、只读 DMG 和持续浏览通过。独立图形回归检测到原生文件面板和选择模式，但模拟 Esc 后等待取消回调超时，因此该作业未通过。

两端都在 1 倍缩放下记录到 1080p、4K、8192×5462 的首次上传纹理分别为 1200×675、1440×810、1024×683。Windows 仅有两个可用逻辑处理器。100 ms 停留浏览大 JPEG 时，中位 157.08 ms，P95 为 202.78 ms，进程峰值 123.96 MiB，空闲工作集为 67.29 MiB。详见 [Windows 启动](docs/benchmarks/v0.9.3-windows-x86_64-startup.json)、[Windows 浏览](docs/benchmarks/v0.9.3-windows-x86_64-gallery.json)、[Mac 启动](docs/benchmarks/v0.9.3-macos-arm64-startup.json)、[Mac 浏览](docs/benchmarks/v0.9.3-macos-arm64-gallery.json)。

## v0.9.4

[双核限制实验](docs/benchmarks/v0.9.4-dual-core.json)只对新启动的测试进程使用 taskset --cpu-list 0,1，未更改系统 CPU 设置。使用与 v0.9.0 一样的 X11 环境、96 张大图和 100 ms 停留。v0.9.3 与允许双核预取的试验版按原版、试验、试验、原版交替，各合并 192 次。切换中位数从 106.65 ms 降到 29.47 ms，P95 从 152.79 ms 降到 91.03 ms。两轮导航 CPU 时间合计从 42.32 s 降到 39.45 s。原版两轮进程峰值 210.52、216.54 MiB，试验为 203.15、204.14 MiB。此项不能当作 Windows 实测。

macOS 专用图形回归改为向当前进程的 NSOpenPanel 发送 AppKit 原生取消动作。常规构建和核心库保持禁止 unsafe，测试驱动仅这一处绑定有局部说明。Linux 本地默认 69 项、无桌面 57 项、格式、两个特性组合的严格 Clippy、Release 构建、X11 五档 DPI、Wayland 剪贴板及独立会话通过。

### XDG Portal 与精确定位

在嵌套 Xvfb、Openbox、独立 D-Bus 与临时配置下，使用 xdg-desktop-portal 1.20.3 和 GTK 后端 1.15.3。X11 直接使用测试桌面，Wayland 使用 Weston 桌面模式且查看器与 GTK 均移除 DISPLAY。两种环境都完成如下流程。

1. 用 Ctrl+O 打开系统选择框，选择含中文、空格和 # 的 AVIF。将测试剪贴板替换成无关内容，再要求查看器复制路径并逐字节比对。
2. 按 Ctrl+E 定位，读取 Thunar 所选项目的 text/uri-list，验证只选中一项且指向同一文件。
3. 请求目录选择后取消，检查当前路径未改变。再前进到下一张 GIF，检查路径、两次 Portal 请求、正常退出和原文件散列。

运行脚本需 xauth、Xvfb、Openbox、D-Bus、gdbus、xdotool、xclip、Weston、wl-clipboard、Portal 和 GTK 后端。--thunar 开启定位验证。非标准安装目录可以通过 --libexec 指定 Portal 可执行文件所在目录。脚本内部创建独立显示与临时 HOME，不会把对话框发送到调用者的桌面。

```sh
python3 scripts/verify_portal.py --binary target/release/lumaview --thunar
```

Weston 的 kiosk 模式会令 GTK 对话框全屏并截掉控件，因此选择器测试使用桌面模式。该合成器没有给 Portal 提供可关联的父窗口标识，文件返回成功，窗口层级仍需真实桌面验证。独立剪贴板回归沿用 kiosk 模式。

### v0.9.4 托管平台复测

[三平台构建 7e038ef 对应源码](https://github.com/wudi341/LumaView/commit/8f52fd421ccd0ab0312858fbae4f089658ea90a0) 通过。macOS 以 NSOpenPanel 自身的取消方法测试选文件和目录两种模式，两次都保留了原图。Windows 安装、打开方式、卸载、选文件和取消选目录通过。两端的旋转前后 RGBA 像素位置、系统剪贴板、全屏与设置键盘回归通过。Linux 通过 X11 和原生 Wayland 测试。

- [Windows 启动](docs/benchmarks/v0.9.4-windows-x86_64-startup.json)和[浏览](docs/benchmarks/v0.9.4-windows-x86_64-gallery.json)仍使用两个逻辑处理器和 Microsoft Basic Render Driver。32 张 8192×5462 每张停留 100 ms，中位数从 v0.9.3 的 157.08 降至 84.24 ms，P95 从 202.78 降至 178.93 ms。峰值工作集从 123.96 升至 134.95 MiB，空闲从 67.29 降至 66.50 MiB。450 ms 停留时中位 48.39 ms。不同运行器实例可能影响数据。
- [Mac 启动](docs/benchmarks/v0.9.4-macos-arm64-startup.json)和[浏览](docs/benchmarks/v0.9.4-macos-arm64-gallery.json)使用五个逻辑处理器。8192×5462 首图帧回调中位数 255.9 ms，100 ms 停留切图中位数 27.55 ms，P95 为 65.96 ms。两端均为 1 倍系统缩放。

## v0.9.5

[高 DPI 连看 JPEG 原始对照](docs/benchmarks/v0.9.5-hidpi.json)在独立 3440×2080 Xvfb、Openbox、Mesa llvmpipe 和四个可用逻辑处理器下完成。比较本地 v0.9.4 Release 与加入快速预览、尚未更新版本号的候选。使用 96 张独立编码的 8192×5462 JPEG，每张显示后停留 100 ms。计时从方向键到标题和目标中心颜色都已匹配，包含临时预览。计算全部样本的最近名次 P95。每轮还要在反向连按后核对最终画面。

| 物理客户区 | 每版样本 | 中位数 ms | P95 ms | 各轮进程峰值 MiB | 合计导航 CPU 秒 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1960×1360 | 192 | 44.07 → 32.39 | 83.24 → 62.67 | 349.72–350.29 → 297.57–316.73 | 54.58 → 43.09 |
| 1225×850 | 384 | 27.94 → 22.91 | 76.52 → 71.14 | 329.33–343.68 → 262.55–303.74 | 102.85 → 78.58 |

先按候选、原版、原版、候选交替，各跑 2 倍和 1.25 倍。1.25 倍候选第二次出现连续七次超过 150 ms 的样本，该轮 P95 为 189.80 ms。再按原版、候选、候选、原版各跑一轮 1.25 倍，未重复该现象，原因未确认。表中保留了全部样本。每轮在专用桌面重复以下命令。

```sh
target/release/examples/measure /tmp/lv-hidpi --large 96
GPUI_X11_SCALE_FACTOR=2 python3 scripts/bench_large_x11.py --fixtures /tmp/lv-hidpi --dwell .1 --steps 96
GPUI_X11_SCALE_FACTOR=1.25 python3 scripts/bench_large_x11.py --fixtures /tmp/lv-hidpi --dwell .1 --steps 96
```

画质回归另用 scripts/verify_x11.py --check-dpi。在独立进程直接打开目标图，读取一块 192×96 纹理区域。关闭预取后重开，连续按两次右方向键，检查文件名与最后一张独有的绿色标记。1.25 倍和 2 倍均先看到预览，再过 484、454 ms，采样区域与直接打开完全相同。进入原图模式后能辨认单像素细线，恢复适应窗口后再次逐像素匹配。以上为单次观察，非响应时间保证。

### 窗口寿命与原生细节测试

在隔离的 1440×960 Xvfb 和 Xfwm4 中，使用 scripts/lifecycle_x11.py 对[本地 v0.9.4 Release](docs/benchmarks/v0.9.4-lifecycle.json) 进行 90 轮操作。保持一个主窗口，逐次新建窗口，用最近记录打开同一张 8192×5462 图片。三种情况轮流执行，分别在显示 1∶1 细线后、按旋转键 100 ms 后、按 F5 看到旧图消失后关闭新窗。后两种情况无法断言关闭事件抵达时工作线程是否仍在运行。窗口关闭到确认主窗口的文件标记可见，中位数 4.09 ms，P95 为 11.02 ms。第 30 和 90 轮进程常驻集为 189.55 和 189.79 MiB，均为 39 线程、25 文件描述符。最后再次进入和退出原始尺寸，正常退出并核对输入散列。

```sh
target/release/examples/measure /tmp/lv-life
python3 scripts/lifecycle_x11.py --binary target/release/lumaview --fixtures /tmp/lv-life --cycles 90
cargo build --locked --features native-session --bin lumaview
python3 scripts/native_session.py --binary target/debug/lumaview --large-detail
```

--large-detail 要求先构建同平台的 Release measure 示例。在独立测试进程中打开有细线标记的 8192×5462 JPEG。macOS 与 Windows 直接读回原生渲染纹理，截取中心偏右的 64×32 条带，检查中行相邻绿色通道的平均绝对差值。适应窗口时要求小于 85，原始尺寸时要求大于 130。之后使用 GPUI 测试接口连续切换比例，检查 2 倍的物理纹理覆盖和恢复。此处是应用层比例模拟，不能覆盖系统更换显示器的事件。测试脚本仅在专用图形会话中使用，会更改测试剪贴板。

本地 v0.9.5 通过默认 70 项和无桌面 57 项测试、三组严格 Clippy、格式、Release 和测试驱动构建。X11 完整回归（重跑的 1.25 倍与 2 倍区域匹配用时为 652 与 511 ms）、Weston 剪贴板、独立原生会话 8K 局部读取与 GPUI 缩放请求均通过。

### v0.9.5 托管原生回读

[ec89ddc 的三平台 CI 对应源码](https://github.com/wudi341/LumaView/commit/55ae7ff279277d0ca3c16a3a3cde669c3dc57922) 通过。三端均通过 70 项默认、57 项无桌面测试。重新下载 [Apple Silicon 对应源码](https://github.com/wudi341/LumaView/commit/55ae7ff279277d0ca3c16a3a3cde669c3dc57922) 和 [Windows 对应源码](https://github.com/wudi341/LumaView/commit/55ae7ff279277d0ca3c16a3a3cde669c3dc57922) 的私有验证归档，核对外层 SHA-256，并独立读取两端 Metal 与 Direct3D 渲染结果。

- 原始和顺时针旋转后，两端水平和垂直中线在中心两侧 16 像素处分别读到 RGBA (176,55,36,255) 与 (18,110,157,255)。
- 8192 JPEG 的适应窗口与原始尺寸条带，相邻绿色通道平均绝对差在两端均为 0.19 与 207.00。两台托管桌面实际比例为 1 倍。强制 GPUI 依次接收 1、1.25、1.5、1.75、2 倍比例后，两端均生成足够覆盖 1960 像素目标的图像，回到原生比例成功。

## v0.9.6

[逐次切换及重绘对照](docs/benchmarks/v0.9.6-navigation.json)保留不同试验阶段的程序散列、顺序与慢样本。下列值来自本地 Release。图形测量同 v0.9.5，双窗口试验另外使用 1440×960 Xfwm4。XDamage 记录 X11 客户区的更新通知，不代表真实屏幕扫描或显示器帧率。

- 双窗口分别显示 1080p 图，客户区均为 680×520。先按 I 开关信息面板以确认能捕获第二扇窗口的变化。主窗切 72 次，每图停留 80 ms。v0.9.5 的另一扇静止窗口两轮分别有 72、72 个更新事件，限制设置通知的候选为 0、0。两轮 CPU 合计从 3.25 s 降至 1.87 s。将位置设置改为 X11 协议后，用仓库脚本各复测 48 次，结果 48 与 0。
- 2 倍缩放，96 张 8192×5462 JPEG，100 ms 快速切换之外另测 250 ms 停留。单独在测试目录用 Linux inotify 同时订阅打开和关闭，36 次导航中检查第 4 至 26 号文件，避开起始预取与反向连按。原版两轮均有 46 次打开，改为从预览就绪起等待一个连续浏览间隔后分别为 27 和 23 次。慢帧仍可能触发二次读取。
- 在加入上述间隔及设置处理调整后，按候选、原版、原版、候选的顺序，在相同桌面和 250 ms 停留下各测 192 次。中位数从 24.84 升至 33.32 ms，P95 从 105.18 降至 72.05 ms，导航 CPU 时间 52.44 降至 45.94 s。两轮峰值从 334.90、334.74 降至 307.15、308.67 MiB。此组对照早于下述活动窗口优化。
- 最后比较跳过旧图重绘的效果，每轮 32 次，停留 100 ms。关闭预取时，调整前两轮 XDamage 更新各 64 次，调整后各 33 次。CPU 时间合计 18.94 降至 16.41 s，P95 从 378.10 降至 332.72 ms。开启预取时，两轮均从 34 次降至 32 次，CPU 合计 15.38 降至 15.04 s，中位数 32.78 与 32.57 ms，P95 从 136.89 降至 94.05 ms。这里的计时包括额外的 X11 同步。

```sh
python3 scripts/lifecycle_x11.py --binary target/release/lumaview --fixtures /tmp/lv-life --redraws 48
GPUI_X11_SCALE_FACTOR=2 python3 scripts/bench_large_x11.py --fixtures /tmp/lv-hidpi --steps 32 --dwell .1 --damage --no-prefetch
GPUI_X11_SCALE_FACTOR=2 python3 scripts/bench_large_x11.py --fixtures /tmp/lv-hidpi --steps 32 --dwell .1 --damage
python3 scripts/bench_gallery_native.py --library --binary target/release/lumaview --output target/validation/library.json
```

### 万文件与千图浏览

--library 先用同平台 measure 创建 10000 个有效的小 JPEG 文件，11 次扫描包含目录枚举、过滤、自然排序和索引，不含生成与解码。再单独创建 1000 张编号照片，960 张 640×400、36 张 1920×1080、3 张 3840×2160 和 1 张 8192×5462。用 --check-gallery 0 连续前进到下一帧并回到首图。该诊断接受 2 到 1024 张静态照片，整体限时五分钟。逐项核对索引、尺寸和帧回调，比较浏览前后的源文件散列。约每 100 张取一份工作集或 RSS 和累计 CPU 时间，记录取样时观察到的确切步数。计时和空闲采样同[原生成品测量](#成品连续浏览测量)。检查文件散列会预热文件缓存，不能据此推断冷盘速度。这项检查使用应用回调，独立像素编号验证另见[万图持续浏览](#万图持续浏览)。

[本地 v0.9.6 Linux Release 记录](docs/benchmarks/v0.9.6-linux-library.json)中，万文件扫描中位数 10.33 ms。千图浏览中位 31.94 ms，P95 为 32.32 ms。峰值 236.66 MiB，空闲 207.07 MiB，约五秒内 CPU 折合单核 1.19%。千张原图散列保持不变。默认 73 项、无桌面 57 项测试、格式、三组严格 Clippy、Release、原生输入与缩放会话、X11 像素与设置错误恢复、Weston 剪贴板、两种桌面上的 Portal 选图和 Thunar 定位均通过。1.25 倍和 2 倍连按后区域与直接打开完全匹配，此次分别等待 613 与 578 ms。

[v0.9.6 三平台 CI 对应源码](https://github.com/wudi341/LumaView/commit/e2f73b7c97c9102a963663856a8ea73e99dd7f74) 全部通过。下载验证归档后核对同一平台的三个报告与构建提交、可执行程序散列一致。以下两个平台均完成 1000 次换图、源文件比对、真实系统文件选择框、原生渲染细线和 GPUI 缩放回归。

| 托管平台 | 万文件扫描中位数 | 千图切换中位 / P95 | 峰值 / 空闲内存 MiB | 短时空闲 CPU 折合单核 |
| --- | ---: | ---: | ---: | ---: |
| [macOS 15 arm64](docs/benchmarks/v0.9.6-macos-arm64-library.json) | 11.25 ms | 33.06 / 36.30 ms | 225.22 / 223.72 | 采样差值为 0 |
| [Windows Server 2025 x86_64](docs/benchmarks/v0.9.6-windows-x86_64-library.json) | 22.73 ms | 78.10 / 94.86 ms | 136.00 / 68.57 | 0.31% |

macOS 的工具按百分之一秒记录 CPU 时间。一次约五秒窗口中差值为 0 不能证明 CPU 始终为零。Windows 使用 Microsoft Basic Render Driver。

### 分发副本的符号与启动成本

[本地 Linux Release 符号对照](docs/benchmarks/v0.9.6-symbols.json)使用 Xvfb、Xfwm4、llvmpipe 和 1080p JPEG。对 v0.9.6 用 GNU strip --strip-unneeded 生成副本后，文件从 55,495,144 缩至 41,830,472 字节，ELF 各 LOAD 段大小相同。按副本、原版、原版、副本后再反序，每轮三种缓存条件各 5 个新进程。见[文件驻留页检查方法](#启动与文件页缓存)。每种条件、每个版本各 20 次，共 120 次。

| 到首次可见像素的中位数 | 原版 | 精简副本 |
| --- | ---: | ---: |
| 测试文件冷页，独立空着色器缓存 | 869.32 ms | 890.60 ms |
| 测试文件冷页，复用着色器 | 166.85 ms | 169.58 ms |
| 保留文件及着色器缓存 | 158.35 ms | 149.63 ms |

文件更小，三种条件未呈现一致的启动加速。仅在分发副本中移除符号。检查了归档内的可执行程序与实验副本散列相同，原始构建在打包前后未变。解包后通过格式与错误输入测试、X11 界面回归和 Wayland 剪贴板回读。

## v1.0.0

### 跨版本比较方法

一个显式选择的私有 CI 对照使用 [v0.5.7 的原始归档](docs/builds/v0.5.7-SHA256SUMS.txt)。工作流的只读 Actions 权限用于下载同一仓库的历史产物，仅显式下载步骤接收 GH_TOKEN。运行器与开发机都可以直接向脚本传入保留的外层 ZIP。先与仓库记录的 SHA-256 比对。macOS 再检查临时签名。哈希错误会在解压或执行前停止。

```sh
python3 scripts/compare_native.py --archive ORIGINAL_ACTIONS_ZIP --binary CURRENT_PROGRAM --output target/validation/comparison.json
```

两边都使用 --check-window。在同一台运行器上，对 1920×1080、3840×2160 和 8192×5462 的 JPEG，交替按旧、新、新、旧运行四轮。每版每个尺寸启动 8 个进程。记录应用入口到绘制申请后下一次原生帧回调的耗时，另记启动进程到退出耗时和本进程峰值内存。各尺寸使用同一输入，前后校验散列。两端保留系统文件和驱动缓存，不能将帧回调解释为冷机或显示器扫描输出。v0.5.7 不输出首张纹理尺寸，原样保留这一差异。

旧版对照使用经过校验的固定归档。当前工作流移除了对旧附件 ID 的依赖，持有原包时可用 scripts/compare_native.py 在独立桌面复查。Linux 单文件移除缓存的对照另列，未清空整机缓存。

### 格式及文件完整性

新增 probe.py --formats，将打包程序用于 BMP、TIFF、旋转标记 6 的相机方向 JPEG、渐进 JPEG、多尺寸 ICO、GIF、动画 WebP、APNG 和 AVIF 逐个首帧检查。原有入口还包含 HEIC、PNG 和 SVG。临时测试目录含中文、空格和 #。截断 JPEG 与宽高均为 65535 的 GIF 必须报告图像错误并以失败码返回，不能把闪退作为合格结果。动图的播放、暂停和逐帧检查与首帧检查分开记录。

### 本地验收

- Debian 13 x86_64、Rust 1.101.0、GPUI 0.3.0。格式、三组严格 Clippy、74 项默认测试、58 项无桌面测试、74 项 Release 测试、Release 程序及示例构建、独立交互测试程序和 actionlint 通过。
- 从本地 tar.gz 解包后检查程序版本、SHA-256、所有格式和两个错误样本。X11 的五档 DPI、1∶1 细节、动画、设置读写异常、信息面板、对比与快速切换均通过。连按后与直接打开的图像区域逐像素匹配，1.25 和 2 倍此次分别等待 609、586 ms。单独跟踪 AVIF 打开未观察到 IPv4 或 IPv6 套接字。Weston 剪贴板、X11 与 Wayland 的 GTK Portal 选择、取消和 Thunar 定位、独立交互会话通过。
- 在同一台 Linux 测试机以原始 v0.5.7 归档和本地打包的 v1.0.0 运行了对照脚本，共 48 个新进程。原版大图首帧中位数 401.30 ms，本地候选为 233.70 ms。此项用于验证脚本。两者的构建机不同，正式对照使用来自同一工作流的各版分发包。
- [v0.5.7 私有下载包万图基线](docs/benchmarks/v0.5.7-endurance-actions.json)使用相同的 X11 标题及逐像素编号验证。10000 个输入散列均未改变，窗口包含 980×680 物理像素，单张停留 25 ms。导航中位 20.95 ms，P95 为 27.37 ms，峰值 335.82 MiB，一分钟后 RSS 为 327.66 MiB，空闲 CPU 约占一个逻辑处理器的 0.30%。此项在 v1.0.0 开发期间复测。

### 诊断退出状态回归

[首轮 1.0.0 构建 对应源码](https://github.com/wudi341/LumaView/commit/64d25cfc7b31f318dba6e1a7ef4040ff18e22345)在 macOS 检出失败。有效图像的帧检查通过，损坏 JPEG 也被解码器拒绝，但进程返回 0。GPUI 的 macOS 后端调用 AppKit 的终止方法，可能不会回到 Rust 主函数的返回码分支。修复将完成状态检查加入仅用于临时诊断的退出流程。保留原有的错误检查并增加混合好坏文件的多窗口检查及仅含一个文件的图库检查。修复后在 Linux 解压包上，四个失败样本都以状态 1 且附带预期错误信息退出，正常图片、完整交互测试、两组测试和优化构建测试通过。

### 实际按钮回归

在专用 X11 图形会话中运行 `python3 scripts/verify_toolbar_x11.py --binary target/release/lumaview --fixtures /tmp/lv-life`。该目录须为 measure 按默认参数生成的 24 张 1080p 图像及附属目录。要求 XTEST、980×680 客户区和 1 倍缩放。脚本会移动指针、执行左键点击、进入和退出全屏，仅在隔离桌面使用。它检查上下张、缩放、原始和适应模式、点选缩略图、双图对比、旋转、透明网格、信息面板、全屏、更多菜单、自动隐藏。动画的暂停、单步与恢复都要通过可见像素的颜色变化或保持来确认。已在 Xfwm4 和 Openbox 运行通过。

### 万文件首尾切换与增量更新

```sh
python3 scripts/bench_directory_x11.py --binary target/release/lumaview --cycles 32
```

在隔离的 24 位 X11 桌面使用当前版本的 Release measure 示例。它生成 10000 个真实小 JPEG。脚本仅在临时目录内换入三张可辨识的高分辨率图片。窗口在每次按 End、右方向键循环后都必须有正确的自然排序序号和中心像素。选到第 2 张后连续加入 800 个文件，确认选中项的序号变为 802/10800，移出后回到 2/10000。检查全部原始输入 SHA-256。增量耗时包含测试脚本的文件复制或移动。scan_us 来自当前构建的示例，仅用于记录生成器运行环境。CI 使用 4 轮首尾切换。

最初复测 v0.5.7 时，测试端 Python Xlib 读取长标题间歇报错。先取 40 字节后补取余下字节时，窗口可能已从第 10000 张回到第 1 张，标题从 44 缩至 36 字节，旧偏移超出长度。改为一次 GetProperty 最多读 4096 字节。失败轮次没有产生完整结果，单独记录，不计入延迟统计。改动后 8 次重复测试均通过，独立脚本的 32 轮也通过。此修复仅作用于测量工具。

### 原生窗口万图压力测试

`native-session` 独立测试程序可用临时图库在同一窗口连续显示 10000 张独立编码的 JPEG，并回到首张。仅在隔离桌面运行。成品程序的诊断命令继续限制为 1024 张和 5 分钟。以下命令先构建正常程序及测试图生成器，再将带有回读功能的程序编译到同一目标目录。重新打包前必须执行常规构建。

```sh
cargo build --locked --release --bins --examples
cargo build --locked --release --features native-session --bin lumaview
python3 scripts/bench_gallery_native.py --endurance 10000 --binary target/release/lumaview --output target/validation/endurance.json
```

脚本生成并校验全量文件的 SHA-256。连续向应用分发右方向键，验证自然排序序号、图像尺寸、下一帧回调与提交纹理中的 14 位文件编号、两个明暗校验块。macOS 与 Windows 另在每次打开大图和紧接着的小图时回读实际渲染结果。包括回到首图在内，要求 10001 次纹理检查及 801 次原生回读全部按顺序通过。每约 100 次记录累计 CPU 时间和驻留内存。计时到图像提交后的原生帧回调，回读发生在计时之后。回读带来额外开销，本项用于检查长期趋势和画面正确性，不能替代分发包的性能记录。

仅在本仓库 main 的 Native desktop 手动选择 endurance 或提交消息包含 `[endurance]` 时，macOS 和 Windows 才在打包后另外构建并执行。Linux 的独立 X11 逐图窗口测量不依赖此接口。

### 暂停后继续翻看 8K JPEG

在同一目录连续看 96 张时，停顿容易被其余样本掩盖。用原始 1.0.0 的 Linux 下载包改测连续短操作。2 倍缩放、每次 6 张、共 8 组、每张停留 100 ms、组间停留 1.5 秒，每组前 3 次按键的中位数为 310、141、124 ms，第 4 次为 29 ms。第一组从刚打开的首图开始。其余组的第一张已有小预览，暂停后此前按完整窗口大小再次读取。

```sh
cargo build --release --locked --bins --examples
target/release/examples/measure /tmp/lv-burst96 --large 96
GPUI_X11_SCALE_FACTOR=2 python3 scripts/bench_bursts_x11.py --fixtures /tmp/lv-burst96
GPUI_X11_SCALE_FACTOR=1 python3 scripts/bench_bursts_x11.py --fixtures /tmp/lv-burst96
GPUI_X11_SCALE_FACTOR=2 python3 scripts/bench_bursts_x11.py --fixtures /tmp/lv-burst96 --reverse
GPUI_X11_SCALE_FACTOR=2 python3 scripts/bench_bursts_x11.py --fixtures /tmp/lv-burst96 --groups 6 --dwell .45
```

仅在独立的 24 位 X11 测试桌面运行，需要 XTEST、窗口管理器和 python-xlib。生成器使用新的空路径。每组末图先在独立进程直接打开，禁用预取，保存客户区左上部分的 192×96 参考像素。再用开启预取的进程按键翻图。窗口标题、序号和中心标记均正确时结束每次计时。每组结束时等待同一区域与参考像素完全一致，在下一组开始前再核对一次。CPU 时间包含停顿和预取，初始参考组不计入。峰值取浏览进程的 VmHWM。

#### 本地优化构建对照

[同机样本](docs/benchmarks/v1.0.0-resume-local.json)使用 Debian 13、4 个逻辑处理器、Xvfb 3440×2080、Openbox、Mesa llvmpipe、980×680 逻辑像素。基线为 e20d028，候选仅改变一轮快速浏览后恢复同方向预取的判断。两者均为本地 Release，保留二进制散列。每版按每档全部样本合并，正向快速组按候选、原版、原版、候选的顺序执行。反向各一轮，慢速各四轮。

| 方向、比例、停留 | 每版切换数 | 中位 ms | P95 ms | 合计 CPU 秒 | 峰值 MiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| 向前 1 倍 100 ms | 96 | 28.59 → 22.74 | 111.50 → 95.71 | 21.58 → 21.97 | 225.39 → 230.91 |
| 向前 2 倍 100 ms | 96 | 63.47 → 38.50 | 289.79 → 124.00 | 35.31 → 29.11 | 340.94 → 324.99 |
| 向后 2 倍 100 ms | 48 | 76.20 → 35.95 | 315.38 → 104.88 | 18.74 → 14.22 | 350.10 → 326.93 |
| 向前 2 倍 450 ms | 144 | 42.08 → 43.43 | 98.60 → 114.84 | 45.69 → 44.92 | 365.41 → 344.28 |

2 倍快速正向组去掉每个进程首次出发的 6 次按键，每版余下 84 次来自暂停后的连翻。中位数从 70.15 降到 37.63 ms，P95 从 288.97 降到 79.75 ms。每一组停下后都恢复到与直接打开相同的像素，补图的中位时间从 574 增至 584 ms。1 倍快速组的 CPU 时间和峰值略升。慢速组没有触发快速预览模式，结束时均直接匹配。慢速 P95 上升约 16 ms，最大值从 198 降至 181 ms。保留所有轮次。

#### 自动化回归

- 新增两组状态测试，覆盖短暂停顿、反向、未预载、继续快速翻页及连续两个慢速单步。默认与 Release 各 76 项、无桌面 58 项通过，三种配置的严格 Clippy、格式、Release、actionlint 和 Python 语法检查通过。
- 使用已编译的独立 native-session 程序和 `scripts/native_session.py --large-detail`。另生成 2 张常规 JPEG 和 4 张独立编码的 8K JPEG，关闭循环，打开前方预载。在 GPUI 测试接口设置 2 倍缩放，连续向右到第一个 8K 文件，静置至少 600 ms 再向右，确认下一张的绿色中心和 1024 像素预览。等待其满足窗口清晰度，再按右方向键，确认退出快速模式。需要至少两个可用逻辑处理器和 980 像素宽的默认逻辑视口。
- Debian 13 上的独立窗口测试实际目标为 1960 像素。通过 12 个原文件的 SHA-256 检查。用普通 Release 在独立 Xvfb 和 Openbox 中执行扩展后的 ci-x11.sh，全部通过。实际 2 倍窗口的短操作每组 3 次，两组停下后 620 和 653 ms 时与单独打开时的像素一致。此项使用窗口像素，不依赖应用的内部像素查询。

### 固定两版分发程序复测 4K 启动

f0e4943 的 Windows 4K 组只有 8 对启动样本，出现中位数变慢、均值变化较小的现象。为检验该现象是否能重复，在保留两份外层归档的隔离桌面运行如下命令。仍需 Release 的 measure 示例生成同一张照片。

```sh
python3 scripts/compare_native.py --archive ORIGINAL_057_ZIP --repeat-4k ORIGINAL_F0E4943_ZIP --output target/validation/repeat-4k.json
```

每份归档按仓库记录的 SHA-256 检查，再将程序与 3840×2160 JPEG 的 SHA-256 与首轮报告逐一比较。任何不匹配都在运行程序前报错。固定 v0.5.7 为 A、f0e4943 为 B，按 ABBA、BAAB 各一组交替 16 轮，共 128 个新进程。每版 64 个，启动先后顺序完全均衡。每次读取帧回调时间、进程全程和内存峰值。展示与首轮相同的中位数，并保留其他样本。这里保留系统文件及着色器缓存。

复查需在独立 Windows 测试环境中将原先两份归档分别作为 scripts/compare_native.py 的 --archive 和 --repeat-4k 输入。当前工作流不会自动下载历史附件。

[Linux 同程序复测](docs/benchmarks/v1.0.0-f0e4943-linux-x86_64-repeat4k.json)已完成 128 次。另用错误归档确认两种程序的散列检查都会拒绝解包，原来的三尺寸对照模式也重新运行通过。

[4ad37c6 的三平台工作流 对应源码](https://github.com/wudi341/LumaView/commit/4e3467f1c03f91b238157a81c80a32fcb49db280)通过。另行下载 Windows 验证附件，核对 GitHub SHA-256、两个被测程序和测试图片的散列、全部 128 次的顺序和完成状态。Windows 4K 首图中位数为 207.00 → 209.35 ms，P95 为 265.40 → 251.90 ms。详见[原始记录](docs/benchmarks/v1.0.0-f0e4943-windows-x86_64-repeat4k.json)和[两端对照与解释](docs/validation/1.0.0/f0e4943.md#4k-扩样复测)。下载入口仍指向完成同机对照和两端万图检查的 f0e4943。
