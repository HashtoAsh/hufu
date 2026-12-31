# 安全策略

> **English**: [security.en.md](security.en.md)

## 受支持的版本

| 版本 | 支持状态 |
|------|---------|
| 1.2.x  | ✅ |
| 1.1.x  | ⚠️ 仅接收高危安全修复（建议升级至 1.2.x） |
| 1.0.x  | ⚠️ 安全修复仅 backport 至 2026 年底 |
| < 1.0  | ❌ |

## 报告安全漏洞

**请勿在公开 GitHub Issue 中报告安全漏洞。**

如发现安全漏洞，请通过以下方式私密报告：

1. **GitHub Security Advisories**（推荐）：前往仓库 [Security](https://github.com/HashtoAsh/hufu/security) → [Report a vulnerability](https://github.com/HashtoAsh/hufu/security/advisories/new)
2. **邮件**：发送至 lianglike6@126.com，标题注明 `[SECURITY]`

### 报告内容建议

- 漏洞描述与影响范围
- 复现步骤（如适用）
- 建议的修复方案（如有）

### 响应流程

- **48 小时内**：确认收到报告
- **7 个工作日内**：评估漏洞严重性并回复处理计划
- **修复完成后**：发布安全更新并致谢（如报告者同意）

## 安全设计

- Ed25519 签名 + AES-256-GCM + Argon2id（OWASP 参数）
- 状态文件密钥由「设备身份 + 构建种子」派生，每台机器不同
- 私钥仅存母端（Argon2id 加密 `.lickey` 文件），客户端只配置公钥
- 完整审计报告：[安全审计清单.md](安全审计清单.md)
