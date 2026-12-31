# Hufu (虎符): Offline License-Key Verification System for Desktop Software

English / [中文](README.md)

**Hufu** is a fully offline, zero-dependency, cross-language license-key verification system that provides **one-machine-one-key** activation for locally installed desktop software, preventing casual copying.

- **Verification library**: a single `.dll/.so/.dylib` exposing a **C ABI**, with zero runtime dependencies — callable from C# / Python / Go / Node.js / Java / Delphi / Rust and more.
- **Generator**: a Tauri desktop app for admins to issue license keys (key management / issuing / verification test).
- **Master CLI**: a hardened command-line tool for centralized issuing — passphrase protection, duplicate-issue guard, audit log.
- **Security**: Ed25519 signatures + AES-256-GCM + Argon2id (OWASP parameters) for anti-forgery, anti-tampering, anti-replay and rollback protection.

## Repository Layout

```
├── crates/            # Core libraries (workspace members)
│   ├── crypto/        #   Ed25519 / AES-256-GCM / Argon2id
│   ├── hwinfo/        #   Hardware-code collection (motherboard + disk)
│   ├── license/       #   License payload & codec
│   ├── verify/        #   Verification engine (signature/rollback/replay)
│   ├── ffi/           #   C ABI exports (license_verify.dll)
│   ├── generator-core #   Key storage & issuing
│   └── e2e-tests/     #   End-to-end integration tests
├── apps/
│   ├── generator/     # Tauri desktop generator app
│   └── master/        # Master issuing CLI (license-master.exe)
├── examples/          # Multi-language examples (C#/Python/Go/Node/Java/Delphi/Rust)
├── docs/              # Documentation (Chinese; English mirrors under docs/en/)
└── dist-release/      # Release artifacts (binaries + docs + examples + checksums)
```

## Build & Test

Requires the Rust toolchain (stable, MSVC target):

```bash
# All unit, FFI, and E2E tests
cargo test -p lic-crypto -p lic-hwinfo -p lic-license -p lic-verify -p lic-generator-core -p lic-ffi -p lic-e2e-tests -p license-master

# Release artifacts
cargo build --release -p lic-ffi -p license-master -p license-generator
```

> **Release builds — mandatory reading (security boundaries are always embedded at compile time)**: a release build **must** set all three variables below; runtime environment variables never take part in trust decisions:
>
> | Variable | Purpose | Consequence if missing |
> |---|---|---|
> | `LIC_EMBED_PUBLIC_KEYS` | Trusted public keys (`kid=hex64`); the **only** source in release | Config construction fails; activation unusable |
> | `LIC_EMBED_APP_ID` | Product identifier, compared against the license `app` field | No check; no cross-product protection |
> | `LIC_STATE_SEED` | State-key derivation seed (64-char hex) | **Compile-time assertion failure** |
>
> ```powershell
> $env:LIC_EMBED_PUBLIC_KEYS = 'key_001=<64-char hex>'
> $env:LIC_EMBED_APP_ID       = 'yreg_warehouse'
> $env:LIC_STATE_SEED         = '<64-char hex random value>'
> cargo build --release -p lic-ffi -p license-master -p license-generator
> ```
>
> **Why public keys must not come from runtime environment variables**: any local user can set environment variables. If the key source were runtime-readable, an attacker could inject their own key under the same kid and self-sign licenses, making the embedded trust root worthless (reproduced in practice and now closed). `LIC_VERIFY_KEYS` / `LIC_VERIFY_APP_ID` therefore **only take effect in debug builds**.
>
> `LIC_STATE_SEED` must stay stable once chosen, and none of the three variables may be committed.
>
> The repository no longer ships a crates-source mirror config; contributors behind restricted networks may configure a mirror at the user level (`~/.cargo/config.toml`, e.g. rsproxy.cn).

## Documentation

| Document | Purpose |
|----------|---------|
| [docs/en/user-guide.md](docs/en/user-guide.md) | Generator GUI — admin & end-user guide |
| [docs/en/master-guide.md](docs/en/master-guide.md) | Master CLI — centralized issuing admin guide |
| [docs/en/master-api-spec.md](docs/en/master-api-spec.md) | Master integration specification |
| [docs/en/api.md](docs/en/api.md) | C ABI + Rust API reference |
| [docs/en/integration.md](docs/en/integration.md) | Per-language integration guide |
| [docs/en/requirements.md](docs/en/requirements.md) | Requirements |
| [docs/en/technical-design.md](docs/en/technical-design.md) | Technical design |
| [docs/en/security-audit.md](docs/en/security-audit.md) | Security audit checklist |
| [docs/en/wiki.md](docs/en/wiki.md) | Integration wiki |
| [docs/changelog.en.md](docs/changelog.en.md) | Changelog |
| [docs/contributing.en.md](docs/contributing.en.md) | Contributing guide |
| [docs/security.en.md](docs/security.en.md) | Security policy |
| [docs/third-party-licenses.en.md](docs/third-party-licenses.en.md) | Third-party license notices |

Chinese originals: [docs](docs/)

## Cross-Platform Support

- **Windows**: WMI (`Win32_BaseBoard` / `Win32_ComputerSystemProduct` + `Win32_DiskDrive` preferring non-USB fixed drives) — full support
- **Linux**: DMI `/sys/class/dmi/id` / `dmidecode` / `/etc/machine-id` + `/sys/block` / `lsblk` — zero external dependencies, fail-closed
- **macOS**: IOKit `ioreg` (`IOPlatformExpertDevice` + `IOBlockStorageDevice`) / `system_profiler` — zero external dependencies, fail-closed

## Security Notes

- Private keys live only on the issuing side (passphrase-encrypted `.lickey` files); clients hold public keys only.
- Build seed `.cargo/lic-state-seed.txt` and `.lickey` private-key files are `.gitignore`-excluded — **never commit them**.
- State-file keys are derived from `device identity + build seed`, so each machine gets a different key.

## License

[MITNC-1.1](LICENSE) (`LicenseRef-MITNC-1.1` · MIT + No Capture — free to use, excluding entities with asymmetric research restrictions / VIP gating; No Claude).
