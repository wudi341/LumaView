# Desktop cross-checks · 跨平台复核

[8528d7d · Compiled objects and Windows GNU tests / 目标文件与 Windows GNU 测试](cross-compile/8528d7d/README.md)

[Checks and hashes / 检查与散列](cross-checks.json) · [Earlier native runs / 之前的原生运行](a929dcc/README.md) · [Device acceptance / 实体验收](../../ACCEPTANCE.md)

**The prefetch change passed seven Rust checks for each target on a Linux host.** The source file hashes in the JSON identify the exact code checked. No new Mac or Windows application was linked, installed or executed. The five [previously tested downloads](a929dcc/SHA256SUMS.txt) still correspond to a929dcc.

**预载改动在 Linux 云主机上分别通过了两个目标的七项 Rust 检查。** JSON 中的源码散列标识对应代码。此轮未在 Mac 或 Windows 上链接、安装或运行新程序。[五份既有成品](a929dcc/SHA256SUMS.txt)仍对应 a929dcc。

After the [Linux dependency change](../../../platform/linux/README.md), both targets passed the same seven checks again. The [second record](desktop-dependencies.json) identifies the replacement manifest, lockfile and license inventory. The two target standard libraries, four Metal inputs and 64 Direct3D shader slots still matched the first review. The normal dependency sets for macOS and Windows were unchanged. The old Linux package is on hold for [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html).

[Linux 桌面依赖调整](../../../platform/linux/README.md)后，在同一台 Linux 云主机上重新核对了两端各七项检查。[第二次记录](desktop-dependencies.json)列出更新的清单、锁文件及许可明细散列。两个目标的标准库、四份 Metal 输入和 64 个 Direct3D 着色器位置仍与首轮核验一致。两端常规包集合不变。旧 Linux 包受公告影响，暂停使用。

## Scope · 范围

The [focus refresh and rapid menu selection changes](focus-cross-checks.json) also passed all fourteen checks. Both headless targets reused the unchanged core from the previous check of the same source files, confirmed in verbose Cargo output. The GUI builds include the new keyboard selection logic. The [six two-process checks and window cycling](focus-windows.json) ran in disposable X11 sessions. Native Mac and Windows runtime results remain pending.

[切回窗口和快速选图修复](focus-cross-checks.json)同样通过 14 项检查。两个无界面目标复用了上一轮已核验且源码未变的核心，已核对 Cargo 详细输出。桌面目标包含新的键盘选择逻辑。[六项双进程检查与重复开关窗口](focus-windows.json)在临时 X11 桌面运行，仍待 macOS 和 Windows 原生环境验证。

The [recent-file privacy change and test driver](history-cross-checks.json) passed all fourteen checks below. We verified both standard library archives, all four Metal inputs and 64 Direct3D shader slots again. The delayed two-process scenario ran only on Linux. The Mac and Windows builds still need native tests on the revised source.

[最近记录修复与测试驱动](history-cross-checks.json)通过下方 14 项检查。再次核对两套标准库归档、四份 Metal 输入和 64 个 Direct3D 着色器位置。双进程延迟保存场景仅在 Linux 实际运行。新版仍需在 macOS 和 Windows 原生环境复测。

The target standard libraries came from the Rust 1.101.0 distribution. Their SHA-256 digests matched the toolchain manifest. Only the two target libraries were extracted into a temporary sysroot. The installed Rust toolchain retained its original Linux target. Cargo used the existing locked registry sources offline.

标准库来自 Rust 1.101.0 官方发行档案，SHA-256 与工具链清单一致。两套目标库均解压到独立临时目录，未向原工具链安装交叉目标。Cargo 使用本地锁定的源码离线检查。

| Cargo invocation / 命令 | x86_64-pc-windows-msvc | aarch64-apple-darwin |
| --- | --- | --- |
| `check --lib --tests --no-default-features` | Pass | Pass |
| `check --all-targets` | Pass | Pass |
| `check --features native-session --bin lumaview` | Pass | Pass |
| `clippy --all-targets -- -D warnings` | Pass | Pass |
| `clippy --features native-session --bin lumaview -- -D warnings` | Pass | Pass |
| `check --release --all-targets` | Pass | Pass |
| `check --release --features native-session --bin lumaview` | Pass | Pass |

