# Security Policy

> **中文版**: [security.md](security.md)

## Supported Versions

| Version | Supported |
|---------|-----------|
| 1.2.x   | ✅ |
| 1.1.x   | ⚠️ Critical security fixes only (upgrade to 1.2.x recommended) |
| 1.0.x   | ⚠️ Security fixes backported until end of 2026 |
| < 1.0   | ❌ |

## Reporting a Vulnerability

**Do not report security vulnerabilities in public GitHub Issues.**

If you discover a security vulnerability, please report it privately via:

1. **GitHub Security Advisories** (recommended): Go to [Security](https://github.com/HashtoAsh/hufu/security) → [Report a vulnerability](https://github.com/HashtoAsh/hufu/security/advisories/new)
2. **Email**: Send to lianglike6@126.com with subject `[SECURITY]`

### Suggested Report Content

- Vulnerability description and scope of impact
- Steps to reproduce (if applicable)
- Suggested fix (if any)

### Response Process

- **Within 48 hours**: Acknowledge receipt of the report
- **Within 7 business days**: Assess severity and reply with a remediation plan
- **After fix is complete**: Publish security update and credit the reporter (if agreed)

## Security Design

- Ed25519 signatures + AES-256-GCM + Argon2id (OWASP parameters)
- State file keys derived from "device identity + build seed", unique per machine
- Private keys stored only on the issuing side (Argon2id-encrypted `.lickey` files); clients hold public keys only
- Full audit report: [security-audit.md](en/security-audit.md)
