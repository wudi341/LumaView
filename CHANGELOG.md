# Changelog · 变更记录

## 1.0.0-beta.2 · In development

- Normalize line endings on the device kit's private SVG copy so Windows and Unix checkouts produce the same input bytes. In X11 window tests, measure keyboard focus recovery separately from close time.
- Stage macOS downloads until the DMG passes verification. Retry the specific temporary-resource error at most three times, keeping checksum, timeout and image-change failures fatal.

- Downsample static TIFF and WebP images before applying EXIF orientation. A rotated or mirrored fit uses the same sample positions as the upright fit and avoids rotating a second source-sized image.
- Check display names before a commit and recognize common encoded forms of email addresses in the repository audit.
- Add startup timing boundaries and an opt-in comparison of the current package and the published beta on the same desktop.
- Save one gallery warmup per build separately and require matching viewports in every timed trial. Check the [22-image device kit](docs/DEVICE-KIT.md) with each packaged viewer.
- Stream large RGB8 TIFFs with bounded strips. Read just the intersecting strips for detail crops. Speed up opaque PNG and TIFF downsampling without changing the integer area weights.
- Fix a false damage warning on valid LZW tiles with a short right edge. Stream bounded RGB8 and RGB16 tiles and multi-strip images, including separate strip planes. Preserve 16-bit samples while shrinking and keep the filtered preview when returning from a detail crop.
- During rapid browsing through small JPEGs, keep the next image first and use the spare preview slot to look up to five positions ahead in either direction. Keep existing decode and memory limits. A failed preload never reserves a later foreground request.
- Report switching times by source resolution. The Linux comparison can exercise both directions and record when the window title and numbered pixels each match.

## 1.0.0-beta.1 · 2026-12-27

[Download the prerelease](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1) · [Verified artifacts and measurements](docs/validation/1.0.0-beta.1/8528d7d/README.md)

- Dismiss open menus on deactivation. Refresh recent names from disk when returning to a viewer. Keep unrelated preferences and newer edits intact.
- Prevent a delayed settings write from restoring paths after another viewer clears history or disables and re-enables it. File watcher reloads no longer add recent entries. Close older instances before upgrading.
- Make Linux archive metadata reproducible for the same payload and tools. Check ownership, permission bits and repeat packaging under two file creation masks.
- Remove zbus 5.19.0 from the Linux build for RUSTSEC-2026-0724. Use zbus 6.9.0 for portal and accessibility traffic. Preserve the structure of AT-SPI cache signals. Test the packaged viewer with a separate accessibility bus on X11 and Wayland.
- Keep the next JPEG ready during long runs of small images. Skip a second speculative decode for a small file while preserving early reads for larger neighbors. Add optional Linux memory counters to the browsing test.
- Choose the preview from the incoming JPEG header. Preserve 1080p detail between 4K files. Read up to two upcoming JPEGs during repeated arrow-key navigation within the cache budget, then restore full fit detail when navigation stops.
- Reuse the buffered header during raster format detection. Avoid a second full read when a large PNG already fits the window exactly.
- Check the source files before and after numbered X11 runs. Validate archived paths, individual platform checks and the matching repository audit before staging downloads.
- Adopt MIT for original code and artwork. Include per-platform third-party notices, Rust library copyright information, the unmodified MPL component and a bilingual quick start.
- Add a portable Windows ZIP. Validate native package versions, prerelease flags and the actual compiled features. Use `--build-info` without starting a window.
- Keep AVIF enabled by default. Move HEIC to the optional `heic` feature for local source builds and keep file associations consistent with the default codecs.
- Add raw Git identity checks, a credential scan, package provenance checks, community policies and bilingual documentation. Separate the start and end of idle memory measurements.
- The historical 1.0.0 label below refers to private builds. A stable release remains on hold pending physical-device acceptance.

## 中文变更

## 1.0.0-beta.2 · 开发中

- 打包验收图库时仅统一临时 SVG 副本的换行，让 Windows 与 Unix 检出的素材字节一致。X11 多窗口测试单独记录键盘焦点恢复时间，与窗口关闭耗时分开。
- macOS 先在临时目录验证 DMG，再输出下载文件。仅对特定的资源暂不可用错误重试，最多三次。校验失败、超时和镜像内容变化仍会中止打包。

