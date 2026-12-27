# Cross compilation · 交叉编译 · 8528d7d

[Source / 源码](https://github.com/wudi341/LumaView/commit/8528d7dead8cfe0c16eb52cb243da60e8c8b6dbf) · [Earlier type checks / 类型检查](../../focus-cross-checks.json) · [Graphics provenance / 图形资源来源](../../CROSS-CHECKS.md#graphics-inputs--图形资源) · [Native workflow / 原生工作流](https://github.com/wudi341/LumaView/actions/runs/52150813845/attempts/2)

These checks ran on Linux x86-64 with Rust 1.101.0. We verified the target standard library archives against the toolchain manifest and used a separate offline build directory. We verified the GPUI versions and graphics data against two previously tested builds of this repository. All four original application ZIP and executable hashes were checked when extracting the resources.

本次从 Linux x86-64 交叉编译，使用 Rust 1.101.0。目标平台标准库按工具链清单核验，离线构建使用独立目录。图形资源取自本仓库两次已测的原生构建，已复核两端各两份原始 ZIP 与程序摘要、GPUI 版本和实际着色器内容。

| Target / 目标 | Verified output / 产物 | Limits / 范围 |
| --- | --- | --- |
| [Apple Silicon](aarch64-apple-darwin.json) | ARM64 Mach-O, 1,645,304 bytes, 3,441 defined symbols | Relocatable object, one Metal library in the GPUI archive / 可重定位目标文件，GPUI 包含一个 Metal 库 |
| [Windows MSVC](x86_64-pc-windows-msvc.json) | AMD64 COFF, 4,110,243 bytes, 9,497 defined symbols | Relocatable object, 16 D3D11 shader slots / 可重定位目标文件，核对 16 个着色器槽位 |
| [Windows GNU](windows-gnu.json) | AMD64 PE32+ GUI, 47,586,119 bytes | Linked using MinGW-w64 for compatibility tests only / 仅用于兼容性检查的链接产物 |

For Apple Silicon and MSVC, Cargo built the release libraries with default features and the locked graph. We supplied those exact libraries and search paths to rustc for optimized object generation from `src/main.rs`. LLVM verified the architecture, entry point and viewer symbols. Both runs covered 21 application source files plus the library. Neither of these two checks linked an executable, ran an installer or exercised a GPU.

Apple Silicon 和 MSVC 分别用 Cargo 按锁文件与默认特性生成 Release 库，再用原库和依赖搜索路径从 `src/main.rs` 生成优化目标文件。LLVM 验证了架构、入口和查看器符号。两端各覆盖 21 个应用源码文件及核心库。此处未链接这两个平台的最终应用，也未运行安装器或访问硬件 GPU。

## GNU Windows checks on Wine · Wine 下的 Windows GNU 验证

We compared the eight embedded icon payloads, prerelease flag, version, GPUI manifest, 31 imported DLL names and all 16 shader slots. The CLI reported Windows x86-64 with HEIC, runtime shaders and the native test harness disabled. Wine 10 lacked the system ICU import. A complete ICU 79.1 build with unversioned exports and its original data was tested in an isolated prefix. The extra runtime is excluded from distribution.

检查了八种图标的实际内容、预发布标志、版本、GPUI 清单、31 个直接导入的 DLL 名称及 16 个着色器槽位。命令行报告目标为 Windows x86-64，未启用 HEIC、运行时着色器编译和原生测试接口。Wine 10 缺少所需的系统 ICU 导出。测试环境单独编译了带无版本后缀导出的完整 ICU 79.1，核对了原始数据及中文资源。这套运行库不参与分发。

- 68 core and integration tests, 29 viewer tests and two CLI tests passed. The two CLI tests ran against the pinned GUI executable. An additional HEIC configuration passed 18 tests with overlapping coverage. All eight fixture hashes matched.
- Five direct CLI probes verified version, help, build features and two invalid invocations.
- **Zero of seven window probes produced a frame.** Three failed creating the DXGI composition swap chain. Four with `GPUI_DISABLE_DIRECT_COMPOSITION=1` reached Direct Manipulation and received `E_NOTIMPL`. One failed attempt returned exit status zero. Always check for an actual frame marker as well as process status.

68 项核心与集成测试、29 项查看器测试及两项命令行测试全部通过，命令行测试调用了按摘要固定的 GUI 程序。额外启用 HEIC 的配置通过 18 项测试，部分覆盖重叠。8 份原始样本摘要未变。另以五个直接命令核对版本、帮助、构建特性及两个错误参数情况。

**七次窗口探测均未绘出首帧。** 三次在创建 DXGI 合成交换链时失败，四次在关闭 DirectComposition 后因 Direct Manipulation 未实现而失败。一次失败返回退出码零，验收必须同时检查真实帧回执。上述结果不能代替托管原生运行器或[实体设备](../../../../ACCEPTANCE.md)的图形验收。
