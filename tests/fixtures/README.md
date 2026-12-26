These two fixtures are original 64×48 two-color test patterns. The HEIC was encoded with x265 4.1 and the AVIF with AOM 3.12.1 via libheif 1.23.6, independently of LumaView’s Rust decoder. They contain no user data. To regenerate them with ImageMagick and heif-enc in a fresh directory, run the following commands.

```sh
convert -size 64x48 xc:'#b03723' -fill '#126f9d' -draw 'rectangle 32,0 63,47' -depth 8 -strip PNG24:tiles.png
heif-enc -q 92 -o tiles.heic tiles.png
heif-enc -A -q 92 -o tiles.avif tiles.png
```
