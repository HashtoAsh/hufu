# Changelog

English / [中文](CHANGELOG.zh.md)

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/).

## [Unreleased]

## [1.1.0] - 2026-09-01

### Added
- `ActivateLicense` API — 母端集中签发接口（幂等）
- `VerifyLicense` 改为幂等设计
- 载荷版本升级至 v1.2（**破坏性变更**：v1.1 激活码需重新签发）
- 双语文档体系：README.en.md + docs/en/ 9 篇英文镜像
- 第三方许可声明（THIRD-PARTY-LICENSES.md / .zh.md）
- cargo-deny 许可证合规配置（deny.toml）
- GitHub Actions CI 自动审计工作流（.github/workflows/deny.yml）
- 多语言调用示例：C# / Python / Go / Node.js / Java / Delphi / Rust
- 端到端集成测试（lic-e2e-tests）

### Changed
- 产品正式定名为「虎符（Hufu）」
- README 多语言切换链接（中/英）
- 安全修复：状态文件密钥硬编码问题，改为设备身份派生（SEC-02）
- 母端 CLI 口令环境化 / --force 重发 / 审计指纹 / 过期与格式校验
- 生成器口令 Zeroizing / CSPRNG

### Fixed
- 代码评审 P0–P3 全部修复完成
- 密钥存储与签发安全性加固

### Security
- Ed25519 签名 + AES-256-GCM + Argon2id（OWASP 参数）
- 防伪造 / 防篡改 / 防重放 / 防回滚
- 状态文件密钥由「设备身份 + 构建种子」派生，每台机器不同

## [1.0.0] - 2026-08-26

### Added
- 初始版本
- 核心库：lic-crypto / lic-hwinfo / lic-license / lic-verify / lic-ffi
- 验证库：license_verify.dll（C ABI）
- 母端 CLI：license-master.exe
- 生成器：Tauri 桌面应用
- C ABI 导出：C# / Python / Go / Node.js / Java / Delphi / Rust 调用支持
