# 贡献指南

> **English**: [contributing.en.md](contributing.en.md)

感谢你对虎符项目的关注。以下是参与贡献的指引。

## 开发环境

- **Rust**：stable 工具链，MSVC 目标（Windows）
- **Node.js**：LTS（用于 Tauri 生成器前端）
- **Tauri CLI**：`cargo install tauri-cli` 或 `npm i -g @tauri-apps/cli`

## 构建

```powershell
# 全部测试
cargo test -p lic-crypto -p lic-hwinfo -p lic-license -p lic-verify -p lic-generator-core -p lic-ffi -p lic-e2e-tests -p license-master

# Release 产物（必须编译期内嵌安全边界变量）
$env:LIC_EMBED_PUBLIC_KEYS = 'key_001=<64位hex公钥>'
$env:LIC_EMBED_APP_ID      = 'your_app_id'
$env:LIC_STATE_SEED        = '<64位hex随机值>'
cargo build --release -p lic-ffi -p license-master -p license-generator
```

> `LIC_STATE_SEED`、`LIC_EMBED_PUBLIC_KEYS` 与 `.lickey` 私钥文件**严禁入库**。正式 Release 构建必须设置。

## 代码规范

- 通过 `cargo clippy -- -D warnings`
- 通过 `cargo fmt --check`
- 所有 crate 单元、FFI 与集成测试必须全部通过

## 提交规范

使用 [Conventional Commits](https://www.conventionalcommits.org/) 格式：

```
feat: 新增功能
fix: 修复问题
docs: 文档变更
style: 代码格式（不影响逻辑）
refactor: 重构
test: 测试相关
chore: 构建/工具链变更
```

## 安全问题

请勿在公开 issue 中报告安全漏洞。详见 [security.md](security.md)。

## 许可证

贡献的代码将在 [MIT License](../LICENSE) 下发布。
