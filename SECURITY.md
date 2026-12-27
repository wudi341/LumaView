# Security policy · 安全政策

[English](#english) · [简体中文](#简体中文)

## English

We investigate reports against the current `main` branch and [v1.0.0-beta.1](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1). Older internal builds receive no separate fixes. There is no stable release yet.

### Report privately

1. On the repository's **Security** tab, choose **Report a vulnerability** if offered. GitHub sends the report to the project privately. Please avoid public issues, discussions and pull requests for undisclosed security problems.
2. If the button is unavailable, request a private channel from the maintainer. You can open a plain issue titled “Private contact requested” with no other identifying information or technical details. Wait for the maintainer to confirm a private channel before sending any details.
3. Include the build version, OS, observed impact, minimal reproduction steps and whether the problem reproduces offline. Share an independently generated, non-personal test input only when safe. Describe large or sensitive cases before sending files.

Please omit private photos, EXIF or GPS data, usernames, full paths, clipboard data, tokens, passwords and unrelated logs. A vulnerability report should never require access to your account. Coordinate publication after maintainers have investigated and a fix or mitigation is available.

### What to report

Examples include a file that bypasses the decoder's resource limits, an SVG reading outside the document, unexpected network access, modification of an original, leakage of local history, an installation or update that changes an unrelated file, and an artifact hash mismatch. Stop using a suspect binary. Preserve its filename and SHA-256 for investigation.

The viewer does not intentionally connect to the internet or transmit analytics. OS file dialogs, clipboard managers, network-mounted folders and cloud-backed files can involve external services controlled by your system. Keep platform protections enabled. See [distribution terms](THIRD_PARTY.md) and the [scope of the pre-release review](docs/SECURITY-REVIEW.md).

## 简体中文

我们优先核查当前 `main` 分支和 [v1.0.0-beta.1](https://github.com/wudi341/LumaView/releases/tag/v1.0.0-beta.1) 中的安全问题。旧内部版本不单独维护。目前尚无正式稳定版。

### 私下报告

1. 若仓库 **Security** 页面提供 **Report a vulnerability**，请使用该入口向维护者私下报告。尚未披露的漏洞请勿提交到公开议题、讨论或拉取请求。
2. 若入口不可用，可只创建标题为“请求私密联系方式”的普通议题，正文不附个人信息、问题类型或任何技术细节。等待维护者确认私密渠道后，再发送具体内容。
3. 请附版本、系统、实际影响、最小复现步骤和离线复现结果。仅在安全时提供独立生成、不含个人信息的最小样本。涉及超大文件或敏感内容时先描述现象。

请移除私人照片、EXIF、定位、用户名、完整路径、剪贴板内容、口令、令牌和无关日志。无需向任何人提供账号访问权。请与维护者协商披露时间，留出调查、修复或缓解的机会。

### 报告范围

包括绕过解码资源限制、SVG 访问外部文件、意外联网、改写原图、最近记录泄露、安装或更新影响无关文件以及下载校验不符。发现可疑程序请停止使用，保留文件名与 SHA-256 供复查。

查看器没有主动联网和分析上报功能。系统文件面板、剪贴板管理器、网络挂载和云端文件仍可能使用系统配置的服务。请保留平台安全保护。另见[分发条款](THIRD_PARTY.md)和[预发布审查范围](docs/SECURITY-REVIEW.md)。
