# Third-party software and artwork · 第三方软件与素材

The [MIT license](LICENSE) covers original LumaView code, documentation, tests and artwork. The terms of third-party works remain in effect. This review describes the 1.0.0-beta.1 packages. It makes no patent grant or legal warranty.

[MIT 许可证](LICENSE)适用于 LumaView 原创代码、文档、测试和美术素材。第三方内容各自的许可继续有效。下列审查针对 1.0.0-beta.1 的打包配置，不提供专利授权或法律担保。

## What ships · 随包内容

Each package contains `LICENSE`, this guide, `THIRD-PARTY-NOTICES.txt` and `RUST-COPYRIGHT.html`. On macOS, look inside `LumaView.app/Contents/Resources`. The text file lists each Cargo package, version, declared license, upstream links and available notices. The HTML file comes from the compiler's standard library distribution. The normal dependency graph is conservative and may include code that the linker drops.

各平台都附带上述文件，macOS 位于应用包的 `Contents/Resources`。文本清单按包列出版本、许可、上游链接与声明，HTML 文件取自构建所用 Rust 标准库。常规依赖图也可能包括链接器最终移除的代码。

| Scope · 范围 | Packages · 包版本数 |
| --- | ---: |
| Apple Silicon · aarch64-apple-darwin | 337 |
| Windows · x86_64-pc-windows-msvc | 335 |
| Linux · x86_64-unknown-linux-gnu | 489 |
| Distinct normal dependencies · 三端常规依赖去重 | 575 |
| Entire lockfile excluding the viewer · 锁文件中除程序本身以外的包 | 703 |

The lockfile also covers optional features, proc macros, build dependencies, test utilities and other targets. No git or path dependency is required outside this project. The macOS runtime shader option has the same normal package set. Tools used for building or testing do not automatically become part of a binary.

锁文件还包含可选功能、过程宏、构建与测试依赖及其他平台。外部包均来自 crates.io。macOS 运行时着色器选项的常规依赖集合相同。构建或测试工具不一定随程序分发。

