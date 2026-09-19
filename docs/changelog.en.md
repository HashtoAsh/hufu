# Changelog

> **中文版**: [changelog.md](changelog.md)

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/).

## [Unreleased]

## [1.2.1] - 2026-09-02

### Fixed
- **Fixed v1.2.0 compile error**: `SignedLicense` was both privately `use`d and `pub use`d in `lib.rs`, triggering E0252 and making v1.2.0 uncompilable
- Fixed the `wrong_app_rejected` test using the non-existent `PublicKey::as_bytes()` (correct method is `to_bytes()`)

### Changed
- Workspace version 1.1.0 → 1.2.1, now aligned with the tag (previously the v1.2.0 tag still carried crate version 1.1.0)

## [1.2.0] - 2026-09-02

### Added
- `LicenseConfig.app_id` — optional product identifier validation, compares `license.app` after signature verification (D-03)
- `VerifyError::WrongApp` — dedicated error variant for product mismatch
- `LicenseConfig::from_embedded_only()` — construct config from compile-time embedded keys only, recommended for release builds (D-01)
- Re-export `lic_license::SignedLicense`, downstreams no longer need direct `lic-license` dependency (D-10)
- `PublicKeyRegistry::is_empty()` — empty registry check
- `Verifier::from_config()` returns `ConfigError` on empty registry (fail-closed)
- Module docs expanded into integration guide: key format, priority, release requirements, async host notes

### Changed
- `from_env()` public key source priority comments made explicit: env (high) > embedded (low)

### Fixed
- Missing `From<ConfigError>` impl for `VerifyError` causing `Verifier::from_config` compile failure

### Security
- app_id check placed after signature verification to prevent oracle leak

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