- 静态 TIFF 和 WebP 先缩小再校正 EXIF 方向。旋转、镜像后的预览与正向预览采用同一组源图采样位置，省去为旋转生成的第二份全尺寸图像。
- 提交前检查显示名，仓库审计识别常见编码形式的邮箱地址。
- 增加首帧分段计时，可在同一台机器上对比开发包与已发布的 Beta。
- 对照前每版各预热一次图库，单独保留预热数据，所有正式计时仍须视口一致。用各平台成品检查 [22 张实机验收图库](docs/DEVICE-KIT.md)。
- 大型 RGB8 TIFF 可按条带读取，放大时只解码与细节区域相交的条带。加速无透明 RGB 的 PNG 和 TIFF 缩小预览，保留整数面积权重。
- 修正部分合法 LZW TIFF 因右侧图块带有填充而被误判为损坏的问题。支持按需读取 RGB8、RGB16 图块及多条带图像，含分平面条带。缩小时保留 16 位采样精度，退出局部放大后恢复经过滤波的预览。
- 快速连续浏览小幅 JPEG 时优先预取紧邻图片，空闲的预览名额可沿前进或后退方向查看最多五个位置。沿用现有并发解码和内存上限，失效的预取不占用前台请求。
- 按原图分辨率统计切图耗时。Linux 对照测试支持两个方向，可分别记录标题与编号像素匹配的时刻。

## 1.0.0-beta.1 · 首个公开测试版 · 2026-12-27

[下载预发布版](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1) · [成品核验与测量结果](docs/validation/1.0.0-beta.1/8528d7d/README.md)

- 切出窗口时收起菜单，切回后在后台核对最近记录，保留其他偏好和读取期间发生的新修改。
- 修复另一个进程清空或关闭再开启最近记录后，延迟保存可能重新写入旧路径的问题。文件监视器自动刷新不再添加最近记录。升级前请关闭旧进程。
- Linux 归档固定成员顺序、时间、权限与归属，使用相同工具和文件在两种默认权限下重复打包并比较摘要。
- 处理 RUSTSEC-2026-0724，Linux 桌面门户与无障碍服务统一使用 zbus 6.9.0，移除 5.19.0。修正 AT-SPI 缓存通知参数，在 X11、Wayland 的隔离总线上检查分发程序。
- 小图目录中继续预取紧邻的 JPEG，按文件大小减少第二张的提前解码。前方大文件仍可提前准备。连续浏览测试增加可选的 Linux 进程内存分类。
- 按即将显示的 JPEG 尺寸选择预览，避免在两张 4K 照片之间将 1080p 图片先缩小再重读。同向连续浏览时，在预算允许的范围内预取前方至多两张 JPEG。停下后恢复适应窗口的完整细节。
- 识别位图格式时复用缓冲区中的文件头。修正适应窗口尺寸的取整误差，避免已经清晰的 4K PNG 再次完整读取。
- X11 编号图库测试内置原图散列验证。准备下载包前逐项核对归档路径、三端实际执行的测试与同一提交的仓库审计。
- 原创部分采用 MIT。打包同时收录标准库版权、第三方条款、MPL 组件源码和双语指南。缺失声明时停止构建包生成。
- Windows 增加便携 ZIP，macOS 和 Windows 区分数值版本与预发布标识。Linux 移除随包历史测试数据。运行 `--build-info` 查看平台和功能。
- 静态 AVIF 保留在默认构建。HEIC 改为可选的 `heic` 功能，默认版本略过 HEIC 目录项并在直接打开时说明限制。三端系统关联与默认解码能力保持一致。
- 稳定版保留实体设备验收要求。下方 1.0.0 条目记录此前私有测试，不代表公开稳定发布。

## 1.0.0 · 私有日用验收版

