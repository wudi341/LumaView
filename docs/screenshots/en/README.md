# Native windows · 1.0.0-beta.1

[简体中文界面](../README.md) · [Project](../../../README.md)

These are captures of the unmodified client area of the [9ebe495](https://github.com/wudi341/LumaView/commit/9ebe495b658dbee8a349972027ede16582d37bc4) Linux build. The binary was extracted from a locally packaged archive on Debian 13. Xvfb, Xfwm4 and Mesa llvmpipe supplied an isolated display. The test used English with recent history disabled. No mock window frames or composite images were added.

## Start with an empty window

![Dark welcome screen with Open image and Open folder](welcome.png)

## Inspect a pixel

![Coffee photo and pixel inspector](viewer.png)

Press I and point inside the image. The pixel at zero-based position (194, 256) reads `#2F0803FF`.

## Compare two images

![Coffee and Chelsea with the thumbnail strip](compare.png)

C pins the left frame. T opens the thumbnail strip for the active image.

## Settings

![The light theme, English language and general settings](settings.png)

## Photo credits

From [scikit-image 0.24.0](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/_fetchers.py). The images were checked against the [upstream registry](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/_registry.py) before use. Their hashes were unchanged after capture. Only the documentation includes photos.

| Image | Credit | SHA-256 |
| --- | --- | --- |
| Coffee | Rachel Michetti, Pikolo Espresso Bar, CC0 | `cc02f8ca188b167c775a7101b5d767d1e71792cf762c33d6fa15a4599b5a8de7` |
| Chelsea | Stefan van der Walt, CC0 | `596aa1e7cb875eb79f437e310381d26b338a81c2da23439704a73c4651e8c4bb` |
