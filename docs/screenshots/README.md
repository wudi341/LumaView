# 原生窗口实测

以下是 v0.5.2 Linux Release 的 GPUI 客户区截图。运行环境为 Debian 13、X11、Xfwm4、Xvfb 和 Mesa llvmpipe。未合成窗口或修改界面内容。

## 首次打开

![首次打开的深色中文窗口](welcome.png)

## 取色和浮动工具栏

![咖啡照片，光标位置的像素和图片信息](viewer.png)

按 I 显示信息，坐标从图像左上角的 0, 0 开始。截图中的 194, 257 对应 RGBA `#2D0600FF`，与源文件取样一致。移动鼠标后工具栏短暂显示。

## 对比与导航

![左右两张图片与下方缩略图条](compare.png)

按 C 固定参考帧，按 T 显示相邻图片，再按对应快捷键关闭。

## 浅色设置

![浅色设置窗口](settings.png)

## 照片来源

截图采用 [scikit-image 0.24.0 的示例数据](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/_fetchers.py)，下载后按[原始登记信息](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/_registry.py)核对 SHA-256。照片不随应用加载。

- [Coffee](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/coffee.png) 摄影 Rachel Michetti，Pikolo Espresso Bar，CC0。
- [Chelsea](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/chelsea.png) 摄影 Stefan van der Walt，CC0。
