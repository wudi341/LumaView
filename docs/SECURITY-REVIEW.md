# Security review · 安全复核

**2026-12-27 · 1.0.0-beta.1 · Public source, ongoing review / 源码公开，持续复核**

This is a scoped technical review. A clean scan cannot prove that a repository contains no sensitive information or that a decoder has no vulnerabilities. No private addresses, support records or raw account exports belong here.

本记录描述技术检查范围和已知限制。扫描通过不能保证不存在敏感信息或所有解码缺陷。仓库不保存私人邮箱、支持工单或原始账号导出文件。

## History · 版本历史

| Review | Result | 检查结果 |
| --- | --- | --- |
| Remote scope | One branch, no tags, pull requests, forks or releases at the initial review. The full clone was not shallow. | 初查仅 main，一个完整历史，无标签、PR、分叉或发布。 |
| Git integrity | Strict full fsck passed. The pre-beta baseline had 39 commits, 278 trees, 766 reachable file objects and 258 unique paths. No LFS pointers or submodules. | 严格完整性检查通过。基线 39 次提交、278 棵树、766 个可达文件对象、258 个路径，无 LFS 指针及子模块。 |
| Identity remediation | 38 commits had their author and committer addresses replaced with GitHub noreply. All 39 trees, messages, names, timestamps and the signed root commit were preserved. A fresh mirror and the branch API returned the sanitized history. Matching local reflog identities and obsolete objects were also cleaned. | 38 次提交的身份字段已脱敏。文件树、说明、姓名、时间和初始签名保留。新镜像及分支 API 验证通过，本地引用日志和旧对象也已清理。 |
| Credentials | Local Gitleaks 8.30.1 scanned full diffs, complete file objects, raw commit headers and paths. No reported secrets. A separate address check distinguished a reviewed third-party copyright notice. | 历史差异、完整对象、元数据及路径均在本地扫描。未报告凭据。上游版权署名单独核对。 |
| Binary material | The 23 distinct binary objects in the baseline were app icons, original codec fixtures, screen captures or renderer readbacks. Image metadata checks found no camera or GPS records. | 23 个二进制对象均为图标、测试素材、窗口或渲染回读图。未见相机或定位元数据。 |
| Retained build output | 26 prior run log archives and 101 artifacts were checked. All artifact SHA-256 values matched GitHub. No matches for the removed address in the inspected log content or package checks. | 核验历史 26 份日志归档和 101 个附件，SHA-256 全部吻合。日志内容和受检包未见原地址。 |

The artifact review covered ZIP and tar contents, filenames, text and metadata, plus targeted byte checks. It did not decompile or exhaustively unpack every executable, disk image or installer. Public source releases must use a fresh checkout with an explicit file list.

附件复查包括 ZIP、tar 内的文件、名称、文本、元数据和定向字节检查，未反编译或完整解包每个二进制、磁盘映像或安装器。对外分发必须使用全新检出和明确的文件清单。

**The current branch passed the identity audit. Hosting-service cleanup remains open.** A fresh mirror of the initial public revision contained 62 commits, 466 trees and 1,208 reachable blobs. All 124 author and committer fields used GitHub noreply addresses. Git integrity, full-diff and object scans passed. Rewriting a branch cannot guarantee erasure of previous metadata on a hosting service or in existing copies. See [GitHub’s guidance](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/removing-sensitive-data-from-a-repository).

**当前分支已通过身份检查，托管端清理仍在跟进。** 首次公开时，独立镜像包含 62 次提交、466 棵树和 1,208 个可达文件对象。124 个作者与提交者邮箱字段均为 GitHub noreply。Git 完整性、历史差异及原始对象扫描通过。改写分支无法保证清除托管服务或既有副本中的历史元数据。

Prior identity metadata is still accessible outside the current branch. We are tracking it privately with the hosting provider. The 26 affected workflow runs and their 101 online attachments were removed after a private backup. Each of those 127 endpoints then returned 404. Replacement builds were preserved. Do not post personal data, affected identifiers, raw logs or private support correspondence. Report problems via the [security policy](../SECURITY.md).

