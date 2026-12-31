# Security Audit Checklist

> **中文版**: [安全审计清单](../安全审计清单.md)

> **Project**: Hufu (虎符) — standalone software license-code verification system
> **Version**: v1.1
> **Audit Date**: 2026-08-29
> **Audit Scope**: All crates (crypto/hwinfo/license/verify/ffi/generator-core) + generator + master side (apps/master)
> **Conclusion**: The core security design meets expectations (Ed25519/AES-GCM/Argon2id). The audit found 1 medium-severity weakness (hardcoded state file encryption key), which was **fixed on the same day via Option 1 (device identity derivation)** and passed all regression tests. No high-severity issues remain.

---

## 1. Security Architecture Overview

| Security Objective | Implementation |
|----------|------|
| License codes cannot be forged | Ed25519 signatures over deterministic JSON serialization covering all business fields of the License (v1.2) |
| License codes cannot be tampered with | Tampering with any byte → signature verification fails (-2) |
| One machine, one code | Weighted fuzzy machine-binding matching of the hardware code (motherboard 0.7 + disk 0.3), **fail-closed**: request rejected when the motherboard dimension is missing (SEC-01 fix) |
| Not copyable (replay) | `ActivateLicense` consumes a one-time activation nonce pool (AES-GCM encrypted, persisted); `VerifyLicense` performs idempotent verification (FUN-01 fix) |
| Clock cannot be rolled back | Rollback-prevention counter + most recent verification timestamp (7-day tolerance) |
| Private key cannot leak | Private key stored only on the master side; derived with Argon2id and encrypted at rest with AES-256-GCM |
| Passphrase cannot be brute-forced | Argon2id m=64MB / t=3 / p=4 (OWASP recommended) |
| Memory safety | Rust ownership + zeroize (SecretKey zeroized) |
| Anti-reverse-engineering | strip + LTO + codegen-units=1 |

---

## 2. OWASP Top 10 (2021) Mapping

| OWASP Item | Assessment for This Project | Risk |
|----------|-----------|:----:|
| A01 Broken Access Control | The verification library is a local library; master-side signing commands require passphrase unlock, and signing is refused while locked | Low |
| A02 Cryptographic Failures | Ed25519/AES-256-GCM/Argon2id are all modern algorithms whose parameters conform to OWASP 2024 | Low |
| A03 Injection | Input is limited to machine-code/app strings; `parse_hardware_code` performs strict format validation; no injection surface | Low |
| A04 Insecure Design | Local verification can inherently be bypassed by patching (see 3.3); the state file can be deleted to reset (see 3.4) | **Medium** |
| A05 Security Misconfiguration | Public key delivered via env/embedded; state directory requires write permission; no high-risk default configuration | Low |
| A06 Vulnerable and Outdated Components | Dependencies locked via Cargo.lock; pure-Rust crypto stack (ed25519-dalek/aes-gcm/argon2) | Low |
| A07 Identification and Authentication Failures | Master-side passphrase stored encrypted with Argon2id; rate-limited hints on unlock failure; no weak default passphrase | Low |
| A08 Software and Data Integrity Failures | License code signature verification + tamper detection (AC5 passed in testing) | Low |
| A09 Security Logging and Monitoring Failures | Master-side signing has a JSONL audit log; no logging on the client side (acceptable) | Low |
| A10 Server-Side Request Forgery | Purely offline local solution; no network request surface | Low |

---

## 3. Findings (by priority)

### 3.1 [Fixed] State file encryption key hardcoded

