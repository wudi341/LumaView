# Contributing to LumaView · 参与贡献

[English](#english) · [简体中文](#简体中文) · [Community standards / 社区准则](CODE_OF_CONDUCT.md)

## English

English and Simplified Chinese are welcome. A short reproducible bug report, a keyboard accessibility fix, or a verified comparison on another display can be as useful as a new feature. Check existing issues first. For security-sensitive reports, follow [SECURITY.md](SECURITY.md) before sharing any details.

### Before you start

- For bugs, include what you opened, the shortest sequence of actions, the expected result, and what appeared. Include `lumaview --build-info`, the OS, GPU, display scale and desktop session if relevant. Use an original synthetic fixture or a redistributable public sample. Strip personal data.
- For a proposal, describe a concrete viewing task. For larger changes, discuss the intended behavior and performance implications before implementing it.
- Follow [the build instructions](README.md#build-from-source). Start from the latest `main`. Work in a topic branch on your fork when forks are available. Keep unrelated formatting and dependency updates separate.

### Keep your identity private

A Git commit stores both author and committer addresses. Verify your [GitHub noreply address](https://docs.github.com/en/account-and-profile/how-tos/email-preferences/setting-your-commit-email-address) before your first commit. Set it only inside your own LumaView checkout. Do not copy someone else's address.

```sh
git config --local user.email "YOUR_GITHUB_NOREPLY_ADDRESS"
git var GIT_AUTHOR_IDENT
git var GIT_COMMITTER_IDENT
```

Replace the placeholder first. Inspect those last two lines locally. Do not paste them into an issue. Use a full clone and run `python3 scripts/audit_history.py --staged` before committing. Check embedded metadata in new images independently. Avoid uploading local preferences, unredacted logs, camera originals or other people's addresses.

### Build and review

Keep the application offline and original files read-only. Expensive decoding belongs off the UI thread. Validate dimensions, byte counts, overflow, cancellation and stale completions. Add a failing regression test before fixing a bug where practical. Keep every control keyboard-accessible and update both UI languages. Avoid adding unsafe code, dependencies or another renderer without a concrete need.

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked --no-default-features
cargo build --release --locked --bins --examples
python3 -m unittest discover -s scripts
```

On Windows, use `python` for Python 3. For dependency changes, update the lockfile and [license inventory](THIRD_PARTY.md), then run `cargo deny --locked check licenses sources` and `cargo audit`. For codec changes, test the optional configuration with `cargo test --locked --no-default-features --features heic --test modern --test files` where appropriate.

On Linux, run `cargo fetch --locked` and `python3 scripts/verify_sources.py` with Python 3.11 or later to check the registry archives and extracted files. Regenerate the [inventory](docs/validation/1.0.0-beta.1/README.md#license-inventory--许可明细) when the dependency graph or either local adapter changes. The [Linux desktop tests](platform/linux/README.md) cover both adapters separately.

For UI changes, use an isolated test desktop. The `native-session` harness uses the clipboard and automated input. It must never run on a personal desktop or be packaged. Use [the physical-device checklist](docs/ACCEPTANCE.en.md) for manual checks. Compare performance using the same machine, inputs and display scale. Report cache conditions, number of trials and latency boundaries.

Open a focused pull request against `main`. Explain the problem, user-visible behavior, new tests and anything you could not verify. Include the provenance and license of each new asset. Original contributions are submitted under the project's [MIT license](LICENSE). Keep third-party notices intact.

## 简体中文

可使用中文或英文。可复现的缺陷报告、键盘可达性修复、不同显示器上的对照数据都很有帮助。请先搜索已有议题。安全问题应按[安全政策](SECURITY.md)私下处理。

### 准备工作

- 报告缺陷时说明打开的内容、最短步骤、预期和实际结果。按需附上 `lumaview --build-info`、操作系统、GPU、显示比例和桌面环境。请使用原创的合成样本或有权分发的公开样本，并移除私人数据。
- 提案请描述具体看图场景。大改动宜先讨论预期交互和性能影响。
- 参照[构建说明](README.zh-CN.md#从源码构建)。从最新的 main 开始，允许分叉时在自己的分叉仓库建立主题分支。依赖升级和无关格式化请拆开。

### 隐私与验收

提交会同时记录作者和提交者的邮箱。请从自己的 GitHub 邮箱设置中取得 noreply 地址，替换上文命令中的占位符，仅在当前项目使用 `git config --local` 设置。身份输出只在本地确认。使用完整克隆，在提交前执行 `python3 scripts/audit_history.py --staged`。独立检查新增图片的元数据。请勿上传本机设置、未经处理的日志、相机原片或他人邮箱。

保持离线和原图只读，耗时解码放在 UI 线程外。验证尺寸、字节数、溢出、取消和过期结果。尽量先复现再修复。控件应可用键盘操作，界面同步更新中英文。新增依赖、unsafe 或渲染路径时说明必要性。

执行上方构建和测试命令，Windows 可用 `python`。依赖变更还应更新锁文件与[许可清单](THIRD_PARTY.md)，执行 cargo-deny 与 cargo-audit。涉及格式解码时，在适用条件下复测上方的可选 HEIC 配置。

在 Linux 上使用 Python 3.11 或以上版本，依次运行 `cargo fetch --locked` 和 `python3 scripts/verify_sources.py`，核对归档及已解包的文件。依赖图或本地适配层变化后重新生成[清单](docs/validation/1.0.0-beta.1/README.md#license-inventory--许可明细)，另做 [Linux 桌面适配测试](platform/linux/README.md)。

界面测试使用独立图形桌面。`native-session` 会操作剪贴板并自动输入，禁止在个人桌面运行或打入发布包。人工验收参考[实体设备清单](docs/ACCEPTANCE.md)。性能对照保持机器、样本与显示比例一致，注明缓存状态、样本量及计时起止点。

向 main 提交范围清晰的拉取请求，说明问题、用户可见变化、新增测试和未验证部分。新增素材必须提供来源与许可。原创贡献遵循项目 [MIT 许可证](LICENSE)，请原样保留第三方声明。
