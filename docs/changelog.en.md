# Changelog

> **中文版**: [changelog.md](changelog.md)

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/).

## [Unreleased]

## [1.1.0] - 2026-09-01

### Added
- `ActivateLicense` API — centralized issuing interface (idempotent)
- `VerifyLicense` changed to idempotent design
- Payload version upgraded to v1.2 (**breaking change**: v1.1 activation codes must be re-issued)
- Bilingual documentation: README.en.md + docs/en/ 9 English mirrors
- Third-party license notices (docs/third-party-licenses.md)
- cargo-deny license compliance configuration (deny.toml)
- GitHub Actions CI automated audit workflow (.github/workflows/deny.yml)
- Multi-language examples: C# / Python / Go / Node.js / Java / Delphi / Rust
- End-to-end integration tests (lic-e2e-tests)

### Changed
- Product officially named "Hufu (虎符)"
- README bilingual switch links (Chinese/English)
- Security fix: hardcoded state file key issue, changed to device identity derivation (SEC-02)
- Master CLI passphrase environment variable / --force re-issue / audit fingerprint / expiry and format validation
- Generator passphrase Zeroizing / CSPRNG

### Fixed
- All code review P0–P3 fixes completed
- Key storage and signing security hardening

### Security
- Ed25519 signatures + AES-256-GCM + Argon2id (OWASP parameters)
- Anti-forgery / anti-tampering / anti-replay / anti-rollback
- State file keys derived from "device identity + build seed", unique per machine

## [1.0.0] - 2026-08-26

### Added
- Initial release
- Core libraries: lic-crypto / lic-hwinfo / lic-license / lic-verify / lic-ffi
- Verification library: license_verify.dll (C ABI)
- Master CLI: license-master.exe
- Generator: Tauri desktop application
- C ABI exports: C# / Python / Go / Node.js / Java / Delphi / Rust call support
