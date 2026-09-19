# 更新日志

> **English**: [changelog.en.md](changelog.en.md)

本文件记录项目的所有重要变更，格式遵循 [Keep a Changelog](https://keepachangelog.com/)。

## [未发布]

## [1.2.1] - 2026-09-02

### 修复
- **修复 v1.2.0 编译错误**：`lib.rs` 中 `SignedLicense` 被私有 `use` 与 `pub use` 重复导入，触发 E0252，导致 v1.2.0 无法编译
- 修复 `wrong_app_rejected` 测试误用不存在的 `PublicKey::as_bytes()`（正确方法为 `to_bytes()`）

### 变更
- workspace 版本号 1.1.0 → 1.2.1，与 tag 对齐（此前 v1.2.0 tag 下 crate 版本仍为 1.1.0）

## [1.2.0] - 2026-09-02

### 新增
- `LicenseConfig.app_id` — 可选的产品标识校验，验签通过后比对 `license.app` 字段，防止其它产品的激活码在本产品使用（D-03）
- `VerifyError::WrongApp` — 产品标识不匹配专用错误变体
- `LicenseConfig::from_embedded_only()` — 仅使用编译期内嵌公钥构造配置，release 构建推荐入口（D-01）
- re-export `lic_license::SignedLicense`，下游无需直接依赖 `lic-license`（D-10）
- `PublicKeyRegistry::is_empty()` — 空注册表检查
- `Verifier::from_config()` 空注册表直接返回 `ConfigError`，fail-closed（D-01）
- 模块文档扩展为完整集成指南：公钥格式、来源优先级、Release 强制项、异步宿主注意事项

### 变更
- `from_env()` 公钥来源优先级注释显式化：env（高）> 内嵌（低），同名 kid 先到先得

### 修复
- 修复 `VerifyError` 缺少 `From<ConfigError>` 实现导致 `Verifier::from_config` 编译失败

### 安全
- app_id 校验放在验签之后，防止未验签就泄露期望值构成 oracle

## [1.1.0] - 2026-09-01

### 新增
- `ActivateLicense` API — 母端集中签发接口（幂等）
- `VerifyLicense` 改为幂等设计
- 载荷版本升级至 v1.2（**破坏性变更**：v1.1 激活码需重新签发）
- 双语文档体系：README.en.md + docs/en/ 9 篇英文镜像
- 第三方许可声明（docs/third-party-licenses.md）
- cargo-deny 许可证合规配置（deny.toml）
- GitHub Actions CI 自动审计工作流（.github/workflows/deny.yml）
- 多语言调用示例：C# / Python / Go / Node.js / Java / Delphi / Rust
- 端到端集成测试（lic-e2e-tests）

### 变更
- 产品正式定名为「虎符（Hufu）」
- README 多语言切换链接（中/英）
- 安全修复：状态文件密钥硬编码问题，改为设备身份派生（SEC-02）
- 母端 CLI 口令环境化 / --force 重发 / 审计指纹 / 过期与格式校验
- 生成器口令 Zeroizing / CSPRNG

### 修复
- 代码评审 P0–P3 全部修复完成
- 密钥存储与签发安全性加固

### 安全
- Ed25519 签名 + AES-256-GCM + Argon2id（OWASP 参数）
- 防伪造 / 防篡改 / 防重放 / 防回滚
- 状态文件密钥由「设备身份 + 构建种子」派生，每台机器不同

## [1.0.0] - 2026-08-26

### 新增
- 初始版本
- 核心库：lic-crypto / lic-hwinfo / lic-license / lic-verify / lic-ffi
- 验证库：license_verify.dll（C ABI）
- 母端 CLI：license-master.exe
- 生成器：Tauri 桌面应用
- C ABI 导出：C# / Python / Go / Node.js / Java / Delphi / Rust 调用支持
