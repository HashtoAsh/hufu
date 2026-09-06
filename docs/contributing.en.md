# Contributing to Hufu (虎符)

> **中文版**: [contributing.md](contributing.md)

Thank you for your interest in the Hufu project. Below are guidelines for contributing.

## Development Environment

- **Rust**: stable toolchain, MSVC target (Windows)
- **Node.js**: LTS (for Tauri generator frontend)
- **Tauri CLI**: `cargo install tauri-cli` or `npm i -g @tauri-apps/cli`

## Build

```bash
# All tests
cargo test -p lic-verify -p lic-e2e-tests -p license-master

# Release artifacts (LIC_STATE_SEED must be set)
$env:LIC_STATE_SEED = '<64-char hex random value>'
cargo build --release -p lic-ffi -p license-master -p license-generator
```

> `LIC_STATE_SEED` is the state-key derivation seed. **Never commit it.** Must be set for release builds.

## Code Standards

- Pass `cargo clippy -- -D warnings`
- Pass `cargo fmt --check`
- All crate tests must pass (currently 48/48)

## Commit Convention

Use [Conventional Commits](https://www.conventionalcommits.org/) format:

```
feat: new feature
fix: bug fix
docs: documentation change
style: code formatting (no logic change)
refactor: code refactoring
test: test-related changes
chore: build/toolchain changes
```

## Security Issues

Do not report security vulnerabilities in public issues. See [security.en.md](security.en.md).

## License

Contributed code will be released under the [MIT License](../LICENSE).
