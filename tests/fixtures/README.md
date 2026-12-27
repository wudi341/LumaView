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