- 修复高 DPI 下停止连续翻页、再按同方向键时重复读取大 JPEG 的问题。复用已启动的前方预览，暂停后恢复适应窗口的清晰度。测试覆盖普通单步、反向、继续快速浏览和逐像素对照。
- 从 v0.5.7 开始，窗口创建与首图读取并行。大 JPEG 按物理视口和 EXIF 方向选择预览，支持同向预取、快速切换和停止后的细节补充。
- 暂停浏览会回收旧缓存。批量文件变化保留当前视图，原图被替换时重新检查文件标识。多窗口和多进程共享设置，保留他处关闭历史记录的选择。
- 统一 .jfif、.jpe 的目录识别和系统打开方式。精简 macOS、Linux 的分发副本。扩展已打包程序的格式、方向、异常文件与启动对照测试。
- 修复 macOS 在解码失败后仍可能向调用者返回成功的诊断进程状态。测试覆盖损坏文件、未完成的多窗口检查和无效图库。
- [私有成品验收](docs/validation/1.0.0/f0e4943.md)记录三平台同机对照、启动与内存开销、软件渲染下的可见像素、目录变更和窗口回收。补充 macOS 与 Windows 的独立原生万图测试。
- 仍需[实体设备验收](docs/ACCEPTANCE.md)，系统安全提示、跨屏、高分辨率输入设备和物理 GPU 性能另行记录。

## 0.9.6

- 调整快速翻页与高清补图的计时。切换普通照片时保留上一帧，减少无效绘制。最近记录及窗口移动不会再让其他静止的图片窗口跟着重绘。
- 设置写入失败或随后恢复时刷新提示，测试已覆盖损坏配置、未知键和未能写入的更改。
- 增加双窗口 XDamage 检查、万文件目录扫描及通过成品运行的千张混合分辨率浏览测量。

## 0.9.5

- 优化大窗口中同向连续浏览大 JPEG 的延迟。停下后自动补齐实际显示需要的像素，保留 1∶1 原图局部读取。
- 点击缩略图、切换到对比和文件被替换后，重新判断浏览方向与速度。
- 增加独立进程逐像素对照、重复开关窗口、托管原生窗口的 8K 细线回读与 GPUI 缩放切换回归。三平台 CI 加入无桌面依赖测试。

## 0.9.4

- 在满足图片类型、文件大小、输出和缓存限制时，双核设备也能在快速同向浏览时预取前方两张 JPEG。
- macOS 独立测试驱动使用已打开面板的取消方法，移除合成按键及其直接依赖。
- 加入使用临时 X11 和 Wayland 会话的 XDG Portal 文件选择、取消及 Thunar 精确定位验证脚本。

## 0.9.3

- 缩放比例可用时直接解码合适的首图，随窗口记录比例并兼容旧配置。启动诊断增加首次纹理尺寸。
- 调整配置锁退避，避免其他进程同步较慢时过早放弃。增加持锁半秒的并发回归。
- 快捷键编辑保留焦点导航和 macOS 隐藏、最小化按键。设置窗口也遵循用户定义的关闭、退出与新窗口按键。
- 修复 Windows 目录选择对话框回归脚本。键盘测试发送按下与松开事件，新增 AppKit 面板检查。

## 0.9.2

- 暂停浏览五秒后在后台回收不再常用的解码缓存，保留最近几项，无需重绘。
- 一个窗口的选择器请求不会重复打开。新文件事件到来后，旧对话框的返回不能覆盖新图。
- 新增幻灯片、全屏进退、运行中接收系统文件和 Windows 文件选择框检查。

## 0.9.1

- 渐进和多扫描 JPEG 按组件采样计算系数缓冲占用，限制预取及大位深位图的分配。补充 4:2:0 奇数尺寸、缩小预览与局部像素对照。
- SVG 限制嵌套及展开复杂度，根据合成层和滤镜估算调整渲染尺寸。
- JPEG 和逐行 PNG 复用解码得到的 EXIF 摘要。其他格式在读取拍摄信息时检查文件是否已被替换。
- 加入万图持续浏览测试，按画面编号逐次核实目标，记录线程、文件描述符、内存和静止时的重绘事件。

## 0.9.0