- **Location**: [state_key.rs](../../crates/verify/src/state_key.rs) (derivation module)
- **Original issue**: The nonce pool and state file were encrypted with a **fixed compile-time key** (original `POOL_KEY` in [replay.rs](../../crates/verify/src/replay.rs), original `STATE_KEY` in [state.rs](../../crates/verify/src/state.rs)). An attacker who obtains the source code could directly decrypt/forge the state file, drain the nonce pool to replay activation codes, or erase the rollback-prevention records.
- **Fix (Option 1: device identity derivation)**:
  1. Key = KDF(compile-time embedded build seed `LIC_STATE_SEED` + device identity MachineGuid / machine-id / IOPlatformUUID)
  2. Device identity: Windows reads the registry `HKLM\SOFTWARE\Microsoft\Cryptography\MachineGuid`; Linux reads `/etc/machine-id`; macOS reads `IOPlatformUUID`
  3. Each machine gets a different key, so a source/binary leak no longer directly equals decryptable state files
- **Smooth migration**: The old fixed key is kept as `legacy_state_key()`; on decryption failure it automatically falls back and migrates, and the first persistence rewrites with the new key
- **Verification**: Full workspace unit, FFI concurrency, and end-to-end regression tests pass
- **Build requirements**: production builds must set `LIC_STATE_SEED` (64-character hex) and `LIC_EMBED_PUBLIC_KEYS`

### 3.2 [Low] State file can be deleted and reset

- **Location**: [config.rs](../../crates/verify/src/config.rs) default state directory `%PROGRAMDATA%\license_verify`
- **Issue**: Deleting `state.bin`/`nonce_pool.bin` resets replay and rollback prevention (signature verification still works); rolling `state.bin` back to an older snapshot at runtime is caught by the monotonic counter check. The documentation acknowledges this design tradeoff.
- **Mitigation**: Relies on an "honest-user" model (keeps honest users honest rather than stopping determined attackers); for high-value scenarios, a server-side secondary check is recommended. Tightening state directory permissions can raise the cost of an attack.

### 3.3 [Low] Local verification can be bypassed by patching

- **Issue**: All verification logic runs inside the client process; a reverse engineer can patch the binary to skip `VerifyLicense`.
- **Mitigation**: The technical documentation already states that no heavy-duty packing is applied (to avoid false positives). It is recommended that the host software call verification at multiple points and treat the verification result as a precondition for subsequent features (the integration docs provide the pattern).

### 3.4 [Low] Nonce pool LRU cap of 1024

- **Location**: [replay.rs](../../crates/verify/src/replay.rs)
- **Issue**: Once more than 1024 entries exist, the oldest nonce is evicted; in extreme cases an old activation code could be replayed (requiring 1024 real activations).
- **Impact**: Actual risk is extremely low; can keep as-is or raise the cap.

---

## 4. Security Measures in Place

- [x] Modern cryptographic algorithms and parameters (Ed25519 / AES-256-GCM with 12-byte nonce + 16-byte tag / Argon2id with OWASP parameters)
- [x] Signature covers all business fields to prevent field tampering
- [x] Private key stored only on the master side; clients embed public keys at compile time (`LIC_EMBED_PUBLIC_KEYS`)
- [x] Anti-rollback enforces monotonic timestamp high-water mark (`max(last_verified, now)`), on-disk monotonic counter rollback verification, and atomic file persistence
- [x] Master-side passphrase not hardcoded (environment variable), protected in memory with `Zeroizing` across all return paths
- [x] Master-side signing audit log + duplicate-signing interception
- [x] FFI thread safety (TLS error buffer + lock-free hardware collection + Mutex-serialized state + `catch_unwind` FFI boundary guard)
- [x] Release configuration strip / LTO / codegen-units=1
- [x] Pure-Rust memory safety, zero unsafe C dependencies

---

## 5. Remediation Plan

| Priority | Item | Status |
|:------:|------|:----:|
| Medium | 3.1 Hardcoded state file encryption key | ✅ Fixed (device identity derivation + smooth migration, 2026-08-29) |
| Low | 3.2 State directory permissions | Deployment docs recommend tightening directory ACLs |
| Low | 3.3/3.4 | Keep as-is (declared design tradeoffs) |

> Fixing 3.1 touched the core verification library (`lic-verify`); code changes, test regression and documentation sync are complete. **Release artifacts must be rebuilt** (with the `LIC_STATE_SEED` build variable) before syncing to dist-release.
