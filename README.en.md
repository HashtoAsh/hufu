# Hufu (虎符): Offline License-Key Verification System for Desktop Software

<p align="center">
  <a href="README.md">🇨🇳 中文</a> &nbsp;|&nbsp; <a href="README.en.md">🇺🇸 English</a>
</p>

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
# All tests
cargo test -p lic-verify -p lic-e2e-tests -p license-master

# Release artifacts
cargo build --release -p lic-ffi -p license-master -p license-generator
```

> **Important (since 2026-09-01)**: release builds **must** set `LIC_STATE_SEED` (a 64-char hex random value; the state-key derivation seed). If missing, a compile-time assertion fails instead of silently falling back to a public default (see `crates/verify/src/state_key.rs`). Keep the seed stable and never commit it (e.g. in PowerShell: `$env:LIC_STATE_SEED=<64 hex>` before `cargo build --release`).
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

Chinese originals: [docs](docs/)

## Security Notes

- Private keys live only on the issuing side (passphrase-encrypted `.lickey` files); clients hold public keys only.
- Build seed `.cargo/lic-state-seed.txt` and `.lickey` private-key files are `.gitignore`-excluded — **never commit them**.
- State-file keys are derived from `device identity + build seed`, so each machine gets a different key.

## License

MIT — see [LICENSE](LICENSE).
