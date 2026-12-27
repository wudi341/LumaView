# LumaView

English · [简体中文](README.zh-CN.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

**An offline image viewer for macOS, Windows and Linux, built with Rust and GPUI.** Drop in a photo, scroll to zoom around the pointer, and browse the rest of the folder with the arrow keys. The toolbar fades when you stop moving the mouse.

![LumaView showing a coffee photograph with the pixel inspector and floating toolbar](docs/screenshots/en/viewer.png)

[More screenshots and photo credits](docs/screenshots/en/README.md) · [Quick start](QUICKSTART.md) · [MIT license](LICENSE)

## Beta status

**1.0.0-beta.1 is under review.** Public downloads are on hold pending [security and privacy checks](docs/SECURITY-REVIEW.md). The earlier internal 1.0.0 builds were acceptance baselines. Stable release still requires [physical device testing](docs/ACCEPTANCE.en.md).

**Do not use the earlier Linux archives.** The Linux build at a929dcc and the subsequent local preloading test both include zbus 5.19.0, affected by [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html). The historical hashes below identify the files tested.

| Platform | Test package | Requirements |
| --- | --- | --- |
| macOS Apple Silicon | DMG or app ZIP | Targets macOS 12 or later. Ad hoc signature, no Developer ID or notarization. |
| Windows x86-64 | Portable ZIP or per-user installer | Direct3D 11 and system ICU. Unsigned. The installer registers Open With and preserves defaults. |
| Linux x86-64 | tar.gz | glibc 2.39 or later, desktop libraries and a supported GPU driver. Extract and run `./bin/lumaview`. |

[Verified build a929dcc and timing data](docs/validation/1.0.0-beta.1/a929dcc/README.md) · [Five matching SHA-256 values](docs/validation/1.0.0-beta.1/a929dcc/SHA256SUMS.txt)

The source tree includes a [small-image preloading fix](docs/validation/1.0.0-beta.1/PREFETCH.md) and moves [Linux desktop services](platform/linux/README.md) to zbus 6.9.0. The [Windows and macOS cross-checks](docs/validation/1.0.0-beta.1/CROSS-CHECKS.md) cover Rust types and resources. New native packages still require validation.

Check the [package SHA-256](packaging/README.md#verify-downloads) before running a download. Keep OS security protections enabled.

## Viewing

- **Open files and folders.** Use the native picker, drag and drop, your file manager or the command line. Open up to 16 paths at once. Each gets its own window. Filenames sort naturally, so image 2 comes before image 10. The viewer watches the current directory.
- **Browse large images.** Decoding runs in the background. A bounded cache and adjacent preloading help during navigation. Large JPEGs can show a smaller preview while you page quickly, then refine after you stop. Select actual size to inspect detail.
- **Compare and inspect.** Pin a reference, browse the second image, then zoom and pan both together. The information panel shows dimensions, EXIF where available, zero-based pixel position and the displayed RGBA value.
- **Keep originals intact.** Rotation, flipping and zoom only affect the view. The application has no ads, account requirement, telemetry or automatic network updates. The OS may fetch remote files or sync clipboard contents independently.

![Pinned reference and current image with the thumbnail strip](docs/screenshots/en/compare.png)

### Formats and limits

JPEG (including JFIF and JPE), PNG, WebP, BMP, GIF, TIFF, ICO, still AVIF and standalone SVG are enabled by default. GIF, animated WebP and 8-bit APNG support playback and frame stepping. A 16-bit APNG opens as a still image. HEIC decoding is [optional](THIRD_PARTY.md). Distribution builds exclude the HEVC decoder.

A single input is limited to 256 MiB. The upper raster limit is about 100 megapixels and some paths use smaller budgets. Animations are limited to 2,000 frames and 128 MiB of frame buffers. SVG input is limited to 4 MiB. Scripts, external resources, DTDs and embedded raster images are disabled. Supported RGB matrix ICC profiles convert to sRGB. HDR output, print color matching and display-specific calibration require separate validation.

### Shortcuts

Use ⌘ instead of Ctrl on macOS. Customize shortcuts in Settings.

| Action | Keys or gesture |
| --- | --- |
| Open file or folder | Ctrl+O or Ctrl+Shift+O |
| Previous or next | ← or →, Page Up or Page Down. Space also advances. |
| First or last | Home or End |
| Zoom and pan | Scroll, pinch or press + / −. Drag with the left button to pan. |
| Fit or actual size | 0 or 1. Double-click to toggle. |
| Rotate clockwise or counterclockwise | ↑ or ↓ |
| Flip horizontally or vertically | F or Ctrl+F |
| Toggle full screen or dismiss | F11 or Esc |
| Information, thumbnails, compare | I, T, C |
| Playback, previous frame, next frame | P, B, N |
| Slideshow, transparency grid | S, G |
| Copy image or path | Ctrl+C or Ctrl+Shift+C |
| Reveal in file manager or reload | Ctrl+E or F5 |
| New window or recent files | Ctrl+N or Ctrl+Shift+R |
| Context menu or settings | Shift+F10 or Ctrl+, |
| Close window or quit | Ctrl+W or Ctrl+Q |

Settings include light, dark and system appearance, English and Simplified Chinese, opening size, slideshow timing, looping, window restoration, preload and cache limits. Clear or disable recent paths at any time. At most 12 paths are remembered. Preferences are in `LumaView/settings.toml` under the platform's configuration directory.

After you clear or toggle history, the file stores one local reset time. Other instances use it to discard delayed saves. A returning window checks the saved list in the background before showing recent names. Individual photo opening times stay in memory only. Close older builds before upgrading. An older process can still display or restore a cleared path.

| System | Configuration directory |
| --- | --- |
| macOS | `~/Library/Application Support` |
| Windows | `%APPDATA%` |
| Linux | `$XDG_CONFIG_HOME` or `~/.config` |

## Build from source

Use Rust Stable and the committed Cargo.lock. Building requires downloading dependencies once. Use Xcode on macOS, or the MSVC C++ build tools and Windows SDK on Windows. On Debian or Ubuntu, install the following packages and a working Vulkan driver.

```sh
sudo apt-get install build-essential pkg-config libfontconfig1-dev libxkbcommon-dev \
  libxkbcommon-x11-dev libwayland-dev libxcb1-dev libx11-dev libvulkan1
```

Run from the repository root. Omit the path to see the welcome screen.

```sh
cargo run --locked --release -- "/path/to/photo.jpg"
cargo run --locked --release -- --build-info
cargo test --locked
```

If the offline Metal compiler is missing, add `--features runtime-shaders` before `--` on macOS. For an optional local HEIC build, review [the codec terms](THIRD_PARTY.md) first, then add `--features heic`. Linux uses the desktop portal with zenity or yad as fallbacks. On some Wayland desktops image copy requires wl-clipboard.

## Development

[Architecture](ARCHITECTURE.md) · [Testing](TESTING.md) · [Roadmap](ROADMAP.md) · [Changelog](CHANGELOG.md) · [Packaging](packaging/README.md)

Contributions in English or Chinese are welcome. Please read [the contributor guide](CONTRIBUTING.md), [community standards](CODE_OF_CONDUCT.md) and [security policy](SECURITY.md). Keep user photos, private paths and location metadata out of reports.

LumaView draws inspiration from [qView](https://github.com/jurplel/qView). Its code, interface and icons were implemented independently. Original work is licensed under [MIT](LICENSE). [Third-party works](THIRD_PARTY.md) retain their own terms.
