# Physical device acceptance

[简体中文](ACCEPTANCE.md) · [Record a test](DEVICE-REPORT.md) · [Package information](../QUICKSTART.md)

**Required before a stable release.** A hosted desktop, a renderer readback or a successful build alone cannot close this checklist. No physical device is marked as accepted here.

## Prepare an isolated test set

Record OS build, device, GPU and driver, display resolution, scale, input device, binary version, package SHA-256 and test date. Keep platform protections and ordinary file defaults intact. Use copies with no personal content or location metadata. Record SHA-256 values before and after. Include names with non-Latin text, spaces, a `#`, and image numbers 1, 2 and 10.

The [22-image kit](DEVICE-KIT.md) uses project fixtures and generated patterns, including two 24 MP portraits. The [original beta set](validation/1.0.0-beta.1/DEVICE-KIT.md) used different photos. Generate the new set from a trusted checkout in a new directory. The ZIP includes a blank record and image checksums. It has no executable. On Windows use `python` for Python 3.

```sh
cargo build --release --locked --example measure --example profile_chart
python3 scripts/device_kit.py --output dist/device-kit
```

Optionally pass `--viewer PATH` to exercise an independently verified distribution binary built from this version in a disposable session. This verifies the extracted samples and reported frame sizes. Use the checklist below for visual and physical tests.

Use the [original fixtures](../tests/fixtures/README.md) for animation and AVIF. The default build should explain why HEIC is unavailable. Test files decoded by an opt-in build separately. Generate large and 10,000-entry test sets only in new, dedicated directories.

```sh
cargo run --locked --release --example measure -- test-album --4k
cargo run --locked --release --example measure -- test-large --large 32
```

## Desktop integration

| System | Exercise | Inspect |
| --- | --- | --- |
| Apple Silicon Mac | Mount the downloaded DMG, drag the app to Applications, launch from Finder, then open files with a fresh and an existing window. Try Open With, native file and folder pickers, drag and drop, menu items, shortcuts, trackpad zoom and full screen. | Record Gatekeeper behavior. Check focus, language, cancellation and correct filenames. Do not disable quarantine or system protections. |
| Windows x64 | Use a system without build tools. Check the portable ZIP, per-user setup, Start menu, Explorer Open With, icon and file version, drag and drop, dialogs and uninstall. | Record SmartScreen behavior. Verify the previous default handlers, shortcuts, retained preferences and original files. No separate development runtime should be required. |
| Linux x86-64 | Repeat on X11 and native Wayland. Test desktop launcher, portal selection and cancellation, file manager reveal and clipboard transfer. | Note the compositor, graphics driver and any installed fallback helpers. Verify the default file manager selects the intended image. |

## Daily use

- **Navigation**. Check wrapping on and off, natural order, rapid reversals, directory changes while viewing and recovery after corrupt or oversized files. Verify both the title and visible photo.
- **Display**. Move a window between monitors at different physical scales. Inspect fine lines at actual size, zoom around the pointer, pan, double-click, enter and leave full screen. No stuck previews, cropped menus or crashes.
- **Orientation and color**. Use EXIF-rotated JPEG, alpha edges, a transparency grid and known RGB ICC samples. Check both rotations and flips, pixel readout and clipboard orientation. Note display profiles and HDR separately.
- **Playback and comparison**. Check pause, forward and backward stepping for GIF, animated WebP and 8-bit APNG. Minimize and restore, run a slideshow to the folder boundary, compare two images, toggle thumbnails and close one of several windows.
- **Clipboard and settings**. Paste an image and a path into another native app. Check the current animation frame, alpha, dimensions and any downsampling warning. Change language, theme and shortcuts. Traverse controls with Tab, test assistive technology, restart, clear history and verify disabling it persists.
- **Recently opened images**. Close all older versions. Use disposable photos. While the first window is browsing, clear recent images in a second window and close both. Restart and check for stale paths. Repeat by switching history off and back on. Only files opened afterward should be added. If the platform starts separate processes, repeat across them. Report only counts and outcomes.
- **Performance**. Report cold and warm startup separately. Measure idle CPU, resident and GPU memory, settled detail latency, switching tails and resource release after closing windows. Repeat offline. Record any unexpectedly slow sample.

Use a separate [device report](DEVICE-REPORT.md) for each machine. A blocked launch, untested interaction or missing hardware is an open item. File a private report if a failure reveals sensitive information.
