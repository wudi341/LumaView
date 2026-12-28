# Architecture · 架构

[English overview](#english-overview) · [中文设计记录](#中文设计记录) · [Distribution](THIRD_PARTY.md)

## English overview

LumaView is a native Rust desktop application. GPUI and gpui_platform 0.3.0 own the windows, platform input and compositing. macOS uses Metal, Windows uses Direct3D and Linux supports X11 and Wayland. A viewer never needs a network service to open an image.

| Area | Responsibility |
| --- | --- |
| `src/main.rs`, `src/platform.rs` | Resolve local arguments and OS open events, launch windows, route file selection, clipboard and desktop integration. CLI metadata exits before graphics initialization. |
| [platform/linux](platform/linux/README.md) | Adapt GPUI 0.3 to ashpd 0.14 and the zbus 6.9 transport. Keep AT-SPI services, window lifecycle and accessibility cache events off the UI thread. |
| `src/viewer.rs`, `src/viewer/` | One viewer state per window. Coordinate selection, foreground loading, prefetch, animation, comparison, file changes, gestures and rendering. |
| `src/catalog.rs`, `src/viewer/watch.rs` | Scan in the background, compare digit runs without integer parsing, follow directory notifications and reconcile the current file. |
| `src/decode.rs`, `src/decode/`, `src/metadata.rs` | Detect real content, enforce input and output limits, convert supported color profiles and apply orientation. Keep a distinction between source size and preview size. |
| `src/cache.rs`, `src/viewer/loader.rs` | Share a byte-limited cache across windows. Bound concurrent work and discard late results. Trim after a five-second pause, without a repeating idle timer. |
| `src/geometry.rs`, `src/region.rs`, `src/transform.rs` | Convert logical points to physical pixels and keep zoom, pan, source regions and transformations consistent. |
| `src/command.rs`, `src/keys.rs`, `src/native_menu.rs` | Keep command identity, localized names and bindings consistent across toolbar, keyboard, native menus and settings. |
| `src/config.rs`, `src/preferences.rs`, `src/settings.rs` | Store local TOML preferences, synchronize windows and merge recent entries under a file lock. |
| `src/diagnostics/`, `scripts/`, `tests/` | Verify pure logic, packaged processes and native rendering separately. The native test harness is excluded from the packaged viewer. |

### Recent files across processes

An open or navigation request carries its start time through directory scanning and decoding. A watcher refresh carries no history request. On success the UI submits a settings delta. The writer coalesces changes, takes a separate lock and reloads the settings before atomic replacement. Clearing or toggling history advances a single local `recent_reset_us` value. Earlier requests, ties and previously queued opt-ins cannot cross that boundary. The on-disk list contains only paths. Individual request times remain in memory. Existing files without the key need no migration.

The boundary assumes the same machine clock. Turning history off or clearing still works if the clock moves back. New entries can be skipped until time advances past the last reset. A viewer predating this change does not enforce the boundary.

When focus leaves a viewer it closes the popup. On return, the same writer queue handles a read after preceding edits. Recent names are unavailable until the read completes. The reply updates history only if its snapshot is still current. Other settings stay local. The first activation uses the snapshot from startup. No additional watcher or periodic poll is needed. An inactive process may retain an old list in memory until reactivation, a successful merge or exit.

If an immediate shortcut selects a recent row while the read is pending, the popup retains only its index. It can open once the unchanged list is confirmed. A changed list, failed read, dismissal or new selection cancels that action. A clear is never deferred.

### From a path to a frame

1. Start reading the requested file before waiting for the directory listing. Natural sorting and file notifications should not delay the first picture.
2. Pick a preview for the physical viewport. Reuse the current photo and nearby cached results when their file versions and requested detail match. Rapid JPEG navigation can temporarily favor a smaller preview.
3. Validate sizes and memory limits before allocation. The loader coordinates expensive work off the UI thread. Window lifetime and request identity protect a newer selection from a late completion.
4. Render a BGRA frame through GPUI. At higher zoom, request sharper detail where available. Keep view transforms separate from source bytes and from EXIF orientation.
5. Release superseded work, trim older cache entries during idle periods and stop drawing when the view is unchanged. The cache limit does not include all active images, GPU allocations, decoders, allocator overhead or OS buffers.

On machines with at least two logical CPUs, repeated steps in the same direction can start the next JPEG immediately. In fit browsing, if the current photo and both upcoming paths are JPEGs, the viewer can use both slots in that direction. This requires a cache of at least 64 MiB, two available shares after accounting for the current photo and a current allocation of at most 12 MiB. The extra worker only accepts sequential YCbCr JPEGs with bounded output. It skips a busy slot. The viewer can promote a running preload, check the file again and reuse its pixels. At the last non-wrapping step it can keep the remaining preview.

If the current JPEG is at most 1,024 pixels on its long edge, the regular job still targets the immediate neighbor. The second job can inspect positions two through five in the same direction. It stops at a different extension, an end with wrapping off, or the starting photo. It checks metadata off the UI thread and picks at most one file over 256 KiB and at most 32 MiB. These compressed sizes only guide scheduling. The incoming header and pixel budget determine the decode size.

The second job reports the path it actually started, or the last path it skipped. The next step can keep that job or skip overlapping probes. A skipped or failed probe never suppresses the immediate neighbor or a user selection. A promoted preview must match the requested file. The foreground checks its file stamp and required dimensions before reusing pixels. This search adds no decoder, independent image cache or periodic timer.

Rapid navigation marks a JPEG request as eligible for a temporary preview. The decoder reads the incoming header and resolves EXIF orientation. Only photos with a long edge above 3,072 pixels can get a smaller IDCT step. Cache lookup uses the same target. The preload budget applies to both the projected dimensions and the actual decoded buffer. A 1080p photo between two 4K images retains its normal fit. After 350 ms without another step the viewer requests any missing fit detail. Direct opens, comparison and actual-size starting views keep their usual resolution.

For standard raster format detection the reader borrows the first 16 bytes already in the file buffer. This avoids discarding an initial 64 KiB read on a seek back to the file start. A short buffer falls back to the image library's multi-read detection. The chosen decoder still validates the file.

For static images handled by the general raster decoder, compute the fit against the oriented dimensions but downsample in source coordinates. The longest edge stays the same when the axes swap. Apply EXIF to the smaller image, keeping its original oriented dimensions for zoom and metadata. High-depth pixels use the existing eight-bit display conversion before rotation. A full-resolution decode can still require a complete source buffer. JPEG, noninterlaced static PNG and a subset of TIFF use streaming decoders.

The [TIFF reader](src/decode/tiff_strips.rs) accepts unsigned RGB8 and RGB16 in classic TIFF. It checks the first image’s color model, plane count, row stride and chunk layout. Packed tiles can use this path at any image size, including a partial tile on the right. Packed and separate-plane strips qualify above 3,072 pixels on the long edge. A single 16-bit strip, separate-plane tiles and unsupported layouts use the general decoder. Supported compression includes LZW, PackBits, Deflate and uncompressed data. Speculative TIFF input is still capped at 32 MiB. The projected output must fit its budget before allocating a band.

For a preview, reuse a strip or a horizontal band of tiles. Decoded chunks are limited to 4 MiB each and the assembled band to 16 MiB. For a short right edge, decode with the full stored stride into a separate bounded chunk and copy only valid pixels. Reading a valid LZW tile one short row at a time could otherwise report an early end of stream. A detail request maps the crop back through EXIF and the user transform, skips unrelated bands and reads only intersecting tile columns. PNG still inflates preceding scanlines. The [integer area filter](src/decode/scanlines.rs) keeps all 16 bits of each TIFF color sample until the final division into the viewer’s 8-bit range. ICC conversion precedes orientation.

Fit calculations pass through logical display units. When computing a physical texture target, account for floating-point error at integer boundaries. A target of 980.00006 pixels derived from a 980-pixel viewport must not cause another 4K PNG decode. Genuine partial-pixel coverage still rounds up.

The default desktop build handles AVIF. HEVC is optional for local builds. The packaging scripts inspect the compiled feature report, licenses and native resources. See [testing](TESTING.md) for what the measurements establish.

## 中文设计记录

目标是本地、只读的桌面看图。图片路径只在应用和操作系统之间传递。Rust Stable + GPUI 0.3.0 负责原生窗口、事件和合成，使用同版本 gpui_platform 的 application() 入口。GPUI 仍处于 1.0 之前，两个包一起锁定和升级。macOS 使用 Metal，Windows 使用 DirectX，Linux 启用 X11 与 Wayland，并依赖可用的 wgpu 图形后端。没有网页前端。

## 设计边界

- 库层专注路径、自然排序、解码限制、视图几何与缓存策略，可单独测试。
- 应用层持有窗口、任务生命周期、交互、菜单和主题。后台返回带身份的结果，只有仍在查看的请求可更新画面。
- 平台层封装打开事件、剪贴板、定位、配置目录与打包差异。
- [Linux 桌面适配](platform/linux/README.md)将 GPUI 的门户请求交给 ashpd 0.14。无障碍树仍由 AccessKit 维护，接口注册、事件转发和消息处理在独立线程执行。两条链共用同一版本的 zbus，不影响 macOS 和 Windows 的默认依赖。
- 原图不写回。显示变换、重采样、动画与缩略图都在内存中进行。

## 设计调研

查看了 [qView 的构建与模块](https://github.com/jurplel/qView/blob/main/CMakeLists.txt)、[快捷键定义](https://github.com/jurplel/qView/blob/main/src/shortcutmanager.cpp)、[图像核心接口](https://github.com/jurplel/qView/blob/main/src/qvimagecore.h) 与 [视图交互](https://github.com/jurplel/qView/blob/main/src/qvgraphicsview.cpp)。其 C++/Qt Widgets 架构分离窗口、图形视图、异步读图与缓存、动作、设置和快捷键。左右切换、Home/End、上下旋转、O 原始大小、Ctrl+0 重置、F/Ctrl+F 镜像与翻转、I 信息、P/N 暂停与下一帧使用频繁的操作都能从键盘到达。打开和缩放等使用 Qt 平台标准绑定。滚轮、触控板和指针锚点值得借鉴。

极简界面留出更多图像空间，也使低频操作难以发现。LumaView 选择按需出现的工具栏、带快捷键的菜单和明确的空状态。区别于 qView 可选在线更新与文件管理操作，初期只处理本地只读查看。用解码字节、代次校验和实际压力测试验证大目录和大图行为，无跨产品性能结论。qView 采用 GPLv3，未引入其代码、图标或其他资源。框架依据 [GPUI 文档](https://docs.rs/gpui/0.3.0/gpui/) 与发布包示例核对。

## 浏览和绘制

`catalog` 只扫描同级普通文件和指向文件的链接，逐批报告计数，数字段按有效长度和字节比较。打开文件会先派发目标解码，后台完成排序后才设置索引。明确指定的路径若已不存在，保存它应处的插入位置，保持实际文件计数。前后导航从插入位置继续。替换扫描任务关闭旧接收端，扫描线程每 512 项检查失效状态。

`geometry` 区分逻辑窗口尺寸、原始像素和 DPI。以光标为不动点缩放，拖动保持至少一小段画面可达。`transform` 将操作合成为矩形的八种对称变换。GPUI 的位图绘制入口使用轴对齐矩形，平移缩放在绘制时改变矩形，旋转翻转在后台从基础帧一次计算，避免从上次显示结果反复重采样。

`viewer/browse` 管理扫描、载入、变换和动画定时器的生命周期。`input` 将键鼠映射到命令。`render` 将可见矩形、帧索引和共享 BGRA 缓冲传给 Window::paint_image。静态图不安排帧时钟。

## 任务与内存

检测常规位图格式时直接借用缓冲区头部的 16 字节，避免回到文件开头时丢弃已经读取的 64 KiB。若可用的头部太短，则使用 image 原有的多次读取逻辑。最终由对应解码器验证内容。

应用的解码缓存和 GPUI 的窗口图集是独立的。GPUI 0.3.0 的 [WindowImageAtlasCache](https://docs.rs/gpui/0.3.0/src/gpui/window.rs.html#1228-1401) 对每个窗口设有 64 MiB 的非活动图集预算。应用在退出当前画面时请求 `drop_image`，若上一帧或下一帧仍要用这个条目，GPUI 先给它标记，等它不再参与绘制时再移除。图集可以共享底层纹理，移除条目也不保证系统立刻归还同等大小的驻留内存。应用设置只改变下面的解码预算。

- 单个进程共享最近使用的解码缓冲。按路径检索，核对文件长度、修改时间、文件标识和所需清晰度。Unix 核对设备号、inode 与状态变化时间，Windows 在可用时核对卷号、文件索引及创建时间。等候解码锁后重新读取标识，在解码完成时再核对。不稳定的前台读取最多重试一次，预取不重试。所有帧的 BGRA 缓冲分配容量和缓存的元数据字段分配容量计入预算，至多 96 项。新配置默认 64 MiB，可在设置中调整。窗口正显示的图像、图形驱动、图集和编解码器临时内存另计。窗口切图释放旧图集引用。
- 共享异步互斥量串行化常规解码和变换。缓存命中绕过该等待。常规文件选图 65 ms 后按浏览方向预取至多两项。可局部读取且压缩大小至少 4 MiB 的图片等待 18 ms。导航只接手已经启动的预取，不等待预取延时。若其尚未完成则等待该任务后复查缓存。快速同向浏览保留另一张仍相关的预取，跨项跳转和反向时取消无关工作。前台获取解码锁后复查文件版本与缓存。先从预算扣除当前图像所占的像素容量，再按该容量估计能容纳的邻图数量。预取分配受剩余空间和半个缓存上限约束，另设压缩输入、源尺寸与帧上限。超限仅跳过预取，主动打开仍按正常解码上限检查。替换任务会取消回调，并发出取消标志。JPEG 在解码过程中轮询，大 PNG 逐行检查，动画逐帧检查，其他格式在耗时步骤之间检查。静态图空闲时没有主动刷新定时器。
- 窗口共享一个延迟回收任务。成功载入或整图升级时推后五秒，连续操作不会为每张图重建定时器。到期后在后台按 LRU 顺序回收至配置容量的四分之一或最近四项，先到为止，不改变下次可用的硬上限。当前图像仍由各窗口持有。回收不发起界面刷新，空闲后不再定时轮询。
- 快速同向浏览普通 JPEG 时，按键可能反复取消尚未到期的 65 ms 定时器。若至少有两个可用逻辑处理器，且下一项为 JPEG 路径，就可以立即预取第一项。平时预取前后邻图，在连续 JPEG 序列中可以将两个名额都用于前进方向。末尾不循环时保留仍可接手的最后一张预览。
- 当前 JPEG 长边不超过 1024 像素时，紧邻图片保留优先权。第二个任务可以沿浏览方向检查第 2 至第 5 个位置。遇到非 JPEG 扩展名、不循环的目录边界或当前图片即停止。后台按顺序检查文件属性，最多挑一张大于 256 KiB 且不超过 32 MiB 的图片。压缩大小只用于调度，解码尺寸仍由目标图片的文件头和像素预算决定。
- 第二个任务记录实际开始读取的路径，或最后跳过的路径。继续同向浏览可以沿用任务，或省去重叠范围的重复检查。跳过和失败的记录都不会阻止预取紧邻图片，也不限制主动打开。前台只接手与所选路径一致的任务，复用像素前核对文件标识和所需分辨率。没有增加并行解码数量、独立图片缓存或定时轮询。
- viewer/preload 单独管理调度。同向切换间隔小于 350 ms 时，若当前图为 JPEG、前方两个文件均为 JPEG 路径、有至少 2 个可用逻辑处理器、缓存上限至少 64 MiB、当前图占用至多 12 MiB 且仍有两张的预算，适应窗口浏览可向前预取两张。全进程共用一个额外的非阻塞预览名额，忙时跳过。仅允许压缩输入不超过 32 MiB、无需整图系数的顺序 YCbCr JPEG，实际 IDCT 输出至多 12 MiB 且不超过本次分配。其余解码通过常规互斥量，预取失败时用户主动查看走正常解码。
- 首图在调用 GPUI 创建窗口之前派发。新窗口先根据计划的逻辑尺寸估算视口。macOS 用现有 AppKit 依赖读目标 NSScreen 的比例。X11 优先使用明确指定的 GPUI 缩放值。无直接信息时，恢复窗口可参考上次记录的比例，首次默认一倍。窗口创建后按实际 DPI 补充细节。就绪任务在首帧直接消费，不等待尚未完成的解码。慢文件在 150 ms 后显示提示。后续按物理视口及 EXIF 方向缩小到适应尺寸。JPEG 复用 image 的 zune-jpeg 后端，按原生 IDCT 比例缩小。预览和局部解码都通过 64 KiB 文件缓冲读取。JPEG 适配器记录逻辑位置，用缓冲内的相对移动处理解码器回看，避免逐段向操作系统查询位置和反复丢弃已读数据。渐进和分扫描 JPEG 可能需要整图系数。对必须保留系数的文件，读取采样因子并按 MCU 边界补齐，每个 8×8 块计 128 字节系数与 8 字节掩码。系数加本次输出缓冲或局部图不得超过 384 MiB，投机读取限制为 128 MiB。只有解码器明确不缓冲整图系数的顺序 JPEG 、支持逐行缩小的 PNG 与受限条带 TIFF 能在预载时沿用前台尺寸上限，预载仍检查实际输出像素、帧数和压缩文件上限。普通压缩输入预取限 32 MiB，逐行 PNG 为 128 MiB。
- 最长边超过 3072 的非隔行静态 PNG 使用 png 0.18.1 逐行读取。调色板和低位深样本先展开，16 位样本使用双字节舍入。缩小预览按源像素覆盖面积和透明度加权，保留输入行、两行加权累积量与输出图。隔行和动画 PNG 交回 image 的常规解码器。
- [TIFF 读取](src/decode/tiff_strips.rs)先检查首幅图像的颜色模型、采样精度、平面数、行跨度及块布局。支持经典 TIFF 的无符号 RGB8、RGB16，压缩可用 LZW、PackBits、Deflate，也可无压缩。紧密排列的分块图像不设最小尺寸。长边超过 3072 的条带图可按交错或独立通道读取。单条带 16 位、分平面图块及其他不符合条件的布局仍走通用解码。预载 TIFF 输入仍限 32 MiB，分配前检查目标像素开销。
- 预览复用一个条带或一整行图块。单块解码后不超过 4 MiB，拼接后的行带最多 16 MiB。最右侧不足一块时，额外按完整存储行宽解压该块，只复制有效像素，避免合法的 LZW 数据被误报为提前结束。局部细节只读取与源图裁剪区相交的条带或图块。PNG 则需还原前面的行。共用的[整数面积滤波](src/decode/scanlines.rs)保留 TIFF 的 16 位颜色精度，到输出时才舍入到 8 位。转换 ICC 后再应用文件方向和用户变换。
- 大 JPEG、上述 PNG 和支持局部读取的 TIFF 仅在至少 50% 缩放、预览小于目标物理像素且裁剪足够小时，读取视口与 160 像素边缘。裁剪范围包含整张图时按普通升级处理并替换原预览，避免同时保留覆盖全图的细节缓冲。先反向映射用户操作和 EXIF 方向，按扫描行跳过前部数据。只有新区域包含完整视口时才代替预览，避免反复叠加透明度。取色和渲染共用此判断。
- 文件限 256 MiB，解码检查最长边 65,535 和按 4 字节估算的 384 MiB 源像素。普通输出最长边 8192、约 128 MiB，不满足局部读取条件的大图可能显示降采样版本。GIF、动画 WebP、8 位 APNG 限 2000 帧与 128 MiB，按解码器交付的整帧画布计费。16 位 APNG 使用静态默认图。预载限制更低。image 提供的临时分配限制属于尽力而为。
- notify 监听一层目录，110 ms 合并变更，按路径二分插入和删除。大批量变更或通知溢出使当前目录的缓存失效并触发后台重扫。选中路径、文件标识与已显示图一致且没有选中项事件时，保持视口和动画位置。未提供监视支持时可用 F5 重新打开。

## 窗口与设置

系统文件 URL 按批次进入有界队列，每次接收至多 16 个本地路径。一个窗口同时只保留一个选择器请求，其他来源的打开动作会使旧对话框的返回失效。文件对话框和拖放复用第一扇窗口，同批其他文件各自独立。创建窗口为异步操作，预先分配批内序号，首窗可恢复历史位置，后续窗口按显示区留白错开。显式诊断模式用窗口 ID 去重，每一扇窗口都要在绘制后进入下一帧才能通过。

命令表提供双语名称和默认映射，按钮、菜单与快捷键走同一分发器。macOS 由 native_menu 将当前焦点窗口的命令状态映射到 AppKit 菜单。隐藏窗口会暂停动画、幻灯片、缩略图、高清补充与预取，恢复时保留手动暂停的状态。GPUI 的焦点顺序与滚动位置联动，按钮和菜单项通过 AccessKit 提供名称和状态。设置是 GPUI 全局状态，窗口订阅变化。每个进程有一个配置写入线程，220 ms 合并连续变更，持续操作时约每两秒写入并在退出时冲刷队列。写入时对同目录的 settings.lock 获取系统文件锁，竞争时按 4 到 64 ms 的间隔退避，等待上限约三秒。锁文件保留，锁在句柄关闭时释放。读取磁盘上的最新 TOML，只应用本进程更改的选项、快捷键和新打开路径。若其他进程关闭了历史记录，切图和移动窗口不会重新启用。写入临时文件并同步后原子替换，保持未知顶层键，不保留 TOML 注释。配置上限为 256 KiB，读取、合并或写入失败时保留原文件。合并结果仅在前台没有更新操作时回送。其他进程的更改在下一次本地保存或重开时生效。

`platform` 隔离 X11 的 EWMH 客户区位置恢复、系统对话框后备与剪贴板。图片复制在后台完成，使用 arboard 持有原生图片剪贴板所有权。Wayland 写入失败后可通过系统 wl-copy 的标准输入发送 PNG，不创建临时图像。剪贴板写入有独立的串行限制，等待系统时不持有解码锁。若重新读取时文件版本已经改变，则复制已显示的缓冲并在降采样时提示。路径走 GPUI 文本剪贴板。原图始终以只读方式打开。显示器变化时裁剪还原边界，Wayland 由合成器决定位置。

### 多进程最近记录

用户打开或切换图片时记录请求时刻，随目录扫描和解码结果传递。文件监视器刷新不产生历史请求。解码成功后由设置线程合并增量、持有独立文件锁、重读配置并原子替换。清空或切换开关时只更新本机的 `recent_reset_us`。早于或等于边界的路径和旧的开启请求会被过滤。文件列表只保存路径，各次请求的时刻只在内存中使用。旧配置无需迁移。

进程共用本机时钟。系统时间回拨后仍能清空或关闭，但时间超过上次重置前，新的路径可能不会被记录。旧版本无法识别这一边界。

窗口失去焦点时收起弹出菜单。再次激活后，在原有写入队列中排入只读请求，先处理此前的修改。读取完成前不显示最近文件名。返回的快照仍与界面对应时才更新记录和历史开关，其他本地设置不受影响。首轮激活使用启动时的配置，不增加监视线程或周期轮询。非活动进程在重新激活、成功合并配置或退出前仍可能持有旧列表的内存副本。

等待核对时，快速键盘选图只在弹出菜单中暂存序号。确认列表未变后才打开。列表改变、读取失败、菜单关闭或重新选择均会取消该动作。清空操作不延迟执行。

### 减少重复绘制

窗口标题随选择同步更新，独立的 macOS 菜单也能在解码期间更新。只有纯图片画布且旧帧可继续显示时，切图才跳过旧图的主动重绘。菜单关闭、拖动结束、可见工具栏、错误、对比、缩略图和信息面板保留即时界面刷新。成功和失败的解码结果都由加载流程发起一次刷新。

每个窗口保存上次收到的共享设置快照，收到变更时只检查会影响该窗口内容的字段。最近记录的具体顺序只影响打开的菜单。欢迎页和设置只在列表从空变为非空或反过来时更新相应入口。后台写入线程通过异步通道报告保存结果。状态变化时更新警告。写入失败保留待保存的更改，后续编辑会重试。

### 快速浏览时的分辨率

静态 WebP、未走分块或条带解码的 TIFF 等采用通用位图路径。按校正方向后的尺寸计算适应窗口的长边，再在源图坐标中缩小，最后对预览应用 EXIF 方向。交换宽高不改变长边。缩放和信息面板沿用校正后的原图尺寸。高位深图像在旋转前转换为既有的 8 位显示格式。解码器仍可能需要整幅源图缓冲，JPEG、逐行 PNG 与支持局部读取的 TIFF 可流式读取。

适应窗口时，逻辑尺寸与物理尺寸的浮点换算可能让整数边界略微偏大。计算纹理目标时按运算精度消除这一误差，避免重复解码。确实存在的部分像素仍向上取整。

连续同向操作时，先标记 JPEG 路径，再由解码器确认文件内容、目标图尺寸与 EXIF 方向。只有目标 JPEG 最长边超过 3072 像素时才允许缩小临时预览。上一张照片的分辨率不影响这个决定。常规适应窗口目标最长边超过 1024 时，临时上限取该目标的一半且至少 1024，再按比例和安全限制缩小。预取、缓存命中与前台解码沿用同一目标。保留原图尺寸，像素和变换坐标不变。从预览就绪起预留 350 ms 的连续浏览间隔，过后才提交匹配物理视口的升级请求。后续窗口大小变化仍有至少 125 ms 的等待，以合并多次调整。期间导航会取消它，进入 1∶1 则改为读取原始像素。双图对比、原始尺寸起始设置、缩略图选图和文件替换均不使用这种临时预览。

连续翻页后停下，已预取的下一张仍可能留在缓存中。再次沿原方向按键且对应的前方预取已经启动时，允许这一步接手之前的小预览。前台按当前文件标识和像素需求重新检查缓存，未命中时正常解码。若下一次仍是慢速单步就退出这一模式，快速连续按键会重新进入。反向操作和不相邻跳转都会结束之前的序列。没有新增缓存项上限、预取工作线程或空闲轮询。详见[暂停与继续浏览实测](TESTING.md#暂停后继续翻看-8k-jpeg)。

## 构建边界

目录扫描及预取直接比较扩展名，支持 JPG、JPEG、JFIF、JPE 的大小写变体。扩展名只用于发现和调度，解码器仍通过内容识别文件。Windows 注册当前用户的打开方式。macOS 声明备用查看器角色。Linux 以 MIME 类型标识支持的图像。

`.cargo/config.toml` 只设置 x86_64-pc-windows-msvc 的 crt-static 目标特性。Windows 打包使用 Visual Studio 自带的 dumpbin 核对最终程序导入表。macOS 由 lipo、codesign 和 hdiutil 检查架构、临时签名和镜像。Linux 桌面入口由 desktop-file-validate 检查。工作流仅在 main 的非 PR 运行中保存通过测试的构建包。打包前读取成品的 --build-info，核对版本、运行平台、编译选项和随包许可。

## 扩展格式

默认只启用 AVIF，HEIC 解码器由 heic 特性单独控制。默认目录扫描不列出 .heic 和 .heif，直接打开 HEIC 时明确提示版本限制。HEIF 容器按 ftyp 检测，通过 heifer 1.11.0 的只解码功能读取静态主图。预览接口显式传入像素和内存上限，限制为一个工作线程。HEIF 容器自身的裁剪、旋转与反射由解码器应用。SVG 复用 GPUI 依赖的 resvg 0.49.0，按显示尺寸重绘，限制 4 MiB 和 64,000 个 XML 节点，禁用外部引用与 DTD。解码结果携带缩放方式。含滤镜的 SVG 最长边限制为 2048 像素，其他 SVG 为 4096。检查 XML 与展开后的嵌套深度、遍历节点数，将同时存在的隔离层、蒙版与滤镜中间结果纳入 128 MiB 的像素开销估算。复杂文档按此进一步下调最长边。该估算不包括字体、路径和渲染库的全部临时分配。缓存按文档自身上限判断是否需要重绘。JPEG 和逐行 PNG 从同次解码的 EXIF 块提取有限的展示字段，不在缓存里保留完整的 EXIF。其他容器由信息面板按需读取最多 8 MiB 前缀，前后检查文件版本。JPEG 的方向读取和变换独立于信息面板。

## 色彩处理

普通位图和 JPEG 的预览、整图、局部读取都使用 `decode/color`。复用 image 的依赖 moxcms 0.8.2 将 RGB 矩阵和色调曲线型 ICC 配置转换为 8 位 sRGB，再以非预乘 BGRA 形式交给 GPUI。只分配最多 64 KiB 转换暂存，逐块检查取消标志，单独保留原 alpha。ICC 解析限制为 1 MiB、128 个标签、512 KiB 颜色查找表和 8192 项色调曲线。无配置时按默认 RGB 处理，无法转换时保留解码值。HEIF 系列预览已经请求 sRGB，避免重复转换。应用没有显示器配置管理、校准或 HDR 输出。

## 缩略图与对比

缩略图条按窗口宽度保留至多 13 项。后台从选中项向两侧加载，优先复用已有帧，离开范围后释放图集。首帧缩略图不写入动画缓存。对比模式固定左侧的已解码帧和显示变换，左侧不会跟随文件变化。右侧保留目录导航和编辑视图操作。两侧共享缩放模式和逻辑平移量，分别计算适应比例与裁剪矩形。右侧先提交高清任务，两栏在共享的解码限制下按需补充细节。左图重新解码前后确认文件长度和修改时间，避免被常规的原地替换影响。若文件系统未记录时间变化且大小不变，这种检测存在局限。

## 云端原生验证

显式诊断在成功条件满足后才标记完成。AppKit 通过 NSApplication terminate: 终止进程时，可能不会再执行 Rust 主函数中事件循环之后的退出状态分支。使用临时配置的诊断程序会在 GPUI 关闭窗口后的退出回调中再次核对完成标记，未完成时返回状态 1。普通查看器没有此钩子，仍会保存设置并允许从错误页面继续选图。

正式程序保留无历史记录的单图 `--check-window` 诊断，采集图像绘制申请之后的帧回调。外部测试脚本直接启动刚打包的 Release，记录新进程启动、退出与峰值工作集。托管系统保留自己的文件和驱动缓存。

连续浏览的 `--check-gallery` 模式使用临时设置。它只确认已经加载且绘制成功的当前索引，收到下一次原生帧回调后才允许前进。正式包限制 1024 张和 5 分钟。独立测试构建可另外启用[万图压力测试](TESTING.md#原生窗口万图压力测试)，在每张纹理中核对编号，并抽取大图和紧随其后的下一张小图做平台回读。源文件散列、目录索引、提交纹理和原生渲染结果分别核对。

`native-session` 是单独编译的测试特性。它为 GPUI 开启 test-support，在原生后端创建真实窗口，按正常路径载入临时目录，经过窗口事件分发器和应用命令表处理键鼠及手势。录入测试的图片全是仓库中独立编码的文件。macOS 通过 Metal 在离屏纹理上重绘当前窗口场景，Windows 从 Direct3D 11 渲染目标复制可读纹理。检查旋转前后色块的位置，并用系统剪贴板回读变换结果。读取的是应用自己的绘制结果，不截取系统桌面，无需屏幕录制权限。测试入口、回读功能及专属依赖不进入正式安装包。核心库和交付的二进制入口均设置 forbid(unsafe_code)。仅在独立 macOS 测试驱动中调用一次 AppKit 的 cancel:，接收者是本进程主线程在用的 NSOpenPanel，按 AppKit 的编程接口传入 nil。objc2 将接收无类型发送者的调用标为不安全，因此只对该语句明确允许。Linux 使用 XTEST 和 X11 实际客户区采样，Wayland 用独立合成器与外部剪贴板客户端。
