# Changelog

> **中文版**: [changelog.md](changelog.md)

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/).

## [Unreleased]

### Security
- **Fixed the trusted public key being overridable through a runtime environment variable (high severity)**: `crates/ffi/src/globals.rs` previously used `LicenseConfig::from_env()` in release builds where runtime `LIC_VERIFY_KEYS` overrode compile-time `LIC_EMBED_PUBLIC_KEYS`. An attacker could inject their own public key under the **same kid** and self-sign licenses. Now closed: release FFI strictly uses `from_embedded_only()`, and `LIC_VERIFY_KEYS` / `LIC_VERIFY_APP_ID` are compiled out in release builds (retained only in debug builds for local testing)
- **Fixed a heap buffer over-read UB in `VerifyLicenseFile` (high severity)**: `crates/ffi/src/lib.rs` passed a non-NUL-terminated Rust `String::as_ptr()` directly to `VerifyLicense` (`CStr::from_ptr`), reading past the heap allocation and risking spurious verification failures or segfaults; `VerifyLicenseFile` now calls the safe Rust `&str` verification path directly
- **Fixed a multi-threaded split-brain race in FFI `with_verifier` (high severity)**: `globals.rs` previously took the singleton `Verifier` out to `None` while releasing the mutex during verification, causing concurrent threads to re-initialize duplicate `Verifier` instances, allow multiple concurrent `ActivateLicense` calls with the same key to succeed (bypassing replay protection), and clobber `state.bin`; hardware collection now runs outside the lock while verification and state persistence are strictly serialized inside the lock, verified by an 8-thread concurrent activation regression test
- **Fixed stepwise clock-rollback bypass (medium severity)**: `StateManager::advance` previously overwrote `last_verified` with `now`, allowing an attacker to step the clock backward by less than the 7-day tolerance repeatedly to extend expired licenses indefinitely; `last_verified` now tracks a monotonic high-water mark `max(last_verified, now)` and verifies the on-disk `monotonic_counter` against older `state.bin` snapshot rollbacks
- **Hardened keyfile zeroization and `kid` validation**: `lic-generator-core` now wraps derived keys and plaintext key buffers in `Zeroizing` across all early-error return paths; `validate_kid` rejects empty values, leading/trailing whitespace, `=`, `;`, whitespace, control characters, leading `.`, `..`, `/`, `\`, and `:` (blocking path traversal), and `MasterService::unlock` validates `kid` before opening `.lickey`
- **Final audit hardening**: capped runtime `LIC_VERIFY_IAT_SKEW_SECS` / `LIC_VERIFY_ROLLBACK_TOLERANCE_SECS` at 30 days (preventing `u64::MAX` from disabling time/rollback checks); added `sync_all()` to `atomic_write`, `.tmp` cleanup on failure, and removed the non-atomic `std::fs::write` fallback; added byte-by-byte ASCII hex validation to the compile-time `LIC_STATE_SEED` assertion; filtered all-zero/all-`F` placeholders for macOS `IOPlatformUUID`; replaced `as c_int` in `GetLastErrorMsg` with `c_int::try_from`

### Changed
- **Security boundaries are now always embedded at compile time**: `LIC_EMBED_PUBLIC_KEYS` (keys), `LIC_EMBED_APP_ID` (product id, new), and `LIC_STATE_SEED` (state seed) take compile-time values only in release builds; operational settings (`LIC_VERIFY_STATE_DIR`, time tolerances) remain runtime-configurable
- The product identifier moved from runtime `LIC_VERIFY_APP_ID` to compile-time **`LIC_EMBED_APP_ID`** (runtime override honoured in debug builds only)
- `LicenseConfig::from_env()` semantics adjusted: identical to `from_embedded_only()` in release; runtime overrides enabled in debug builds only
- Windows disk collection now sorts drives deterministically by `DeviceID`, prefers non-USB fixed physical disks, and filters extended SMBIOS/OEM placeholder strings (e.g., `"Default string"`, all-zero / all-F UUIDs)
- **Switched license to `MITNC-1.1` (`LicenseRef-MITNC-1.1` · MIT + No Capture / No Claude)**: free to use, excluding entities that enforce asymmetric research restrictions or VIP gating; switched all 10 `Cargo.toml` manifests to `license-file = "LICENSE"` and synced `README.md`, `README.en.md`, `docs/contributing*.md`, `docs/third-party-licenses*.md`, and `deny.toml`
- Made the GitHub repository (`https://github.com/HashtoAsh/hufu`) officially public (`PUBLIC`)
- Process-level `OnceLock` caching for `state_key()` avoids repeated registry reads on every verification