There are 701 registry packages and two in-tree Linux adapters. The package named `accesskit_unix 0.22.1+lumaview.1` is a modified copy of [AccessKit's Unix adapter](https://github.com/AccessKit/accesskit/tree/c88605b96d04431f9c3c792464a0f2f253480e94/platforms/unix), used under MIT. We retain the original source headers and include the copyright lines and MIT text in the Linux notices. The `ashpd 0.13.13+lumaview.1` adapter is original MIT code delegating to the separately listed upstream ashpd 0.14.3. See `platform/linux/README.md` in the source tree for provenance and the zbus 6 changes.

其中 701 个包来自 crates.io，另有两个本地 Linux 适配包。AccessKit Unix 适配器基于上述固定版本修改，选择 MIT，保留源码版权头，并在 Linux 随包声明中提供版权行和许可全文。带本地版本后缀的 ashpd 适配层是本项目的 MIT 代码，实际门户功能由单独列出的上游 ashpd 0.14.3 提供。来源及 zbus 6 的改动见源码树内的 `platform/linux/README.md`。

## Review decisions · 审查结论

- GPUI 0.3.0 and its platform backends use Apache-2.0. For `self_cell` we select Apache-2.0. For `r-efi` we select MIT where applicable. The alternative GPL or LGPL terms in those declarations are optional. Both parts of compound licenses apply to `encoding_rs` (BSD-3-Clause plus MIT or Apache-2.0) and `unicode-ident` (Unicode-3.0 plus MIT or Apache-2.0). ICU data retains its Unicode terms.
- The only MPL-2.0 package in these three normal graphs is unmodified [option-ext 0.2.0](https://crates.io/crates/option-ext/0.2.0). Its license, source files, original manifest, archive URL and SHA-256 are included in the text notices. The source remains available under MPL-2.0. `cbindgen` and `dwrote` occur outside these three normal graphs. The fuzzing-only `libfuzzer-sys` package additionally requires NCSA for the bundled fuzzer. It is absent from the application builds.
- Additional texts cover the spin implementation in `tracing-core`, regex Unicode tables, Wayland protocol attributions, and the LGPL-2.1-or-later KDE blur protocol definition used by the MIT Rust bindings. The Linux notices include that XML, its license and a link to the crate sources. LumaView does not include the KDE compositor.
- For the bundled FreeType fallback we select the FreeType License. Portions of this software are copyright © 2023 The FreeType Project (www.freetype.org). All rights reserved. The Linux notices also cover its BDF, PCF and zlib components. Operating-system fonts and desktop services are not packaged.
- macOS uses the installed SDK to link system frameworks. The package includes the `objc2` binding notices and the upstream SDK caveat. It contains no copy of Xcode or Apple's SDK. Windows uses the MSVC static runtime and a per-user installer built with [Inno Setup](https://jrsoftware.org/isinfo.php). The Windows SDK, compiler and installer compiler are not bundled. Builders must observe their applicable toolchain agreements.
- The default binaries use the AV1 decoder in [heifer](https://crates.io/crates/heifer/1.11.0) for still AVIF. HEVC decoding is an opt-in Cargo feature named `heic`. Its MIT/Apache-2.0 software license does not settle third-party patent rights. Check the rules applicable to your use and distribution before enabling it. Neither the optional HEVC decoder nor the test encoders are included in these packages.

- GPUI 与平台后端采用 Apache-2.0。`self_cell` 选择 Apache-2.0，`r-efi` 可选用 MIT。`encoding_rs` 与 `unicode-ident` 的组合条款须同时满足，ICU 数据保留 Unicode 许可。
- 三端常规依赖仅有 `option-ext 0.2.0` 使用 MPL-2.0。随包文本收录原样源码、原始清单、许可、下载地址及 SHA-256。该组件源码仍适用 MPL-2.0。锁文件内的 `cbindgen`、`dwrote` 和模糊测试专用 `libfuzzer-sys` 未进入这三条常规依赖图。后者内含 NCSA 条款。
- 清单另收录自旋锁、正则 Unicode 表、Wayland 协议版权、KDE 模糊协议 XML 及 LGPL-2.1-or-later 条款。Rust 绑定采用 MIT，未捆绑 KDE 合成器。FreeType 后备实现选择 FreeType License，另收录相关 BDF、PCF 和 zlib 声明。系统字体和桌面服务由用户系统提供。
- macOS 在构建机上使用 SDK，附带 `objc2` 对 SDK 衍生绑定的上游说明。Windows 使用静态 MSVC 运行库及 Inno Setup 安装器。包内没有开发 SDK 或编译工具。自行构建和再分发时须遵守工具链约定。
- 默认包使用 heifer 的 AV1 解码器查看静态 AVIF。HEVC 涉及独立的第三方专利问题。启用 `heic` 前请核实所在地及使用方式适用的条件。官方测试包不含 HEVC 解码器或测试用编码器。

## Provenance and checks · 来源与复查

LumaView's icon and controls are original. The visual reference to qView is conceptual. No qView source code, icon, translation or brand asset is included. The documentation screenshots use the CC0 samples Coffee by Rachel Michetti and Chelsea by Stefan van der Walt from [scikit-image 0.24.0](https://github.com/scikit-image/scikit-image/blob/v0.24.0/skimage/data/_fetchers.py). Test patterns are generated locally. No sample photos are installed.

图标与控件为原创。qView 仅作为产品理念参考，未引入其代码、图标、翻译或品牌资源。文档照片来自上述 CC0 示例数据，作者分别为 Rachel Michetti 与 Stefan van der Walt。测试图案为本地生成，安装包不含示例照片。

Run these commands at the repository root with Rust Stable, cargo-deny and Python 3.9 or later. The versioned exceptions and upstream source URLs for crates missing notice files are in `packaging/notices/index.json`. See `tests/fixtures/README.md` and `docs/screenshots/README.md` in the source tree for provenance. A missing declaration stops packaging.

在源码根目录使用 Rust Stable、cargo-deny 和 Python 3.9 或更新版本复查。缺少随包文本的依赖按精确版本登记在 `packaging/notices/index.json`，来源可追溯。素材记录见源码中的 `tests/fixtures/README.md` 及 `docs/screenshots/README.md`。发现未处理的许可缺失会停止打包。

```sh
cargo deny --locked check licenses sources
python3 scripts/notices.py target/THIRD-PARTY-NOTICES.txt
```