当前分支之外仍有历史身份元数据可被访问，已通过托管平台的私密渠道跟进。受影响的 26 次工作流及 101 个在线附件经私密备份后已删除，127 个接口逐一复查均返回 404。保留了替代构建。请勿公开个人信息、相关对象编号、日志原文或私密工单内容。发现问题请按[安全政策](../SECURITY.md)报告。

### Retained artifacts · 保留的构建附件

At the [first public beta](validation/1.0.0-beta.1/8528d7d/README.md), 45 retained Actions archives matched their recorded digests. Targeted scans of 643 entries, including nested packages, found no matches for the address representations or credential patterns tested. We checked 21 workflow log archives with 39 complete job logs. The hosted repository audit passed for the exact release revision. The six published files were downloaded again without signing in and matched the verified bytes.

[首个公开测试版](validation/1.0.0-beta.1/8528d7d/README.md)发布时，保留的 45 份 Actions 构建附件摘要均匹配。定向检查了含嵌套包在内的 643 项内容，未命中所测地址编码及凭据特征。另查 21 份工作流日志归档，覆盖 39 份完整作业日志。发布提交通过托管仓库审计。发布后以未登录方式重新下载六个文件，内容与已核验成品逐字节一致。

At the [5358352 verification](validation/1.0.0-beta.1/5358352/README.md), all 35 remaining workflow artifacts matched their GitHub SHA-256 digests. Local checks included filenames, ZIP and tar members, and targeted searches for the removed address and common credential signatures. No matches were reported. The tested candidate's installer and disk image were also compared against the portable ZIP and app ZIP. The artifact count is a snapshot. Future uploads and expired files change it.

验收构建 5358352 时，保留的 35 份工作流附件均与 GitHub 的 SHA-256 一致。检查了文件名、ZIP 与 tar 成员，并定向搜索原地址的多种编码和常见凭据特征，未报告命中。另将本次候选包的安装器、磁盘镜像与对应 ZIP 内的文件逐项比对。附件数量为检查时的记录，会随上传与到期而变化。

After the [a929dcc build](validation/1.0.0-beta.1/a929dcc/README.md), the same check covered all 40 retained artifacts. All 40 digests matched. The scan inspected 585 items including the outer archives, nested ZIP and tar files, package contents and measurements. It found no matches for ten representations of the address, the selected credential signatures or private workspace paths. A separate check of 165 files from 18 workflow log archives found no matching addresses or retired commit IDs. These checks leave the server-side review open.

[a929dcc 构建](validation/1.0.0-beta.1/a929dcc/README.md)后再次核验当时保留的全部 40 份附件，摘要均匹配。扫描覆盖 585 项，含外层归档、嵌套 ZIP 与 tar、包内文件和测量记录。原地址的十种表示形式、指定凭据特征以及私密工作区路径均未命中。另查 18 份工作流日志归档中的 165 个文件，未发现匹配的地址或旧提交编号。服务端清理仍待复查。

Earlier local test processes could inherit GitHub authentication variables from the developer shell. No use or transmission by the viewer was observed. The verification procedures now remove eight GitHub, Actions and build authentication variables before running local programs. Authenticated downloads remain separate. The isolated X11 format check observed local sockets and no IPv4 or IPv6 socket activity. This check covers the exercised paths only.

早期本地测试进程可能继承开发终端的 GitHub 认证变量，未发现查看器使用或传输这些变量。现将认证下载与程序运行分开，测试前清除八项相关认证变量。独立 X11 格式测试观察到本地套接字，未见 IPv4 或 IPv6 活动。此结论仅限实际运行过的路径。

## Dependency review · 依赖审查