- JPEG 整图预览与局部 1:1 共用按需读取和位置跟踪，避免反复分配与压缩文件等大的缓冲。
- 快速同向浏览大 JPEG 时在资源允许的情况下向前准备两张，前台接手匹配的解码。反向、跳转与预取开关保留取消逻辑。
- 新增专门测量连续切换、进程峰值和空闲开销的本地诊断与托管系统成品检查。详见 [96 张大图比较](TESTING.md#v090)。

## 0.8.1

- 修复另一个进程清空或关闭最近记录后，旧窗口切图可能写回历史路径和过期偏好。设置写入会保留未知的顶层键。
- 对持续切图按批次写入，保留退出时最后一次修改。遇到格式无效或超限设置时保护现有文件。

## 0.8.0

- 修复等长、同修改时间的原子替换可能命中旧缓存的问题。读取期间文件被替换时抛弃该结果，限制重试次数。
- 目录事件过多时仅清除相关目录的缓存。批量导入不再重置未改动图片的缩放、平移与旋转。
- 支持多文件系统打开事件、原生文件多选以及多图拖放。向单个窗口拖入一批图片时复用该窗口打开第一张。
- 增加独立窗口的绘制检查、取消拖放与一次打开三张图片的交互回归。

## 0.7.0

- 修复按键后没有移动鼠标时首个触控板捏合手势失效的问题。
- 增加独立的 GPUI 窗口操作检查、Metal 和 Direct3D 纹理取样，以及实际打包程序的多尺寸 JPEG 启动与内存测量。
- Windows 安装检查增加定向 Win32 方向键和循环浏览验证，限制到已核实进程的窗口。

## 0.6.0

- 首图解码与窗口创建并行。已就绪的图片直接进入首帧，快速打开时不再闪过加载文字。
- 按方向修正后的实际视口选择预览。大 JPEG 和逐行 PNG 在预算内预取，切图时继续执行已开始的同一任务。
- [大图和冷启动对照](TESTING.md#v060)使用独立编码的 12 张 8192×5462 JPEG，并复查反向快速切图后的选中项。

## 0.5.7

- 高 DPI 窗口优先使用足够清晰的预览，避免在 4K 适应窗口时再次解码全图。原始尺寸仍可按视口读取细节。两版 Actions 下载包的[三轮 4K 测量](TESTING.md#4k-高-dpi-对照)中，进程峰值中位数从 550.53 降至 365.82 MiB。
- 缓存识别带滤镜 SVG 的渲染上限，避免放大后反复解码同尺寸位图。
- 新增 Linux 本地文件冷启动分组测量、离线套接字检查、五档缩放下的窗口像素回归和真机验收清单。CI 增加只读挂载 DMG 与 Windows 当前用户安装、启动、关联、卸载检查。
- 补充 seahash 4.1.0 的版权声明、来源与 MIT 条款。

## 0.5.6

- Windows x86_64 MSVC 目标采用静态 C 运行库。打包检查 EXE 导入表，拒绝仍要求另装 Visual C++ 运行库的构建。
- 记录三个平台下载后的二次核对方法、系统库要求和上版实际解压程序的连续导航数据。

## 0.5.5

- 兼容缺少剪贴板数据控制协议的 Wayland 桌面。原生图像写入失败时尝试系统 wl-copy，缺少工具时显示安装提示。
- 复制图片与主解码队列分开等待。重新解码前后核对文件版本，避免误复制被替换的新文件。
- 增加隔离 Weston 的原生 Wayland 路径和透明图片剪贴板测试。

## 0.5.4

- 大尺寸非隔行静态 PNG 支持逐行生成预览、按需读取原始区域。缩小图像按透明度加权，原始区域与预览互斥绘制。
- 8192×5462 RGB PNG 虚拟显示器对照中，切换到原始尺寸后进程峰值内存中位数由 510.85 MiB 降至 143.91 MiB。
- GIF、动画 WebP 与 8 位 APNG 共用播放控制、帧和内存限制。新增跨平台 APNG 打开方式声明与原生窗口回归。
- 打开已移走的路径时保留其自然排序位置，避免跳过第一张可用图片，文件重新出现后自动载入。

## 0.5.3

- JPEG、PNG、WebP、TIFF 和 GIF 读取解码器提供的 RGB 矩阵型 ICC 配置。分块转换到 sRGB，预览、局部高清、取色与复制共用同一处理路径。
- 信息面板提示 ICC 处理结果。加入独立色卡生成器、Little CMS 对照数据和窗口取色回归。
- Windows 图标资源编号改为 GPUI 实际读取的 1，EXE 显示来自 Cargo 的版本信息。打包检查加入图标组、版本和 DPI 清单验证。

## 0.5.2

- 根据 1080p 与高 DPI 4K 连续导航测量，将新配置的默认解码缓存改为 64 MiB，保留原有设置。根据当前帧占用和邻图数量限制预载，在分配前检查预算。
- 欢迎页、错误页与设置支持键盘焦点。快捷菜单支持 Shift+F10、首尾移动和自动滚动。为按钮与开关补充辅助功能名称和状态。
- 增加缓存压力测试、4K 测试集、损坏文件恢复及小窗口键盘回归。CI 校验打包文件后运行包内 Release，并在有 Metal 的 macOS 运行器上测试 Launch Services 文件事件。
- 收录实际中文界面截图和照片出处。

## 0.5.1

- 增加 macOS 原生应用菜单与命令状态同步。损坏的文件可直接重试、跳转或选择其他文件。
- 对比的两栏可分别载入高清区域。左栏的原文件被替换后继续保留固定帧。缓存按像素缓冲实际分配容量计费。
- 隐藏窗口时暂停 GIF、幻灯片和预取，恢复时保留手动暂停意图。
- 新增独立首帧诊断与 X11 窗口回归检查，补充第三方声明与跨平台测试记录。

## 0.5.0

- 加入 macOS 应用与 DMG、Windows 便携程序与 Inno Setup 安装器、Linux 桌面入口与 tar.gz 的构建脚本。
- 从同一 SVG 生成应用图标，补充文件关联、命令行版本检查、第三方许可清单与包校验和。
- 显式启用 GPUI macOS 字体后端，增加运行时编译 Metal 着色器的可选特性。

## 0.4.2

- 按需显示缩略图条。根据窗口宽度限制可见数量和后台解码。
- 支持双图对比，左侧固定参考帧，右侧可以切换、旋转和播放动画。

## 0.4.1

- 读取 HEIC、HEIF、AVIF 静态主图与独立 SVG。按需显示 EXIF 拍摄信息，限制元数据输入和文本长度。
- 加入独立编码的测试样本、SVG 外部资源与透明度回归测试。

## 0.4.0

- 原创线性图标、精简欢迎页、悬浮工具栏、右键菜单、像素信息面板、独立设置窗口和多窗口。
- 系统、浅色、深色主题，中英界面，快捷键编辑和冲突检测，本地最近记录，记忆窗口位置与大小。
- 支持幻灯片、透明背景网格、复制当前图像或路径、文件管理器定位。修复 X11 下跨应用读取图片剪贴板和窗口位置恢复。

## 0.3.0

- 共享字节预算 LRU，按方向预载相邻文件，取消被替换的请求，监听目录增量变化。
- JPEG 支持缩小解码、灰度和方向修正、原始像素区域补充。在同一张 8192×5462 测试图上，局部读取将 1:1 进程峰值从约 562 MiB 降至约 160 MiB。
- 新增独立扫描、解码和 X11 窗口性能测试，保留原始数据和测量边界。

## 0.2.0

- 后台扫描目录，按文件名数字段自然排序。支持拖放、目录选择、循环和首尾跳转，处理本地文件 URL。
- 新增光标锚定缩放、捏合、拖拽、原始大小、适应窗口、旋转、镜像、翻转和基础信息。
- GIF 按帧延时播放，支持暂停和双向逐帧。修复键盘操作后的 X11 外部拖放命中问题。

## 0.1.0

- 建立原生 GPUI 窗口、原创图标、欢迎页、命令行与文件选择入口、拖放接收和全屏。
- 按文件内容识别七种位图格式，限制输入与解码尺寸，应用方向标记，异步显示静态图。GIF 暂时仅显示首帧。
- 记录架构、开发规范和首轮 Linux 图形测试。
