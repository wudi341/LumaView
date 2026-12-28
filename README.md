# LumaView

English · [简体中文](README.zh-CN.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Download v1.0.0-beta.1](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1)

**An offline image viewer for macOS, Windows and Linux, built with Rust and GPUI.** Drop in a photo, scroll to zoom around the pointer, and browse the rest of the folder with the arrow keys. The toolbar fades when you stop moving the mouse.

![LumaView showing a coffee photograph with the pixel inspector and floating toolbar](docs/screenshots/en/viewer.png)

[More screenshots and photo credits](docs/screenshots/en/README.md) · [Quick start](QUICKSTART.md) · [MIT license](LICENSE)

## Beta status

The `main` branch identifies new test builds as `1.0.0-beta.2` during development. For the published beta use the links below or [build from its tag](https://github.com/wudi341/LumaView/tree/v1.0.0-beta.1).

Development builds can zoom into supported RGB8 and RGB16 TIFFs by reading just the strips or tiles that intersect the detail area. The [8K tile tests](docs/validation/1.0.0-beta.2/2e3b820/TILES.md) cover 16-bit color, panning and an LZW compatibility fix. See the [package comparison](docs/validation/1.0.0-beta.2/2e3b820/README.md) and [layout limits](ARCHITECTURE.md). The [TIFF and PNG measurements](docs/validation/1.0.0-beta.2/64de5b3/STRIPS.md) cover switching, original-size detail, startup and memory. See the [mixed-folder tests](docs/validation/1.0.0-beta.2/fe64528/README.md) for large JPEGs.

[Latest package checks and a 10,000-photo reverse lap at 2×](docs/validation/1.0.0-beta.2/33433e5/README.md) include the verified disk image, Windows installer, cross-platform device kit and every measured Linux switch.

**[v1.0.0-beta.1](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1) is available for testing.** Close older LumaView windows before upgrading. Compare your download with [SHA256SUMS.txt](https://github.com/wudi341/LumaView/releases/download/v1.0.0-beta.1/SHA256SUMS.txt) using the [verification steps](packaging/README.md#verify-downloads).

**Avoid the old Linux test packages containing zbus 5.19.0.** [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html) affects that version. Current [Linux desktop services](platform/linux/README.md) use zbus 6.9.0.

| Platform | Test package | Requirements |
| --- | --- | --- |
| macOS Apple Silicon | [DMG](https://github.com/wudi341/LumaView/releases/download/v1.0.0-beta.1/LumaView-1.0.0-beta.1-macos-arm64.dmg) · [App ZIP](https://github.com/wudi341/LumaView/releases/download/v1.0.0-beta.1/LumaView-1.0.0-beta.1-macos-arm64.app.zip) | Targets macOS 12 or later. Ad hoc signature, no Developer ID or notarization. |
| Windows x86-64 | [Installer](https://github.com/wudi341/LumaView/releases/download/v1.0.0-beta.1/LumaView-1.0.0-beta.1-windows-x86_64-setup.exe) · [Portable ZIP](https://github.com/wudi341/LumaView/releases/download/v1.0.0-beta.1/LumaView-1.0.0-beta.1-windows-x86_64-portable.zip) | Direct3D 11 and system ICU. Unsigned. The installer registers Open With and preserves defaults. |
| Linux x86-64 | [tar.gz](https://github.com/wudi341/LumaView/releases/download/v1.0.0-beta.1/LumaView-1.0.0-beta.1-linux-x86_64.tar.gz) | glibc 2.39 or later, desktop libraries and a supported GPU driver. Extract and run `./bin/lumaview`. |

[Verified packages and timing data](docs/validation/1.0.0-beta.1/8528d7d/README.md) · [Native builds](https://github.com/wudi341/LumaView/actions/workflows/native.yml) · [Security review](docs/SECURITY-REVIEW.md)

[Long-session measurements](docs/validation/1.0.0-beta.1/linux-x86_64/8528d7d/README.md) include 30,000 verified transitions, first-image timing and memory usage on a software-rendered Linux desktop.

Keep OS security protections enabled. The internal 1.0.0 builds were acceptance baselines. A stable release still requires [physical device testing](docs/ACCEPTANCE.en.md).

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
