# 原生窗口实测

这些截图来自真实的 GPUI 客户区。右键菜单使用 v0.5.7 的 Linux Actions 下载包，其余为 v0.5.2 Linux Release。运行环境为 Debian 13、X11、Xfwm4、Xvfb 和 Mesa llvmpipe。未合成窗口或修改界面内容。

## 首次打开

![首次打开的深色中文窗口](welcome.png)

## 取色和浮动工具栏

![咖啡照片，光标位置的像素和图片信息](viewer.png)

按 I 显示信息，坐标从图像左上角的 0, 0 开始。截图中的 194, 257 对应 RGBA `#2D0600FF`，与源文件取样一致。移动鼠标后工具栏短暂显示。

## 对比与导航

![左右两张图片与下方缩略图条](compare.png)

按 C 固定参考帧，按 T 显示相邻图片，再按对应快捷键关闭。

## 文件关联和右键菜单

![中文文件名、右键菜单与像素信息](context-menu.png)

在独立 XDG 测试目录中使用随包桌面入口，通过 Thunar 双击打开改名为 `图 01 #.png` 的 Coffee 副本。初始原始尺寸下，照片区域 600×400 个 RGB 像素逐个与源图一致。此图是在按 0 适应窗口、按 I 显示信息后截取的。图中坐标 12, 10 对应 `#170F09FF`。点击“复制路径”后，另一个进程从 X11 剪贴板读取到了完整原路径。

## 浅色设置

![浅色设置窗口](settings.png)

## 照片来源

截图采用 [scikit-image 0.24.0 的示例数据](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/_fetchers.py)，下载后按[原始登记信息](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/_registry.py)核对 SHA-256。照片不随应用加载。

- [Coffee](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/coffee.png) 摄影 Rachel Michetti，Pikolo Espresso Bar，CC0。
- [Chelsea](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/chelsea.png) 摄影 Stefan van der Walt，CC0。
