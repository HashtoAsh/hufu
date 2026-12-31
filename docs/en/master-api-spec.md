# Master License Key Issuing Specification (Centralized Issuing in Rust)

> **中文版**: [母端调用规范](../母端调用规范.md)

> **Project**: Hufu (虎符) — standalone software license-key verification system
> **Version**: v1.1
> **Audience**: Developers integrating the "device info collection → machine code → centralized license key issuing" flow into their own Master program (Rust)
> **Date**: 2026-08-29

---

## 1. Overall Flow

```
┌───────────────────────┐                ┌──────────────────────────┐
│  客户端（用户设备）      │                │  母端（你的 Rust 程序）      │
│                        │                │                          │
│ ① 采集设备信息            │                │ ③ 加载私钥（口令解密）        │
│    主板 + 磁盘序列号      │                │ ④ 解析机器码 → 签发激活码    │
│ ② 生成紧凑码(board:disk) │── 机器码 ──►   │    issue_license + encode  │
│    提交给母端             │                │ ⑤ 激活码发回客户端          │
│                        │◄── 激活码 ──   │                          │
│ ⑥ VerifyLicense(激活码)  │                │                          │
│    返回 1 → 激活成功      │                │                          │
└───────────────────────┘                └──────────────────────────┘
```

The Master only needs to reuse 4 crates from this project: `lic-crypto`, `lic-hwinfo`, `lic-license`, `lic-generator-core`. No C ABI / additional FFI is required.

---

## 2. Adding Dependencies

Add the following to the `Cargo.toml` of the Master project:

```toml
[dependencies]
lic-crypto = { path = "../software_code/crates/crypto" }
lic-hwinfo = { path = "../software_code/crates/hwinfo" }
lic-license = { path = "../software_code/crates/license" }
lic-generator-core = { path = "../software_code/crates/generator-core" }
```

(Adjust the paths to your actual relative layout; alternatively, publish to a private registry and switch to version-based dependencies.)

---

## 3. Phase 1: Key Initialization (one-time)

On first deployment, generate an Ed25519 key pair, persist the private key to disk in encrypted form, and export the public key for the client-side verification configuration.

```rust
use lic_generator_core::{generate_keypair, save_keyfile, public_key_hex};

fn init_keys(kid: &str, password: &str, out_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    // 1. Generate the key pair (Ed25519)
    let key = generate_keypair(kid);

    // 2. Encrypt and persist the private key (Argon2id derivation + AES-256-GCM); returns the .lickey file content
    let blob = save_keyfile(kid, &key.secret, password.as_bytes())?;
    std::fs::write(out_path, blob)?;

    // 3. Export the public key hex (64 characters) to be configured into the client verification library
    let pub_hex = public_key_hex(&key.public);
    println!("kid      : {kid}");
    println!("公钥 hex : {pub_hex}");
    println!("私钥文件 : {out_path}（务必离线备份，口令丢失即永久丢失私钥）");
    Ok(())
}
```

> **Security requirement**: store the private key file (`.lickey`) and the passphrase separately. **Never** distribute the private key with the client. Clients hold only the public key.

---

## 4. Phase 2: The Client Collects the Machine Code

The client collects hardware information across two dimensions — motherboard + disk — and generates a machine code to submit to the Master. Either of the two methods below may be used:

### 4.1 Via the verification-library C ABI (common to all languages)

**Submit the machine code to the Master for issuing in the compact format** (`GenerateMachineCodeEx`; it can be used directly as the `issue --mid` argument):

```c
char buf[256];
int len = GenerateMachineCodeEx(buf, sizeof(buf));   // board_hash:disk_hash (each 32 hex chars)
```

> `GenerateMachineCode` returns the full 64-char hex machine code, for display/cross-checking only; it cannot be used directly as `--mid` (2026-09-01, fixed in review FUN-03).

### 4.2 Via the Rust crate (when the client is also written in Rust)

```rust
use lic_hwinfo::{RawHardwareCode, HardwareCode};

fn client_machine_code() -> String {
    let raw = RawHardwareCode::collect().expect("硬件信息采集失败");
    HardwareCode::from_raw(&raw).to_compact()   // "board:disk" compact format
}
```

### 4.3 Machine Code Data Format

| Item | Format | Description |
|----|------|------|
| Machine code `mid` | 64-char hex | `SHA-256(board_hash \|\| "|" \|\| disk_hash \|\| "|")` |
| Per-dimension hash | 32-char hex | first 16 bytes of the SHA-256 of each dimension |
| Compact hardware code | `board:disk` | the raw format embedded in the license key `mid` field |

