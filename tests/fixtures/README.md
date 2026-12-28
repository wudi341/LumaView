The original 64×48 two-color pattern is stored in `rgb/tiles.png` for native window checks. The HEIC was encoded with x265 4.1 and the AVIF with AOM 3.12.1 via libheif 1.23.6, independently of LumaView’s Rust decoder. They contain no user data. To regenerate them with ImageMagick and heif-enc in a fresh directory, run the following commands.

```sh
convert -size 64x48 xc:'#b03723' -fill '#126f9d' -draw 'rectangle 32,0 63,47' -depth 8 -strip PNG24:tiles.png
heif-enc -q 92 -o tiles.heic tiles.png
heif-enc -A -q 92 -o tiles.avif tiles.png
```

The GIF, APNG and animated WebP in the animated subdirectory are also original. All three contain red, green and blue frames at 200 ms intervals. To generate them with FFmpeg 7.1.5 and its libwebp animation encoder, run these commands in another fresh directory.

```sh
input="color=red:s=64x48:r=5:d=0.6,drawbox=color=lime:t=fill:enable='eq(n,1)',drawbox=color=blue:t=fill:enable='eq(n,2)'"
ffmpeg -nostdin -hide_banner -loglevel error -f lavfi -i "$input" -pix_fmt rgb24 -c:v apng -plays 0 -f apng rgb.apng
ffmpeg -nostdin -hide_banner -loglevel error -f lavfi -i "$input" -pix_fmt bgra -c:v libwebp_anim -lossless 1 -loop 0 rgb.webp
ffmpeg -nostdin -hide_banner -loglevel error -f lavfi -i "$input" -filter_complex '[0:v]split[x][y];[x]palettegen[p];[y][p]paletteuse' -loop 0 rgb.gif
```

The progressive JPEG is an original odd-sized two-color pattern. It exercises 4:2:0 sampling, MCU padding, a reduced preview and a partial read. Generate it from scratch with ImageMagick.

```sh
convert -size 65x49 xc:'#b03723' -fill '#126f9d' -draw 'rectangle 32,0 64,48' -strip -sampling-factor 2x2 -interlace Plane -quality 92 jpeg/progressive.jpg
```

## Tiled TIFF · 分块 TIFF

`rgb/tiled-16.tiff` is an original two-color test chart under the project's MIT license. It was encoded with ImageMagick 7.1.1-43 Q16 and libtiff 4.7.0. The 208 × 128 source has big-endian unsigned RGB16, LZW, horizontal prediction and EXIF orientation 6. Each tile is 144 × 128. Only 64 columns in the right tile belong to the picture. After rotation the result must be 128 × 208, with 48 orange rows followed by 160 green rows.

本项目原创的双色图按 MIT 许可分发。使用 ImageMagick 与 libtiff 独立编码为大端 16 位 RGB，使用 LZW 压缩和水平预测。右侧图块的 144 列中只有 64 列有效。按方向 6 转正后应为 128 × 208，上方 48 行橙色，下方 160 行绿色。下列命令在已建好 `rgb` 子目录的新目录运行。

```sh
magick -size 208x128 'xc:#c0315e51280b' -fill '#3812c8728613' \
  -draw 'rectangle 48,0 207,127' -strip -type TrueColor -depth 16 -orient RightTop \
  -define tiff:endian=msb -define tiff:tile-geometry=144x128 -compress LZW rgb/tiled-16.tiff
```

SHA-256 `f61e8138421d921e2059cd1e1a89003702362973c1a12943f6ac019e9af5a13d`
