# LumaView · 1.0.0-beta.1 · Device kit / 实机验收图库

This optional ZIP contains no program. Extract it to a new folder. Check the application download against the five-file application manifest separately. Never turn off platform protections. Open the image folders in LumaView and record your own observations in a **copy** of DEVICE-REPORT.md. Empty fields indicate pending work.

该 ZIP 不含程序。解压到新目录，另行核对应用程序下载文件的 SHA-256。请勿关闭系统安全保护。用 LumaView 打开下列图片目录，在 DEVICE-REPORT.md 的**副本**中记录实际情况。留空代表未测。

## 01 · Navigation / 顺序与对比

Open `图 1 #.png`. The right arrow should go from Coffee to Chelsea to the app icon (1, 2, 10), then wrap if looping is enabled. Check the Unicode title. Press T for thumbnails. Press C to pin the left image, change the right image and zoom or pan both. At actual size check pixel (194, 256) of Coffee. Expect RGBA #2F0803FF.

打开 `图 1 #.png`，按右键应依次看到咖啡、猫和图标。启用循环后再回到第一张。检查中文、空格和井号。按 T 检查缩略图，按 C 固定左图并切换右图，两侧应能同步缩放和平移。咖啡图在原始尺寸下的像素 (194, 256) 应为 #2F0803FF。

## 02 · Detail / 细节

The JPEGs are 1920×1080, 3840×2160 and 8192×5462. Inspect the fine vertical lines just to the right of center in the larger two files. Switch between 0 (fit) and 1 (actual size), including immediately after rapid navigation. Wait for fine detail to settle. Move between different display scales when available.

在三张不同分辨率的 JPEG 间连续切换。检查 4K 和 8K 图片中央偏右的密集竖线。按 0 适应窗口时可能接近灰色，按 1 后应能辨别逐像素细线。等待画面清晰后，在不同缩放比例的显示器间移动窗口复查。

## 03 · Playback / 动画

GIF, APNG and WebP each have three 200 ms frames. Press P to pause, N to step forward and B to step back. Verify red, green, blue in order. Recheck after minimizing and restoring.

GIF、APNG、WebP 都有红、绿、蓝三帧，每帧 200 毫秒。按 P 暂停，N 前进，B 后退。最小化后恢复，检查暂停与播放状态。

## 04 · Formats / 格式

- EXIF orientation 6 must yield a portrait 53×79 JPEG. The progressive JPEG is 65×49. BMP and TIFF are 79×53. ICO and SVG show the LumaView icon.
- The AVIF is 64×48, red on the left and blue on the right. Rotate clockwise, reopen and check that the original is unchanged.
- **One HEIC test is intentionally unsupported.** The default build skips it while browsing. Open it directly by dropping the file. Expect a clear “not enabled” message and no crash. Only an opt-in local HEIC build should render it.

EXIF 方向 6 应显示为 53×79 的竖图。渐进 JPEG 为 65×49，BMP 与 TIFF 为 79×53。ICO 和 SVG 都显示应用图标。AVIF 为左红右蓝的 64×48 图案，顺时针旋转后重开应恢复原图。**默认包会跳过一个 HEIC 样本。** 将它直接拖入窗口，预期提示未启用，且程序仍能继续浏览。仅本地启用 HEIC 的版本应显示该图。

## 05 · Color and transparency / 色彩与透明

The PNG and JPEG charts contain orange, green, blue and grey Display P3 patches. At actual size the converted PNG should read near (206, 87, 13), (0, 203, 128), (53, 74, 208) and (128, 128, 128). Allow JPEG compression error. Press G on the translucent PNG to inspect compositing and copy it into another native application. These tests cannot calibrate a monitor.

两张 Display P3 色卡均为橙、绿、蓝、灰四块。原始大小下，转换后的 PNG 中心像素应接近上方数值。JPEG 有压缩误差。半透明 PNG 可按 G 切换棋盘格，再复制到另一款原生应用检查透明边缘。这些测试不用于校准显示器。

## Check file integrity / 核对原图

Run from the extracted folder before and after testing. The manifest covers all 20 image files. Keep the report local until you have reviewed it for personal information.

测试前后在解压目录内核对 20 个样本的哈希。请先清理个人信息，再决定是否分享设备记录。

```sh
# macOS
shasum -a 256 -c SHA256SUMS.txt
# Linux
sha256sum -c SHA256SUMS.txt
```

```powershell
# Windows PowerShell
foreach ($line in Get-Content -LiteralPath .\SHA256SUMS.txt -Encoding UTF8) {
    $expected, $name = $line -split '\s+', 2
    if ((Get-FileHash -LiteralPath $name -Algorithm SHA256).Hash -ne $expected) {
        throw "Checksum mismatch for $name"
    }
}
```

Coffee by Rachel Michetti (Pikolo Espresso Bar) and Chelsea by Stefan van der Walt are CC0 samples from scikit-image 0.24.0. The remaining test artwork is original to LumaView and covered by the enclosed MIT license. The examples and fixtures in the source tree describe its generation.

咖啡和猫的照片来自 scikit-image 0.24.0 的 CC0 样本，作者如上。其余图案由 LumaView 项目独立制作，随附 MIT 许可证。源码仓库的示例与测试素材说明记录了生成方法。
