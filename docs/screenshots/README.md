# 原生窗口实测

[English · Beta screenshots](en/README.md)

这些截图来自真实的 GPUI 客户区。使用 [v1.0.0 私有构建 5d8bbb8 对应源码](https://github.com/wudi341/LumaView/commit/e233790425ad6c21e06a60e5e90c895898323ebc) 的 Linux 下载包。核对 ZIP 和内层归档散列后直接运行解压出的程序。运行环境为 Debian 13、X11、Xvfb 和 Mesa llvmpipe。右键菜单在独立 Openbox 会话中截取，其他窗口使用 Xfwm4。未合成窗口或修改界面内容。

## 首次打开

![首次打开的深色中文窗口](welcome.png)

## 取色和浮动工具栏

![咖啡照片，光标位置的像素和图片信息](viewer.png)

按 I 显示信息，坐标从图像左上角的 0, 0 开始。截图中的 194, 256 对应 RGBA `#2F0803FF`，与源文件取样一致。移动鼠标后工具栏短暂显示。

## 对比与导航

![左右两张图片与下方缩略图条](compare.png)

按 C 固定参考帧，按 T 显示相邻图片，再按对应快捷键关闭。

## 文件关联和右键菜单

![中文文件名、右键菜单与像素信息](context-menu.png)

在独立 XDG 测试目录中使用随包桌面入口，通过 Thunar 双击打开改名为 `图 01 #.png` 的 Coffee 副本。初始原始尺寸下，照片区域 600×400 个 RGB 像素逐个与源图一致。此图是在按 0 适应窗口、按 I 显示信息后截取的。图中坐标 12, 10 对应 `#170F09FF`。点击“复制路径”后，另一个进程从 X11 剪贴板读取到了完整原路径。

同一次回归中还通过 Thunar 分别双击了图像方向标记为 6 的 `图 02 #.jfif` 和 `图 03 #.JpE`。三次通过窗口所属进程核对可执行文件，通过独立 X11 客户端比对剪贴板路径，确认源文件散列未变。测试使用独立的临时 HOME 和 XDG 目录。

## 浅色设置

![浅色设置窗口](settings.png)

## 照片来源

截图采用 [scikit-image 0.24.0 的示例数据](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/_fetchers.py)，下载后按[原始登记信息](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/_registry.py)核对 SHA-256。照片不随应用加载。

- [Coffee](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/coffee.png) 摄影 Rachel Michetti，Pikolo Espresso Bar，CC0。
- [Chelsea](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/chelsea.png) 摄影 Stefan van der Walt，CC0。