Each invocation also used `--target` with the corresponding triple, `--locked` and `--offline`. These flags precede the Clippy argument separator. Release checks type-check the optimized configuration. Executing tests and building signed bundles require separate steps.

每项命令都带目标三元组、锁定版本与离线参数，Clippy 的参数分隔符在这些选项之后。Release 检查用于核对优化配置下的类型。实际运行测试、链接和签名需另外验证。

## Graphics inputs · 图形资源

The [5358352](5358352/README.md) and [a929dcc](a929dcc/README.md) builds have identical Cargo manifests and lockfiles. We checked the hashes of the original app and portable ZIPs and the executables inside. The embedded graphics resources were identical across the two builds on each platform. These checks used only our own verified LumaView packages.

两次原生构建的 Cargo 清单和锁文件一致。分别核对应用 ZIP、便携 ZIP 及其内部程序的散列。两版中各自平台的图形资源逐字节相同，检查只使用本项目已核验的构建。

- **Windows.** GPUI 0.3.0 can create empty shader files for a debug check outside Windows. We repeated the desktop checks with the renderer's `GPUI_SHADERS_DIR` pointing at verified Direct3D shader objects. Fifteen distinct objects cover sixteen stage names. The subpixel and monochrome sprite vertex functions share one implementation. We matched reflected resource names with the locked HLSL and compared all eight vertex output and pixel input signatures. Each of four output directories held sixteen nonempty files with matching hashes.
- **macOS.** The Linux host cannot run Apple's Metal compiler. We extracted the identical 160,266-byte Metal library with eighteen entry points from each verified ARM64 app. We supplied the library to the GPUI Apple build output directories for these checks and confirmed all four SHA-256 values afterwards. No dependency sources were edited.

Windows 的 GPUI 调试检查在非 Windows 主机上可生成空着色器文件。复查时用 `GPUI_SHADERS_DIR` 明确提供真实编译资源。15 个不同对象覆盖 16 个入口，其中两种精灵共用顶点实现。根据锁定的 HLSL、反射资源名及输入输出签名核对八组配对。四个输出目录各含 16 份非空文件，全部散列相符。

Linux 主机无法调用 Apple Metal 编译器。两份 ARM64 应用中均提取到同一份含 18 个入口、160,266 字节的 Metal 库。检查时把该文件放入 GPUI 的临时构建输出目录，完成后核对四份副本的 SHA-256。没有修改依赖源码。

The procedure reuses existing graphics inputs. It cannot validate changes to GPUI shaders, shader generation, host-specific build scripts, framework linking or drivers. Rerun the complete native workflows before treating any newer revision as a download candidate.

此流程复用已编译图形资源，无法验收着色器改动、资源重新生成、宿主平台构建脚本、系统框架链接或驱动行为。更新下载候选版本前需重新通过完整原生工作流。

## Package resources · 包内资源

LLVM 19's resource compiler and COFF converter ran from an isolated directory. Their packages matched the signed Debian index. We reconstructed the version header from Cargo.toml using the rules in build.rs. The resulting AMD64 resource object contains eight icon images, one icon group and one version record with the prerelease flag. The ten resource payloads were all present byte for byte in the Windows a929dcc executable. The ICO regenerated from the project's SVG matched the tracked file.

LLVM 19 的资源编译与 COFF 转换工具来自签名索引核验过的 Debian 软件包，仅在独立目录使用。按 build.rs 规则由 Cargo.toml 生成版本头，得到 AMD64 资源对象，其中八张图标、一个图标组、一份带预发布标志的版本信息都能在 Windows 成品中逐字节找到。由项目 SVG 重新生成的 ICO 与仓库文件一致。

On macOS we compared the parsed Info.plist with the expanded project template. Eight PNG icon representations matched the generated pixels exactly. In two older ARGB representations, at 16 and 32 pixels, partially transparent RGB channels had different encodings. All alpha values and all opaque pixels matched. After rounding each color channel multiplied by alpha to eight bits, every pixel matched in both sizes. This comparison covers the file contents. Finder and Explorer appearance on hardware still needs visual inspection.

macOS 的 Info.plist 与展开项目模板后的字段一致。八份 PNG 图标的解码像素完全一致。旧式 16 和 32 像素 ARGB 条目中，半透明 RGB 的表示有差异。所有透明度与不透明像素一致，各色彩通道乘透明度并舍入至八位后，两档像素也完全匹配。Finder 与资源管理器中的实体显示效果仍需人工确认。
