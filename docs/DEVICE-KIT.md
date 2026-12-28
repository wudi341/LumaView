# LumaView · 22 images for device testing / 实机验收图库

This kit contains 22 images and four documents. It contains no viewer, installer or script. Extract the ZIP into a new folder. Check the image hashes before and after testing. Verify the viewer separately against its own package checksum. Keep system security protections enabled.

包含 22 张图片与 4 份文档，无查看器、安装器或脚本。将 ZIP 解压到新目录，测试前后各核对一次图片摘要。应用程序另按对应软件包的校验值核对。请保持系统安全保护开启。

Use a copy of `DEVICE-REPORT.md` for each physical machine. Record the exact application build, display scale, input method and observed behavior. Mark untested items explicitly. Remove identifying details from anything you choose to share. The keys below use the default bindings. On macOS use Command instead of Ctrl.

每台设备使用一份 `DEVICE-REPORT.md` 副本。记录实际程序版本、显示缩放、输入方式和现象，未测项明确标注。分享前移除个人信息。以下使用默认键位，macOS 上用 Command 代替 Ctrl。

## 01 · Navigation and comparison / 顺序与对比

Open `图 1 #.png`. Press → twice. Expect the red and blue tiles, the app icon, then the large pattern with a red center. With looping on, the next step returns to 1. Test the reverse direction, thumbnails (T) and a pinned comparison (C). Zoom at the pointer and drag both views. Check spaces, the number sign and Chinese characters in the title.

打开 `图 1 #.png`，按两次 →。依次应为红蓝色块、应用图标、中央带红块的大图，序号为 1、2、10。开启循环时再按一次应回到 1。反向浏览，按 T 看缩略图，按 C 固定对比图。在光标位置缩放并拖动两侧画面，检查标题的中文、空格和井号。

## 02 · Large photos / 大图

Browse the three JPEGs rapidly. The larger two have a band of fine vertical lines just to the right of center. Pause, press 1 for actual size and check those lines. Press 0 to fit. Move the window between displays with different scaling and repeat. Check for a stale image, flicker or a preview that never sharpens.

连续快速切换三张 JPEG。较大的两张在中心偏右处有一段竖向细线。停止后按 1 查看原始尺寸并核对细线，按 0 适应窗口。将窗口移到另一台缩放比例不同的显示器上重复检查，观察是否残留旧图、闪烁或一直模糊。

## 03 · Animation / 动画

Try each GIF, APNG and WebP. The frames cycle through red, green and blue. Pause with P, step forward with N and back with B. Minimize and restore. A manual pause should persist.

逐个打开 GIF、APNG 和 WebP，画面应按红、绿、蓝循环。按 P 暂停，N 前进一帧，B 后退一帧。最小化再恢复，手动暂停应保持。

## 04 · Format handling / 格式

The EXIF JPEG should display as 53 × 79 and the progressive JPEG as 65 × 49. Check the BMP, TIFF and both icon formats. AVIF shows red on the left and blue on the right. The distribution build deliberately skips HEIC when browsing. Drop the HEIC file directly to check the disabled-codec message, then open another image.

自动转向的 JPEG 应显示为 53 × 79，渐进式 JPEG 为 65 × 49。检查 BMP、TIFF 和两种图标格式。AVIF 左边红、右边蓝。分发版浏览目录时会跳过 HEIC。将 HEIC 直接拖入窗口检查未启用提示，再打开正常图片。

## 05 · Color and transparency / 色彩与透明

The Display P3 charts show orange, green, blue and gray. At 1:1, sample the centers of the PNG patches. Expected sRGB values are near (206, 87, 13), (0, 203, 128), (53, 74, 208) and (128, 128, 128). Allow for JPEG compression. Toggle the checkerboard with G. Copy the translucent PNG and inspect the alpha in another native application.

Display P3 色卡依次为橙、绿、蓝、灰。按 1 后取样 PNG 各色块中心，转换至 sRGB 后的读数应接近上方数值。JPEG 允许压缩误差。按 G 切换棋盘格，将半透明 PNG 复制到另一个原生应用中检查透明度。

## 06 · Portraits / 竖拍

The two 24-megapixel pictures contain the same gradient in different formats. EXIF orientation 6 turns the stored 6000 × 4000 raster clockwise. Both should open at 4000 × 6000 with a red rectangle in the upper right and a green one in the lower left. Compare at fit and actual size. Rotate once, flip and reopen. The original orientation must return.

两张 2,400 万像素竖图使用不同格式存放同一渐变图。EXIF 方向 6 将 6000 × 4000 的存储画面顺时针转动 90 度。打开后都应为 4000 × 6000，右上红块、左下绿块。分别在适应窗口和原始尺寸下对比。手动旋转、翻转后重新打开，应恢复原始显示方向。

## Integrity / 文件完整性

Run from the extracted folder containing `SHA256SUMS.txt`. 在解压后包含 `SHA256SUMS.txt` 的目录中运行。

```sh
# macOS
shasum -a 256 -c SHA256SUMS.txt
# Linux
sha256sum -c SHA256SUMS.txt
```

```powershell
# Windows PowerShell
$lines = Get-Content -LiteralPath .\SHA256SUMS.txt -Encoding UTF8
if ($lines.Count -ne 22) { throw "Incomplete image list" }
foreach ($line in $lines) {
    $expected, $name = $line -split '  ', 2
    if ((Get-FileHash -LiteralPath $name -Algorithm SHA256).Hash -ne $expected) {
        throw "Checksum mismatch for $name"
    }
}
Write-Output "Verified 22 images"
```

The project artwork and generated test images are covered by the enclosed MIT license. 项目原创图标与测试图使用随附的 MIT 许可证。