**Hold earlier Linux builds.** A [newer RustSec snapshot](https://github.com/RustSec/advisory-db/commit/a2b2d223778c83426a56eee2f20ae3eb3127c50e) with 1,695 advisories supersedes the earlier audit below. It reports [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html) for zbus 5.19.0. In the Linux desktop graph, GPUI uses this version for the desktop portal and accessibility. A local D-Bus peer could interrupt the connection. The second copy, zbus 6.9.0, does not protect clients linked to 5.x. The default macOS arm64 and Windows x64 graphs do not include zbus 5.19.0. The a929dcc and local preloading Linux archives are historical evidence only. Do not distribute them. A replacement needs a fresh audit and desktop integration tests.

**暂停使用先前的 Linux 构建。** 更新公告库后，1,695 条公告中命中一项。Linux 桌面门户与无障碍功能仍经 GPUI 使用 zbus 5.19.0，本地 D-Bus 通信方可能中断连接。另一条依赖链中的 6.9.0 不能保护旧版本。macOS arm64 与 Windows x64 默认依赖树均不含此旧版。a929dcc 及本地预载版本的 Linux 归档仅用于复核历史记录，禁止分发。替代版本需重新审计并验证桌面集成。

### Linux desktop migration · Linux 桌面依赖更新

The [current inventory](validation/1.0.0-beta.1/dependencies.csv) includes two [in-tree adapters](../platform/linux/README.md). All targets combined now resolve a single transport, zbus 6.9.0 from crates.io. Only Linux uses it in the three default desktop trees. No RustSec advisory is ignored. The same 1,695-advisory snapshot reported zero known vulnerabilities and five unmaintained packages for the new lockfile. cargo-deny passed license and source checks. A new advisory can change the result.

当前依赖树含两个[本地适配包](../platform/linux/README.md)。所有目标合并后仅解析到 crates.io 的 zbus 6.9.0，三个默认桌面目标中仅 Linux 使用。没有跳过任何公告。同一份含 1,695 条公告的快照复核新锁文件，未发现已知漏洞，保留五项停止维护提醒。cargo-deny 许可与来源检查通过。后续公告仍需重新核验。

The [source check](../scripts/verify_sources.py) matched all 701 registry archive digests to the lockfile, then compared 36,344 cached files (950,500,811 bytes) to those archives without extracting them. The two MIT adapters are identified by version, location and a digest of their own files. Their source review is separate from checking registry checksums. See the [per-platform coverage](validation/1.0.0-beta.1/README.md#license-inventory--许可明细).

脚本逐个核对 701 份注册表归档与锁文件中的摘要，再以流式读取核对解包缓存的 36,344 个文件，共 950,500,811 字节，未见差异。两个本地 MIT 适配包通过版本、目录和文件集合散列识别，其源码与许可单独审核。

### Original dependency baseline · 原依赖基线

The [original lockfile inventory](https://github.com/wudi341/LumaView/blob/731cd1bfb03bc698b92b0d2c2e776b69f219404a/docs/validation/1.0.0-beta.1/dependencies.csv) contains 709 external packages. All 709 local crates.io archive hashes matched Cargo.lock. All 20 pinned GitHub license sources matched their local texts. The two remaining supplemental sources were checked against the pathfinder_geometry source headers and the Debian seahash package respectively. See [the distribution review](../THIRD_PARTY.md) for license choices, nested notices, source availability and the optional HEVC decoder.

锁文件包含 709 个外部包及 LumaView 本身，外部包全部来自 crates.io。逐一核对了 709 个归档的 SHA-256 及 20 个固定提交上的许可文本。另两处补充来源分别与 pathfinder_geometry 源文件头和 Debian seahash 包核对。[分发审查](../THIRD_PARTY.md)记录许可选择、嵌套版权、源码提供方式与可选 HEVC 解码器。

cargo-deny 0.22.3 passed license and source checks. cargo-audit 0.23.0 with the [RustSec snapshot](https://github.com/RustSec/advisory-db/commit/3efcfee55d810116c8a14adfd04077b56cf006b0) reported zero known vulnerabilities and five unmaintained transitive packages. These remain maintenance risks. Recheck releases of the upstream text, accessibility and desktop libraries before each release. The workflow uses current advisory data, so its result can change.

许可和来源检查通过。指定 RustSec 快照中没有命中已知漏洞，有五个停止维护的间接依赖。每次发布前需要跟进字体、辅助功能和桌面集成上游。CI 使用当时的公告库，结果可能变化。

| Dependency | Advisory |
| --- | --- |
| paste 1.0.15 | [RUSTSEC-2024-0436](https://rustsec.org/advisories/RUSTSEC-2024-0436.html) |
| ttf-parser 0.25.1 | [RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192.html) |
| zbus_names 4.3.5 | [RUSTSEC-2026-0371](https://rustsec.org/advisories/RUSTSEC-2026-0371.html) |
| zvariant 5.15.1 | [RUSTSEC-2026-0370](https://rustsec.org/advisories/RUSTSEC-2026-0370.html) |
| zvariant_derive 5.15.1 | [RUSTSEC-2026-0372](https://rustsec.org/advisories/RUSTSEC-2026-0372.html) |

The [target tree comparison](validation/1.0.0-beta.1/README.md#license-inventory--许可明细) separates the five lockfile warnings from the default build graphs. All three targets reach ttf-parser through GPUI. The Linux accessibility data model still uses zbus_names and zvariant through atspi-common and the zvariant_derive procedural macro through zvariant. No default normal tree contains paste. All five remain covered by the lockfile audit. Replacing a transitive package requires a compatible upstream change and platform testing.

按目标交叉核对后，三端默认常规依赖树均经 GPUI 引入 ttf-parser。Linux 无障碍数据模型仍经 atspi-common 引入 zbus_names 和 zvariant，后者使用 zvariant_derive 过程宏。三端默认常规树均未出现 paste。锁文件审计继续保留全部五条维护状态提醒。替换间接依赖需核实上游兼容性并重新做平台验证。

## Recheck · 复查

Use a full, up-to-date clone. Compare advertised remote refs with fetched refs before auditing. Run the staged variant only in a working tree with your own noreply identity configured. The Python check reviews raw identities, ref names, commit and tag text, tree entry names, text, binary strings and NUL-separated ASCII addresses. It flags submodules for separate review. Check compressed metadata, embedded paths and attribution separately. Gitleaks and the address check are complementary.

The staged check also inspects display names before the next commit. The development scanner checks common escapes for the address separator, including percent encoding, numeric HTML entities, character escapes and the full-width symbol. It also handles NUL-interleaved bytes. This is a limited check for common representations. Multiple layers, arbitrary encodings and compressed data still require review.

使用最新的完整克隆，先比对远端公布的引用与本地已取回的引用。在使用个人 noreply 身份的工作树中增加暂存区检查。Python 检查原始身份、引用名、提交和标签文本、目录项名称、文本、二进制字符串和空字节分隔的 ASCII 邮箱，同时标记需单独审查的子模块。压缩元数据、内嵌路径与来源仍需另行核对。

提交前额外核对作者与提交者的显示名。开发版扫描器也检查邮箱分隔符常见的百分号编码、HTML 数字实体、字符转义及全角写法，覆盖间插空字节的数据。多层编码、其他字符集和压缩内容仍需另行核对。

At [6833d5c](https://github.com/wudi341/LumaView/commit/6833d5c8c2b928470683be55c8dc9f5a93b3d0c3), an independent mirror contained 45 commits, 334 trees and 919 blobs, including 28 binary objects. Gitleaks reported no findings across full diffs or the object export. The 22 PNG objects had no text or EXIF chunks. One nine-byte sequence in the compressed pixel data of the viewer screenshot resembled an address. The scanner recognizes the SHA-256 of this reviewed file and the upstream seahash notice. A modified file receives a full scan.

独立镜像在上述提交处共有 45 次提交、334 棵树、919 个文件对象，其中 28 个为二进制。完整差异和导出对象的 Gitleaks 扫描均无报告。22 个 PNG 对象均未发现文本或 EXIF 数据块。一张截图的压缩像素中有 9 个字节形似地址。脚本按完整 SHA-256 识别该截图和已复核的 seahash 版权声明，文件有任何修改都会重新扫描。

```sh
git ls-remote --refs origin
git fsck --full --strict
python3 scripts/audit_history.py
python3 scripts/audit_history.py --staged
gitleaks git --redact=100 --ignore-gitleaks-allow --log-opts='--all --full-history -m' --max-archive-depth=3 .
cargo fetch --locked
python3 scripts/verify_sources.py
cargo deny --locked check licenses sources
cargo audit --file Cargo.lock
```

Do not print scan matches to shared CI logs, upload working directories or reuse build credentials in program tests. Prereleases require a reviewed source tree, passing native jobs, verified packages and explicit release authorization. Stable additionally requires [physical device acceptance](ACCEPTANCE.en.md).

扫描命中内容不写入共享日志。禁止上传整个工作目录或把构建凭据传给被测程序。预发布前须审查源码、通过原生作业、核验成品并确认发布授权。正式版还需完成[实体设备验收](ACCEPTANCE.md)。
