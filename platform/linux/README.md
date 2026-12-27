# Linux desktop integration · Linux 桌面集成

## Why this directory exists

GPUI 0.3.0 requests ashpd 0.13 and accesskit_unix 0.22 on Linux. Both linked zbus 5.19.0, affected by [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html). Updating the second copy of zbus could not fix these clients. Two in-tree Cargo patches move the actual clients to the released zbus 6.9.0. Both are private workspace packages with a `+lumaview.1` version suffix. Neither is published to crates.io.

- [ashpd](ashpd/src/lib.rs) adapts just the GPUI calls. File and folder requests, Wayland handles, settings and URI handling go to [ashpd 0.14.3](https://crates.io/crates/ashpd/0.14.3). Suspend maps to the matching bit. Power profile proxy builders validate names and paths at the call site before delegating to zbus. This wrapper contains original LumaView code under [MIT](ashpd/LICENSE).
- [accesskit_unix](accesskit_unix/src/lib.rs) derives from the [AccessKit Unix adapter](https://github.com/AccessKit/accesskit/tree/c88605b96d04431f9c3c792464a0f2f253480e94/platforms/unix). LumaView uses the [MIT option](accesskit_unix/LICENSE-MIT). Compare the Rust files to [accesskit_unix 0.22.1](https://static.crates.io/crates/accesskit_unix/accesskit_unix-0.22.1.crate), SHA-256 `03e156ed3802e35eefe894ef2671bc6c889303d8a7e110b5e1b48f504b91362f`. The archive was checked against the previous lockfile. Its 18 retained source files keep their original copyright headers. The old executor is omitted because zbus 6 schedules its own connection I/O. The local manifest supports GPUI's default asynchronous runtime.
- AccessKit's model and tree consumer remain registry dependencies. [atspi-common 0.13.0](https://crates.io/crates/atspi-common/0.13.0) supplies model types without its optional transport. The [wire module](accesskit_unix/src/atspi/wire.rs) implements the required bus, status and registry calls and supplies zbus 6 signatures for the model's Serde types. Older zvariant and zbus_names still supply model types. Their maintenance warnings remain open.
- The adapter separates object, window and cache events. Each AT-SPI cache notification carries one structure. A bare structure passed as the entire message would expand into multiple arguments. See the [AT-SPI cache interface](https://gnome.pages.gitlab.gnome.org/at-spi2-core/devel-docs/doc-org.a11y.atspi.Cache.html). The service stops maintaining active trees if its session ends.

The default workspace member is the viewer. The adapters target the same Unix platforms as the patched GPUI dependencies. LumaView tests Linux x86-64. FreeBSD has not been verified.

## Checks and removal

Run these from the repository root on Linux. The portal and accessibility scripts create private desktops. The accessibility test checks registration by process ID, control names, screen-reader actions, disabling and re-enabling AT-SPI, tab changes, cache signal types and language changes.

```sh
cargo tree --locked --target all -i zbus
cargo clippy --locked -p accesskit_unix -p ashpd@0.13.13+lumaview.1 --all-targets -- -D warnings
dbus-run-session -- cargo test --locked -p accesskit_unix -p ashpd@0.13.13+lumaview.1 --lib
/usr/bin/python3 scripts/verify_accessibility.py --binary "$BIN"
python3 scripts/verify_portal.py --binary "$BIN" --thunar
```

On a GPUI update, check the released dependency constraints and both reverse dependency trees. Remove each patch as soon as its upstream graph can use a supported, fixed transport. Remove the matching workspace member, notice mapping and explicit test target in the same change. Regenerate the inventory, run the security and license checks and repeat the packaged desktop tests. Do not silence the advisory or disable desktop accessibility.

## 中文说明

GPUI 0.3.0 的桌面门户和无障碍适配器都依赖受公告影响的 zbus 5.19.0。这里的两个包只在本项目使用，分别转接到 ashpd 0.14.3 和 zbus 6.9.0。两者均未发布到 crates.io。桌面程序仍为工作区默认构建目标。

- ashpd 适配层由项目编写，沿用 MIT 许可。文件与目录对话框、Wayland 句柄、桌面设置及 URI 操作由上游库执行。挂起标志和电源模式代理保留 GPUI 需要的接口与出错时机。
- AccessKit 适配层基于上方锁定的官方归档，选择 MIT，保留原版权头。移除旧执行器，改用 zbus 6 的连接调度。无障碍树与平台模型仍由已发布的 AccessKit 维护。atspi-common 仅提供数据类型。新增的协议转换只处理实际使用的接口，缓存增删通知分别传入单个结构体。旧版 zvariant 与 zbus_names 的维护风险继续跟踪。
- 按上方命令测试，BIN 指向解压后的程序。验收覆盖 Linux x86-64 的 X11 和 Wayland。没有执行 FreeBSD 验收，也没有以协议测试代替屏幕阅读器实机检查。
- 更新 GPUI 时逐项复查上游依赖。上游可直接使用安全且受支持的版本后，移除对应补丁、工作区成员、声明映射和专用测试目标，重新生成依赖清单并复测安装包。保留公告检查和无障碍功能。