> The client submits the **machine code** (or compact hardware code) to the Master in full (copy and paste it — do not type it by hand).

---

## 5. Phase 3: The Master Centrally Issues License Keys (core)

### 5.1 Basic Interfaces

| Function | Purpose |
|------|------|
| `load_keyfile(blob, password) -> (kid, SecretKey)` | load the private key, decrypted with the passphrase |
| `parse_hardware_code(&str) -> HardwareCode` | parse the machine code / compact hardware code submitted by the client |
| `issue_license(secret, kid, app, hardware, exp) -> SignedLicense` | issue (Ed25519 signature) |
| `lic_license::encode(&signed) -> String` | encode into a single-line Base64 license key |

### 5.2 Issuing Code Example

```rust
use lic_generator_core::{load_keyfile, parse_hardware_code, issue_license};
use lic_license::encode;

/// Master-side issuing: takes the client machine code, returns the license key string
pub fn issue(
    keyfile_bytes: &[u8],          // content of the .lickey private key file
    password: &str,                // private key passphrase (unlock once at process startup)
    app: &str,                     // application identifier, e.g. "software_a"
    machine_code: &str,            // machine code submitted by the client
    exp: u64,                      // expiry as Unix seconds; 0 = never expires
) -> Result<String, Box<dyn std::error::Error>> {
    // 1. Load the private key (decrypt with passphrase, only once; recommended to load at startup and keep it resident in memory)
    let (kid, secret) = load_keyfile(keyfile_bytes, password.as_bytes())?;

    // 2. Parse the machine code into the hardware structure
    let hw = parse_hardware_code(machine_code)?;

    // 3. Issue and encode
    let signed = issue_license(&secret, &kid, app, &hw, exp);
    let license = encode(&signed)?;
    Ok(license)
}
```

### 5.3 Expiration Time `exp` Convention

- Pass `0`: never expires.
- Pass Unix seconds (e.g. `2027-12-31` → `let exp = 1830240000`): once expired, verification returns `-3` (EXPIRED).
- It is recommended to let the library take the current time automatically for `iat` (issue time); it does not need to be specified manually.

### 5.4 Multiple-Key Rotation (optional)

`kid` identifies the key version and supports multiple keys coexisting: after generating a new key pair `key_002`, register both public keys in the client verification library; the `kid` in the license key decides which public key is used for signature verification, so old license keys stay valid during the transition period.

---

## 6. Phase 4: The Client Verifies the License Key

After receiving the license key, the client calls the verification library (C ABI):

| Function | Usage |
|------|------|
| `VerifyLicense(licenseKey, NULL)` | verify the license key string; hardware of the local machine is collected automatically inside |
| `VerifyLicenseFile(path)` | read the single-line license key from a file and verify it |

```c
int result = VerifyLicense("eyJ2ZXIiOiIxLjIi...", NULL);
if (result == 1) { /* activation succeeded, enter full mode */ }
```

**Return code conventions**:

| Return code | Meaning | Suggested handling |
|:------:|------|----------|
| `1` | verification passed | enter full mode |
| `0` | not activated | prompt for a license key |
| `-1` | machine mismatch (motherboard changed) | prompt to resubmit the machine code |
| `-2` | invalid signature (license key tampered with / public key mismatch) | prompt that the license key is invalid |
| `-3` | expired | prompt for renewal |
| `-4` | replay (license key already used) | prompt for reissue |
| `-5` | state file abnormal | check the permissions of the state directory |
| `-100` | other error | call `GetLastErrorMsg` for details |

> The verification library's trusted public keys **must be embedded at compile time** via `LIC_EMBED_PUBLIC_KEYS` (format `kid=64-char hex`). The runtime `LIC_VERIFY_KEYS` only applies in debug builds and is compiled out in release; registering keys that way leaves no trust root at all.
>
> The product identifier is embedded the same way: `LIC_EMBED_APP_ID=<product id>`. Codes issued for another product are rejected (message `app mismatch`, surfaced as `-100`). The issuing side's `--app` must match it verbatim.
>
> ⚠️ **The `app` identifier must never change once released** — it is covered by the signature, so changing it invalidates every activation code ever issued for that product. Product renames must not touch it.
>
> **For multi-product setups, use a separate key pair per product** (`--kid` plus a dedicated `--dir`); cross-product isolation then rests on cryptography rather than string comparison.

