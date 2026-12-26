# LumaView 架构

目标是本地、只读的桌面看图。图片路径只在应用和操作系统之间传递。Rust Stable + GPUI 0.3.0 负责原生窗口、事件和合成，使用同版本 gpui_platform 的 application() 入口。GPUI 仍处于 1.0 之前，两个包一起锁定和升级。macOS 使用 Metal，Windows 使用 DirectX，Linux 启用 X11 与 Wayland，并依赖可用的 wgpu 图形后端。没有网页前端。

## 设计边界

- 库层专注路径、自然排序、解码限制、视图几何与缓存策略，可单独测试。
- 应用层持有窗口、任务生命周期、交互、菜单和主题。后台返回带身份的结果，只有仍在查看的请求可更新画面。
- 平台层封装打开事件、剪贴板、定位、配置目录与打包差异。
- 原图不写回。显示变换、重采样、动画与缩略图都在内存中进行。

## 设计调研

查看了 [qView 的构建与模块](https://github.com/jurplel/qView/blob/main/CMakeLists.txt)、[快捷键定义](https://github.com/jurplel/qView/blob/main/src/shortcutmanager.cpp)、[图像核心接口](https://github.com/jurplel/qView/blob/main/src/qvimagecore.h) 与 [视图交互](https://github.com/jurplel/qView/blob/main/src/qvgraphicsview.cpp)。其 C++/Qt Widgets 架构分离窗口、图形视图、异步读图与缓存、动作、设置和快捷键。左右切换、Home/End、上下旋转、O 原始大小、Ctrl+0 重置、F/Ctrl+F 镜像与翻转、I 信息、P/N 暂停与下一帧使用频繁的操作都能从键盘到达。打开和缩放等使用 Qt 平台标准绑定。滚轮、触控板和指针锚点值得借鉴。

极简界面留出更多图像空间，也使低频操作难以发现。LumaView 选择按需出现的工具栏、带快捷键的菜单和明确的空状态。区别于 qView 可选在线更新与文件管理操作，初期只处理本地只读查看。用解码字节、代次校验和实际压力测试验证大目录和大图行为，无跨产品性能结论。qView 采用 GPLv3，未引入其代码、图标或其他资源。框架依据 [GPUI 文档](https://docs.rs/gpui/0.3.0/gpui/) 与发布包示例核对。

## 浏览和绘制

`catalog` 只扫描同级普通文件和指向文件的链接，逐批报告计数，数字段按有效长度和字节比较。打开文件会先派发目标解码，后台完成排序后才设置索引。替换扫描任务关闭旧接收端，扫描线程每 512 项检查失效状态。

`geometry` 区分逻辑窗口尺寸、原始像素和 DPI。以光标为不动点缩放，拖动保持至少一小段画面可达。`transform` 将操作合成为矩形的八种对称变换。GPUI 的位图绘制入口使用轴对齐矩形，平移缩放在绘制时改变矩形，旋转翻转在后台从基础帧一次计算，避免从上次显示结果反复重采样。

`viewer/browse` 管理扫描、载入、变换和 GIF 定时器的生命周期。`input` 将键鼠映射到命令。`render` 将可见矩形、帧索引和共享 BGRA 缓冲传给 Window::paint_image。静态图不安排帧时钟。
