# LumaView contributor instructions · 开发约定

## English

- Work only in the intended LumaView checkout. Check remotes and the current branch. Preserve other people's changes. Do not rewrite published history or force-push without explicit, task-specific authorization.
- Use your GitHub noreply identity. Run `python3 scripts/audit_history.py --staged` in a full clone before committing. Never commit credentials, raw account exports or private migration files. Keep private follow-up out of public issues, commits and logs. Repository visibility changes require explicit owner approval.
- Use Rust Stable, GPUI and a locked dependency graph. Keep app behavior offline and originals read-only. Validate untrusted input before allocating. Keep heavy decoding off the UI thread and reject superseded work.
- Run the [contributor checks](CONTRIBUTING.md) and document exact results. Update both languages, testing limits, screenshots and notices where applicable. For benchmarks use identical inputs and timing boundaries. Never flush the host-wide page cache.
- Use isolated graphical sessions. The native test harness operates the clipboard. GUI automation on Windows must target only the test process on a disposable runner. Never enable the test harness or the optional HEVC decoder in distributed packages.
- Verify artifact provenance and contents separately from device acceptance. Never pass GitHub credentials to the programs under test. New Python launchers should use tool_env.run_local at their CLI boundary. Keep the authenticated download and verification step separate. A beta is not stable approval. No stable release without explicit authorization and physical-device acceptance.
- Use separate Cargo target directories for experiments built from different source copies of the same package. Check the generated dependency files for the viewer and measurement tools before attributing results to a revision.
- For Linux desktop dependency changes run the [adapter tests](platform/linux/README.md) in addition to the default workspace member. Check all resolved transport versions, the local licenses and the target inventory. Preserve upstream notices and keep the patch removal instructions current.

## 简体中文

- 只在 LumaView 工作树开发。提交前核对 origin 与 main，保留用户修改，禁止强推。涉及隐私的后续处理仅限私密渠道。更改可见性须经所有者明确授权。历史重写或强推仅限用户针对具体操作另行授权的情况。不要自行发布稳定版。
- 新提交使用 GitHub noreply 隐私邮箱。推送前核对作者、提交者、提交说明和暂存文件。禁止将个人地址、原始工单、凭据、原始 Actions 元数据或旧历史备份提交到仓库。
- 使用 Rust Stable，提交 Cargo.lock。桌面应用使用 GPUI，保持离线、无遥测、只读原图。避免 unsafe、隐式 panic、大型依赖和 UI 线程解码。
- 模型与纯逻辑应能通过 `cargo test --no-default-features` 执行。处理不可信图片时验证尺寸、字节、溢出、帧数和失败路径。窗口关闭或请求被替换后不要写入过期结果。
- 提交前运行 `cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`。有界面改动时实际检查交互。里程碑检查 release 构建。
- 保持 README、架构、测试、路线与变更记录一致。实测值附平台、样本和计时边界。不能用编译结果推断图形验收。新增素材需原创或注明许可。
- 图形回归和压力测试只能在专用显示器会话中运行，使用生成的临时文件或仓库测试素材。打包验证应直接运行解压后的程序，记录构建提交、实际渲染范围及未覆盖项目。
- 冷启动测试仅对可执行文件和测试图片的临时副本使用文件页缓存建议，并检查实际驻留页。禁止为跑分清空整机缓存。
- 安装回归只在 GitHub 托管的临时 Windows 运行器上执行。显式指定 LumaView 打开测试图片，检查安装前后默认应用一致。macOS 以只读方式挂载测试 DMG，检查结束后卸载镜像。
- `native-session` 仅用于独立的图形回归。该程序会读写剪贴板，只在可丢弃的图形会话中运行。发布构建不得启用此特性，格式、Clippy、编译与打包步骤分开检查。
- 持续浏览测试应分别检查窗口标题和画面内容，核对生成的临时图库在运行前后的文件散列。做耗时对照时避免并发编译与其他负载，保留慢样本。区分窗口像素、平台帧回调和物理屏幕。
- Windows 系统对话框测试必须限于托管临时桌面和刚刚启动的测试进程。只操作经 PID 确认的原生文件选择框，不向其他程序发送输入。
- 修改快速切图或显示比例时，同时验证预览响应和静止后的完整细节。原生比例的渲染回读与 GPUI 测试接口覆盖的比例要分开报告。
- 同名包的不同源码副本应隔离 Cargo 构建目录。归档性能与验收结果前，核对查看器、测量程序的依赖文件，确认引用的是受测版本。
- 对照旧版程序前先核实目标仓库、提交和原始归档 SHA-256。只从可信的本仓库构建取样，下载步骤与执行步骤分开，不将 GitHub 凭据传给被测程序。新增 Python 启动脚本在入口使用 tool_env.run_local 过滤构建、Git 和 Actions 认证变量。
- 打包前执行 `cargo deny --locked check licenses sources` 和 `python3 -m unittest discover -s scripts`。核对 `--build-info`，分发版不得启用 `heic` 或 `native-session`。变更依赖时复核嵌套许可、随包源码义务、目标平台数量和第三方声明。
- 修改 Linux 桌面依赖时额外运行[适配层测试](platform/linux/README.md)。核对所有 D-Bus 传输库版本、本地许可及三端清单，保留上游版权与移除补丁的条件。默认成员的测试不含两个 Linux 包。
