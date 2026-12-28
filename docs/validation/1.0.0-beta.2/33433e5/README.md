# Desktop package verification · 三端成品复核

[Packaging revision / 打包提交](https://github.com/wudi341/LumaView/commit/33433e51181fe8d03e113211579d20cfb88d2213) · [CI](https://github.com/wudi341/LumaView/actions/runs/52232575487) · [Audit / 审计](https://github.com/wudi341/LumaView/actions/runs/52232575509) · [Builds / 构建清单](builds.json) · [SHA-256](SHA256SUMS.txt)

All three native jobs passed. The five files in this manifest are development builds of 1.0.0-beta.2. The [public release](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1) remains Beta 1. See the [paired launch and navigation measurements](../2e3b820/README.md) and [8K TIFF results](../2e3b820/TILES.md) for the viewer code in this build.

三个原生任务全部通过。本清单内五个文件属于 1.0.0-beta.2 开发构建。[公开发布](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1)仍为 Beta 1。此版的查看器代码可参阅[同机启动和切换对照](../2e3b820/README.md)及 [8K TIFF 实测](../2e3b820/TILES.md)。

## What changed · 修正与核对

- **macOS.** The [earlier packaging attempt](https://github.com/wudi341/LumaView/actions/runs/52231115300/job/161518943247) created the disk image, then `hdiutil verify` reported a temporarily unavailable resource. [Staging and verification](../../../../scripts/package-macos.sh) now finish before the downloads move into `dist`. The [verifier](../../../../scripts/verify_dmg.py) permits up to three retries for that exact error. The Apple Silicon runner verified this DMG on its first attempt. The busy and integrity failure paths were exercised in [unit tests](../../../../scripts/test_verify_dmg.py) with controlled subprocess results. CI mounted the DMG read-only and checked the signature and Applications link. An independent readback matched nine files and their execute flags to the application ZIP.
- **Windows.** The disposable runner installed the viewer, checked Open With and default associations, then uninstalled it. All six installer payloads matched the portable ZIP. Compared with 2e3b820, the two 23,036,416-byte executables differed in 24 bytes, all in the COFF timestamp, debug directory timestamps and CodeView identifier. Their code sections matched. Use the exact checksum for each build.
- **Linux.** The [archive contents](linux-x86_64/contents.json) and the executable matched 2e3b820 byte for byte. The X11 run passed the focus-aware window checks. Wayland, accessibility, portal and Thunar checks were also performed locally on the identical executable.

- **macOS**　[上一轮打包](https://github.com/wudi341/LumaView/actions/runs/52231115300/job/161518943247)在创建镜像后立即校验时遇到资源暂不可用。现先在[临时目录](../../../../scripts/package-macos.sh)验证，成功后移入 `dist`。[验证程序](../../../../scripts/verify_dmg.py)仅对此特定错误最多重试三次。本次 Apple Silicon 运行器首次验证即成功，资源占用与完整性失败路径由[单元测试](../../../../scripts/test_verify_dmg.py)控制子进程结果来覆盖。CI 以只读方式挂载并检查签名和 Applications 链接。另行读取 DMG，核对九个文件及执行权限均与应用 ZIP 相符。
- **Windows**　临时运行器安装应用，检查“打开方式”和默认关联，再卸载。安装器的六个文件均与便携包一致。与 2e3b820 对比，两份 23,036,416 字节的程序有 24 字节不同，均位于 COFF 时间戳、调试目录时间戳和 CodeView 标识符。代码段一致。下载时应按实际构建核对散列。
- **Linux**　[归档内容](linux-x86_64/contents.json)及可执行文件与 2e3b820 逐字节一致。X11 窗口测试已检查焦点恢复。在相同可执行文件上额外验证了 Wayland、无障碍、桌面门户和 Thunar 定位。

### Device kit · 设备验收图库

All three jobs now report identical [kit and member digests](device-kit.json). The Windows checkout had converted the icon SVG's 23 line endings. Only its staged copy is normalized. All three viewers presented 21 picture frames, reported the expected disabled HEIC behavior and left all 22 image files unchanged.

三端的[图库 ZIP 和内部清单摘要](device-kit.json)已一致。Windows 检出时会改写图标 SVG 的 23 个换行，现仅统一临时副本。三端各显示 21 张图片，HEIC 返回预期的未启用提示，22 个输入文件都保持原样。

`LumaView-device-kit.zip` SHA-256 `8166ce5a1ad40c34c8273d0eca1ed2419f6f4985b1f6324a1483aead35e9ca30`

## Hosted desktops · 托管桌面

| 1,000-photo gallery / 千图图库 | [macOS arm64](macos-arm64/library.json) | [Windows x64](windows-x86_64/library.json) |
| --- | ---: | ---: |
| Median scan of 10,000 files, ms / 万图扫描中位 | 14.138 | 19.384 |
| Median / P95 per switch, ms / 切换中位及 P95 | 33.230 / 36.549 | 46.799 / 62.986 |
| Peak / idle end, MiB / 峰值及静置结束 | 191.97 / 190.45 | 139.02 / 69.08 |

The latest regular run measured 1,000 numbered switches per desktop, with separate startup and gallery results in each directory. Both the [Mac](macos-arm64/readback.json) and [Windows](windows-x86_64/readback.json) renderer checks measured green-channel contrast of 0 at fit and 207 at actual size. The [longer run](../2e3b820/README.md) on the same viewer sources used separate test binaries for 10,000 steps per desktop.

本次常规任务在两端各测量 1,000 次编号切换，启动与其他图库数据分目录留存。[Mac](macos-arm64/readback.json) 与 [Windows](windows-x86_64/readback.json) 的渲染回读均测得适应窗口时绿色通道对比度为 0，原始尺寸下为 207。相同查看器源码的[长测](../2e3b820/README.md)另用专用程序在每端切换一万次。

## Linux reverse lap · Linux 反向浏览一万张

The [downloaded viewer](../2e3b820/linux-x86_64/contents.json) completed a full reverse lap on a dedicated X11 display. Each measurement started before the keypress and ended when both the title and encoded image marker matched. A separate 25 ms dwell followed each match. Each input hash matched after the run. The ordered gallery digest matches the earlier Mac and Windows 10,000-image runs. Their frame callbacks and this X11 pixel check have different timing boundaries.

[取回的程序](../2e3b820/linux-x86_64/contents.json)在独立 X11 桌面反向浏览整圈。每步从按键发出前计时，直到文件名、序号和画面编号全部相符。每张图匹配后额外停留 25 毫秒，不计入切图耗时。原图散列复核通过。图库按序摘要与前次 Mac、Windows 万图测试一致。两端测到帧回调，这里测到窗口像素，计时边界有别。

![Memory and switching time every 250 steps / 每 250 步的内存和延迟](reverse.svg)

| [Source samples / 原始记录](linux-x86_64/reverse-2x.json) | Steps / 次数 | Median ms / 中位 | P95 ms | Max ms / 最慢 |
| --- | ---: | ---: | ---: | ---: |
| All / 全部 | 10,000 | 23.34 | 44.47 | 222.99 |
| 640 × 400 | 9,600 | 23.21 | 43.66 | 222.99 |
| 1920 × 1080 | 360 | 32.67 | 53.33 | 173.88 |
| 3840 × 2160 | 30 | 30.03 | 39.53 | 39.90 |
| 8192 × 5462 | 10 | 30.49 | 37.37 | 37.37 |

There were 101 steps above 100 ms. The slowest was step 1,906. Its title matched after 4.77 ms and its pixels matched after 222.99 ms. The median title time over the whole lap was 2.20 ms. The small number of large photos and possible prefetch hits limit conclusions about consecutive 8K viewing. The full loop, including dwell and sampling, used 280.79 CPU seconds over 519.54 elapsed seconds.

共有 101 次超过 100 毫秒。最慢的第 1,906 步在 4.77 毫秒时标题就已匹配，画面则到 222.99 毫秒才匹配。整圈标题中位耗时为 2.20 毫秒。大图数量少且可能命中预载，不能据此推算连续 8K 的表现。整圈含额外停留和取样共耗时 519.54 秒，进程使用 280.79 CPU 秒。

At all 40 checkpoints the viewer held 29 file descriptors and 38 threads. Its RSS high-water mark reached 336.89 MiB by step 2,250 and stayed there through step 10,000. After the subsequent panel control it was 352.82 MiB. Over 30.07 seconds of idle observation, RSS fell from 342.51 to 263.32 MiB and CPU averaged 0.532% of one core. XDamage observed zero idle events, with positive controls before and after. A [two-window check](linux-x86_64/two-windows.json) observed 48 redraw events on the active window and zero on its neighbor during 48 switches.

40 个取样点均为 29 个文件描述符、38 个线程。RSS 历史峰值在第 2,250 步已达 336.89 MiB，直到第 10,000 步未再上升。随后切换面板做阳性对照后，历史峰值为 352.82 MiB。静置 30.07 秒期间，RSS 从 342.51 降至 263.32 MiB，CPU 平均占单核 0.532%。XDamage 静置期间记录到零次更新，前后阳性对照均有效。另一项[双窗口检查](linux-x86_64/two-windows.json)在 48 次切换期间记录到活动窗口 48 次更新、另一窗口零次。

### Reproduce · 复测

Use an isolated 2560 × 1600, 24-bit Xvfb display, Openbox, Python Xlib and XDamage on Linux. This run used Mesa llvmpipe with four CPU cores of quota. The temporary album used about 1,422 MiB. Use an unused directory and the verified viewer path. The final command checks the archived timings before generating the SVG.

使用独立的 2560 × 1600、24 位 Xvfb 桌面、Openbox、Python Xlib 和 XDamage。本次使用 Mesa llvmpipe 和四核 CPU 配额，临时图库约 1,422 MiB。指定尚未创建的目录及已核验程序的路径。最后一行根据归档数据校验并重绘图表。

```bash
cargo build --release --locked --example measure
target/release/examples/measure "$ALBUM" --endurance 10000
python3 scripts/endurance_x11.py --album "$ALBUM" --binary "$VIEWER" \
  --dwell 0.025 --idle 30 --memory-map --step-timing --scale 2 --reverse >target/reverse-2x.json
python3 docs/validation/1.0.0-beta.2/33433e5/plot_reverse.py >target/reverse.svg
```

This result covers one generated library on a software renderer. Real cameras, display transitions, physical input, Gatekeeper and SmartScreen remain on the [device checklist](../../../ACCEPTANCE.en.md). No stable release has been approved.

结果仅覆盖一套生成图库和软件渲染环境。相机实拍、多屏切换、实体输入、Gatekeeper 和 SmartScreen 仍需按[设备清单](../../../ACCEPTANCE.md)验收。正式版尚未获批。
