# LumaView 开发约定

- 只在 LumaView 工作树开发。提交前核对 origin 与 main，保留用户修改，禁止强推。当前仓库私有，未经授权不发布或修改可见性。
- 使用 Rust Stable，提交 Cargo.lock。桌面应用使用 GPUI，保持离线、无遥测、只读原图。避免 unsafe、隐式 panic、大型依赖和 UI 线程解码。
- 模型与纯逻辑应能通过 `cargo test --no-default-features` 执行。处理不可信图片时验证尺寸、字节、溢出、帧数和失败路径。窗口关闭或请求被替换后不要写入过期结果。
- 提交前运行 `cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`。有界面改动时实际检查交互。里程碑检查 release 构建。
- 保持 README、架构、测试、路线与变更记录一致。实测值附平台、样本和计时边界。不能用编译结果推断图形验收。新增素材需原创或注明许可。
- 图形回归和压力测试只能在专用显示器会话中运行，使用生成的临时文件或仓库测试素材。打包验证应直接运行解压后的程序，记录构建提交、实际渲染范围及未覆盖项目。
