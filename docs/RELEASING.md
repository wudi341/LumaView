# Release checklist · 发布清单

**A maintainer publishes each release manually.** Normal pushes and pull requests can build packages and run checks. Neither workflow changes repository visibility, creates a tag or publishes a release.

**版本由维护者人工发布。**普通推送和拉取请求可以构建及测试，不会切换仓库可见性、创建标签或上传 Release。

[First public beta / 首个公开测试版](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1) · [Verified release files / 已核验发布文件](validation/1.0.0-beta.1/8528d7d/README.md)

## 1. Confirm the source · 确认源码

- Require a clean, full checkout from `wudi341/LumaView`. Verify repository ID 1512732662, remote URLs, `main`, the reviewed SHA, branches, tags, open and closed pull requests, forks and recent activity.
- Follow the [security review](SECURITY-REVIEW.md). Check the release tree, identities and package contents again. Handle reports involving personal information and hosting-provider records privately. Never put raw exports in release assets.
- Verify current disclosure and contact routes. Recheck dependency advisories, supported platforms, [third-party notices](../THIRD_PARTY.md), fixture rights and the license in every package. Keep physical-device acceptance open until testing is recorded.
- Use the authorized prerelease identifier only. Do not tag a private acceptance build as stable. Do not rewrite a published tag or replace assets under a published version.

检查完整克隆、仓库编号、远端地址、分支与标签、评审提交和协作记录。按[安全复核](SECURITY-REVIEW.md)核对预发布源码、提交身份与成品。涉及隐私和托管平台记录的操作在私密环境中处理。复查披露渠道、依赖公告、图片来源与随包许可。仅使用已授权的预发布编号，不覆盖已发布标签和附件。

## 2. Verify the actual artifacts · 核对成品

Use the successful **Native desktop** push run for the exact reviewed commit. Require all three platform jobs and the separate **Repository audit** to pass. Download the three unmodified outer GitHub ZIP files into an otherwise empty directory. Each can be named after the GitHub artifact or `LumaView-VERSION-PLATFORM.zip`. Retain the outer ZIP bytes for digest verification.

```sh
python3 scripts/release_assets.py --run "$RUN_ID" --commit "$REVIEWED_SHA" \
  --archives "$ARCHIVES" --output "$NEW_OUTPUT"
(cd "$NEW_OUTPUT" && sha256sum -c SHA256SUMS.txt)
```

The script uses the GitHub CLI for read-only queries. It checks both workflows against the same main push revision, verifies the individual desktop jobs, and checks that the platform tests and repository scans actually ran. It then validates the outer digest, inner manifest, license payload, executable permissions and file layout. It refuses to overwrite an existing output directory. Check the logged application hashes against the native measurements and test the downloaded binaries independently. Use `shasum -a 256 -c SHA256SUMS.txt` on macOS. See [Windows verification](../packaging/README.md#verify-downloads).

同一提交应通过 Native desktop 三端构建与 Repository audit。脚本只读 GitHub，逐项确认三端测试与仓库扫描确实执行并通过。保留 GitHub 外层 ZIP 的原始字节供校验。脚本验证来源、摘要、许可、可执行权限与归档结构，仅向新目录输出。另对照测量程序的散列，实际运行下载文件。不同构建各自计算摘要，禁止套用旧校验表。

The [original private candidate](validation/1.0.0-beta.1/README.md) predates the separate audit workflow. Keep its original manifest for comparison. [Build a929dcc](validation/1.0.0-beta.1/a929dcc/README.md) has both workflow results and a separate manifest. A successful repository audit still leaves the server-side privacy check open.

[最初的私有候选包](validation/1.0.0-beta.1/README.md)早于独立审计工作流。保留原清单用于对照。[构建 a929dcc](validation/1.0.0-beta.1/a929dcc/README.md) 已通过两项工作流，并有独立清单。服务端隐私检查仍需单独完成。

## 3. Prerelease only · 仅限预发布

After the artifact, privacy and authorization checks, verify access with a signed-out request to the public repository. Point an annotated prerelease tag at the exact tested revision. Prepare a draft GitHub prerelease with the [bilingual release notes](releases/v1.0.0-beta.1.md). Attach only these files for the first beta.

完成成品与隐私核验并确认授权范围后，以未登录方式核对公开状态。带注释的测试版标签必须指向实际验收提交。使用双语说明创建预发布草稿。首次测试版只附下列文件。

- `LumaView-1.0.0-beta.1-macos-arm64.app.zip`
- `LumaView-1.0.0-beta.1-macos-arm64.dmg`
- `LumaView-1.0.0-beta.1-windows-x86_64-portable.zip`
- `LumaView-1.0.0-beta.1-windows-x86_64-setup.exe`
- `LumaView-1.0.0-beta.1-linux-x86_64.tar.gz`
- `SHA256SUMS.txt`

Check asset names, sizes and server digests before publishing. Use the prerelease flag, leave “latest” off and confirm the tag resolves to the tested commit. Download each file anonymously after publication and compare SHA-256 values again. Never include private backups, test logs, a standalone Windows EXE without notices, credential files or entire local output directories. No stable promotion without separate authorization and the [physical device checklist](ACCEPTANCE.en.md).

发布前复查服务器端文件名、长度和摘要。勾选预发布，不标记为最新正式版。公开后匿名重新下载逐项核对，并验证标签提交。严禁上传私密备份、测试日志、缺少许可的单独 EXE、凭据文件或整个输出目录。正式版需另行授权并完成[实体设备清单](ACCEPTANCE.md)。