### Added
- **Zero-dependency cross-platform hardware collection (Linux & macOS, fail-closed)**: implemented Linux (`/sys/class/dmi/id` / `dmidecode` / `/etc/machine-id` + `/sys/block` / `lsblk`) and macOS (IOKit `ioreg` `IOPlatformExpertDevice` + `IOBlockStorageDevice` / `system_profiler`) hardware collectors plus macOS `IOPlatformUUID` derivation in `state_key`
- Security & concurrency regression tests: `embedded_only_ignores_runtime_env`, `operational_env_still_honoured`, `app_id_none_skips_check`, `stepwise_clock_rollback_blocked`, `state_file_counter_rollback_detected`, `verify_license_file_and_error_codes_end_to_end`, `concurrent_activate_allows_exactly_one_winner`
- `LIC_EMBED_APP_ID` compile-time variable: enforces payload `app` matching after signature verification (unset means no check, backward compatible)
- One-click `kid=hex` compile-time config copy button in the Tauri Generator UI

### Fixed
- **Fixed the product identifier check being inert**: wired `LIC_EMBED_APP_ID` into configuration loading so `LicenseConfig.app_id` is actively enforced
- **Fixed blank tab switching and Tauri v2 clipboard in the Generator GUI**: `apps/generator/dist/index.html` marked `#page-issue` and `#page-verify` with `hidden`, which `main.js` never cleared when toggling `.active`, rendering both tabs blank; updated tab switching, adapted `window.__TAURI__.clipboardManager`, and enforced fail-closed non-empty board dimension and past-expiration checks in the Generator backend
- **Fixed runtime failure in `examples/rust-master`**: corrected the 33-character disk hex typo to a valid 32-character hex digest
- **Fixed 64-bit pointer truncation risk in `examples/python` and added non-interactive CLI support across language examples**: declared explicit `ctypes` `argtypes`/`restype`, fixed the Go Wiki `syscall.UTF16PtrFromString` UTF-16 encoding bug and unsigned return-length check, and added CLI argument support to Python / Node.js / C# / Go / Java examples
- **Fixed FFI error-code mapping and unwind safety**: replaced fragile substring matching (`err_to_code_from_str`) with structural `VerifyError` matching and wrapped all `extern "C"` entry points in `catch_unwind`
- **Fixed Master CLI mutual-exclusion expiry validation and `verify` state-directory race**: enforced mutual exclusion across `--exp` / `--days` / `--never` (rejecting `--days 0`), isolated verification state per `keys_dir`, and aligned `apps/master` & `apps/generator` versions to `1.2.1`
- **Fixed undeclared test dependency in `lic-ffi` and CI coverage**: replaced undeclared `rand` in `crates/ffi/src/lib.rs` tests with stdlib unique temp dir generation; added `lic-e2e-tests` to `.gitee/workflows/ci.yml` `clippy` checks

### Documentation
- Added the missing Section 10 ("Configuration Management") to `docs/en/technical-design.md`, corrected `.lickey` 12-byte magic offset tables, fixed `-p lic-ffi` build commands, updated key-rotation instructions, and synchronized bilingual docs
- Clarified that **the `app` identifier must never change once released** (signature-covered); multi-product setups should use a dedicated key pair per product as primary cryptographic isolation, with `app` check as defence in depth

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