---

## 7. Data Format Summary

| Object | Format |
|------|------|
| Machine code | 64-char hex (full SHA-256 digest) |
| Compact hardware code | `board_hash:disk_hash` (each 32-char hex) |
| License key | single-line URL-safe Base64; decodes to compact JSON (containing `ver/kid/mid/app/iat/exp/nonce/sig`) |
| Private key file `.lickey` | magic number `LICPRIVKEYv1` + Argon2id salt + AES-GCM nonce + ciphertext |

Signature coverage (since v1.2): the deterministic JSON serialization of all business fields of the License (except `sig`); see [technical-design.md](technical-design.md) §3.3.

---

## 8. FAQ

**Q1: Can the Master fetch the client's device information remotely?**
No. Device info collection is a **local** operation: the client must call `GenerateMachineCode` itself (or the Rust crate) and then submit the machine code to the Master. The Master only receives the machine code and issues the license key.

**Q2: The machine code has both a 64-char and a `board:disk` form — which one should be submitted?**
Both are supported. `parse_hardware_code` accepts the compact format `board:disk`; if the client submits the 64-char machine code, the Master must first decode it back into the per-dimension hashes (the current version parses the compact format; the 64-char machine code is for display/cross-checking).

**Q3: What if the private key passphrase is forgotten?**
It cannot be recovered. With Argon2id + AES-256-GCM encryption, the passphrase is the private key. It is recommended to back up the passphrase separately from the `.lickey` file.

**Q4: How is isolation between different software guaranteed?**
Specify the `app` identifier when issuing; `app` takes part in the signature and cannot be tampered with, so license keys for different `app` values cannot be used interchangeably.

**Q5: Does the Master need network access?**
No. Issuing is fully completed offline and locally.

---

## 9. Deployment and Security Checklist

- [ ] Store the private key file `.lickey` and the passphrase separately, offline
- [ ] Embed only the public key at compile time on the client (`LIC_EMBED_PUBLIC_KEYS`); never include the private key
- [ ] Verify the license key only once at client startup; do not call at high frequency
- [ ] Ensure the state directory (anti-rollback / replay protection) has read/write permissions; a dedicated directory per software is recommended
- [ ] Make the Master issuing interface reachable only by administrators; passphrase/permission control is recommended

---

## 10. Runnable Example (examples/rust-master)

The repository ships a directly runnable Master example crate: [examples/rust-master](../../examples/rust-master).

It demonstrates the complete chain (verified working):

```
[1] 密钥已生成并加密保存: <临时目录>/key_001.lickey
    公钥 hex (配置到客户端): e02d4604...ed8187a
[2] 收到客户端机器码(紧凑格式): a1b2c3d4...:e7f8a9b0...
[3] 母端签发成功 (app=software_a, exp=永不过期):
    激活码: eyJ2ZXIiOiIxLjIi...
[4] 客户端验证通过 ✓ (app=software_a)
```

How to run (an independent workspace that does not affect the main project):

```bash
cargo run --manifest-path examples/rust-master/Cargo.toml
```

All issuing logic in the example reuses `lic-generator-core` (`issue_license`, etc.), mapping one-to-one to the calling style in [Section 5](#5-phase-3-the-master-centrally-issues-license-keys-core); it can be copied directly and adapted into production Master code.

---

## 11. Production Code (apps/master)

**A production-ready Master CLI**: [apps/master](../../apps/master) (`license-master`, already added to the workspace).

```bash
# Build
cargo build -p license-master

# Initialize keys (one-time; passphrase via the MASTER_KEY_PASS environment variable)
license-master.exe init --kid key_001 --dir ./keys

# Issue (never expire / by days; add --force to reissue if a license key is lost)
license-master.exe issue --app software_a --mid board:disk --never --dir ./keys
license-master.exe issue --app software_a --mid board:disk --days 365 --dir ./keys

# Self-check verification / view the audit log
license-master.exe verify --license <code> --mid board:disk --dir ./keys
license-master.exe audit --dir ./keys
```

Capabilities covered: encrypted persistence of the key file, passphrase via environment variable (no `--pass` plaintext), private key kept resident in memory, machine code validation, **duplicate-issue guard (reissue with `--force`)**, **audit log (JSONL, storing only the SHA-256 fingerprints of the machine code and the license key)**, error-classification mapping, and `Mutex` concurrency protection. Integration tests 7/7 pass (2026-09-01).
