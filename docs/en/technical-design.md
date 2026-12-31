# Technical Design

> **中文版**: [技术文档](../技术文档.md)

> **Project**: Hufu (虎符) — standalone offline license-key verification system
> **Version**: v1.1
> **Date**: 2026-08-26

---

## 1. Architecture Overview

```
┌────────────────────────────────────────────────────────────────────────┐
│            Host Software (C# / Python / Go / Delphi / ...)             │
│                                                                        │
│        Example: C# P/Invoke  ->  VerifyLicense(...)                    │
└───────────────────────────────────┬────────────────────────────────────┘
                                    │ C ABI (extern "C")
                                    ▼
┌────────────────────────────────────────────────────────────────────────┐
│                 license_verify.dll / .so / .dylib                      │
│           (single file, statically linked, zero dependencies)          │
│                                                                        │
│  ┌───────────┐  ┌───────────────┐  ┌─────────────┐  ┌───────────────┐  │
│  │ FFI Layer │  │ License Codec │  │ Crypto Core │  │ Hardware Code │  │
│  └───────────┘  └───────────────┘  └─────────────┘  └───────────────┘  │
│  ┌───────────┐  ┌───────────────┐  ┌─────────────┐                     │
│  │ State Mgr │  │ Error Buffer  │  │ Replay Guard│                     │
│  └───────────┘  └───────────────┘  └─────────────┘                     │
└────────────────────────────────────────────────────────────────────────┘

┌────────────────────────────────────────────────────────────────────────┐
│                  Generator Desktop App (Tauri 2.x)                     │
│  ┌────────────────────────────────────────────────────────────────┐    │
│  │                      Web Frontend (UI)                         │    │
│  │      Private Key Import | Sign Form | History | Settings       │    │
│  └──────────────────────────────────┬─────────────────────────────┘    │
│                                     │ Tauri IPC                        │
│                                     ▼                                  │
│  ┌────────────────────────────────────────────────────────────────┐    │
│  │                        Rust Backend (Tauri)                    │    │
│  │               (reuses the shared crypto crate)                 │    │
│  └────────────────────────────────────────────────────────────────┘    │
└────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Project Layout

```
hufu/
├── Cargo.toml                    # workspace (v1.2.x)
├── crates/
│   ├── crypto/                   # crypto primitives (Ed25519 / AES-256-GCM / Argon2id)
│   ├── hwinfo/                   # hardware collection & fuzzy matching (Windows WMI / Linux DMI+sysfs / macOS IOKit)
│   ├── license/                  # license payload & codec (v1.2 deterministic JSON + Base64URL)
│   ├── verify/                   # verification engine (signature / app_id / anti-rollback / replay / config)
│   ├── ffi/                      # C ABI exports & header (include/license_verify.h)
│   ├── generator-core/           # shared issuer core (encrypted key storage & signing)
│   └── e2e-tests/                # end-to-end integration & deterministic fuzz tests
├── apps/
│   ├── generator/                # Tauri 2.x desktop generator (src-tauri + dist/ Fluent UI)
│   └── master/                   # centralized Master issuing CLI (license-master)
├── examples/                     # multi-language examples (csharp / python / go / nodejs / java / delphi / rust-master)
└── docs/                         # bilingual docs (Chinese root + docs/en/ English mirrors)
```

---

## 3. Cryptographic Design

### 3.1 Keys and Signatures

| Item | Choice | Parameters |
|------|--------|------------|
| Asymmetric algorithm | Ed25519 | public key 32 B, private key 32 B, signature 64 B |
| Signature library | `ed25519-dalek` 2.x | pure Rust; CSPRNG provided by `rand_core` |
| Public-key distribution | embedded as a constant in the verification library | written in at compile time; cannot be replaced by swapping files |
| Key version | `kid` field | supports multiple coexisting public keys, for key rotation |

### 3.2 Private-Key File Format

```
[ 12B      magic      "LICPRIVKEYv1"                                   ]
[ 16B      salt       (Argon2id salt)                                  ]
[ 12B      nonce      (AES-GCM IV)                                     ]
[ variable ciphertext (encrypted [1B kid_len][kid][32B private key])   ]
[ 16B      tag        (AES-GCM authentication tag appended at tail)    ]
```

- The passphrase is derived into a 32-byte key with **Argon2id** (m = 64 MiB, t = 3, p = 4; OWASP 2024 recommendation)
- That key is then used to encrypt the raw 32-byte Ed25519 private key with **AES-256-GCM**
- Decryption failure (wrong passphrase) is detected by the GCM tag; no extra checksum is needed

### 3.3 License Payload and Signature

> **2026-09-01 update**: The signing scheme was upgraded to **deterministic JSON serialization** (payload version `1.2`),
> fixing review finding SEC-02 (the previous "concatenation without delimiters in lexicographic order" scheme carried
> canonicalization-collision risks, and the hand-maintained field list was prone to drift).

**Payload fields**:

```json
{
  "ver": "1.2",          // 载荷版本（v1.2 = 确定性 JSON 签名方案）
  "kid": "key_001",      // 密钥版本，用于多公钥共存
  "mid": "a1b2...",      // 目标机器码（board_hash:disk_hash，各 32 hex）
  "app": "software_a",   // 应用标识
  "iat": 1756166400,     // 签发时间（Unix 秒）
  "exp": 1830297600,     // 过期时间（Unix 秒，0=永不过期）
  "nonce": "9f3c...",   // 16B 随机数（hex），供一次性激活消费
  "sig": "...base64..."  // Ed25519 签名（64B Base64）
}
```

**Signing flow (generator side)**:

1. Serialize the `License` struct (excluding `sig`) to **deterministic compact JSON** — serde emits fields in struct declaration order, and JSON is self-delimiting (quotes/types/lengths are explicit), so there is no concatenation ambiguity;
2. Sign those JSON bytes with the Ed25519 private key → a 64-byte signature;
3. Base64-encode the signature and store it in the `sig` field;
4. Serialize the complete payload (including `sig`) to compact JSON → Base64URL-encode → a single-line string.

> The struct fields and the signature input are **in one-to-one correspondence by construction**: any new business field is automatically covered by the signature; no hand-maintained field manifest is needed anymore.

**Verification flow (verification-library side)**:

1. Outer Base64 decode → compact JSON;
2. Check that the payload version `ver` equals `PAYLOAD_VERSION` (currently `1.2`); older versions are explicitly rejected;
3. Parse the fields and select the public key by `kid`;
4. Rebuild the deterministic JSON and verify the signature with the Ed25519 public key; on failure → return -2;
5. Check `iat ≤ current time ≤ exp`, otherwise return -3;
6. Compare the hardware code against `mid`; on mismatch return -1 (fail-closed, see §4.3);
7. `verify` ends here (idempotent); `activate` additionally consumes the nonce (see §3.4).

### 3.4 Replay Protection and Verification Semantics

> **2026-09-01 update**: Fixes review finding FUN-01. The original design — "consume the nonce on every
> verification" — caused the same license key to be misjudged as a replay (-4) on the second launch
> verification, conflicting with the core scenario of "verify at every startup". The design is now split
> into two semantics:

| Interface | Semantics | nonce handling | Typical use |
|-----------|-----------|----------------|-------------|
| `Verifier::verify` / C ABI `VerifyLicense` | **idempotent verification** | nonce is not consumed | routine verification at every startup / on critical paths; may be repeated unlimited times |
| `Verifier::activate` / C ABI `ActivateLicense` | **one-time activation** | after verification passes, the nonce is written to the local nonce pool; repeated activation returns -4 | integration style in which "the host itself records the activated state after activating once" |

- The nonce pool is persisted in the state directory (`nonce_pool.bin`), capped at 1024 entries with LRU eviction, encrypted with AES-256-GCM;
- In the offline scenario, anti-copy protection is already provided by **machine binding (`mid`)**; nonce consumption takes effect only under the `activate` semantics.

### 3.5 Comparison of Discarded Schemes

| Scheme | Reason for rejection |
|--------|----------------------|
| RSA-2048 | Disabled after 2030 per NIST SP 800-131A rev 2; 256-byte signatures are far larger than Ed25519's 64 bytes; requires choosing a padding mode (error-prone) |
| RSA-3072 | Still 1–2 orders of magnitude slower than Ed25519; 384-byte signatures; no performance advantage |
| libsodium Ed25519 | A C library, violating NF2; `ed25519-dalek` is pure Rust and satisfies the zero-dependency requirement |
| PBKDF2 | Not resistant to parallel GPU/ASIC cracking; Argon2id is the official PHC 2015 winner |
| ECDSA | Requires randomness; a random-number failure leaks the private key; Ed25519 is a deterministic signature scheme with no such risk |

---

## 4. Hardware-Code Design

### 4.1 Collected Dimensions

| Platform | Motherboard dimension | Disk serial number |
|----------|-----------------------|--------------------|
| Windows | WMI `Win32_BaseBoard.SerialNumber`; **when missing or an OEM placeholder (e.g., `"To Be Filled By O.E.M."`, `"Default string"`), falls back to `Win32_ComputerSystemProduct.UUID`** | WMI `Win32_DiskDrive` (sorted deterministically by `DeviceID`, preferring non-USB fixed drives) |
| Linux | `/sys/class/dmi/id/board_serial` → `product_uuid` → `dmidecode` → `/etc/machine-id` | `/sys/block/*/device/serial` (skipping virtual & `removable=1` devices) → `lsblk -dn -o TYPE,RM,SERIAL` |
| macOS | IOKit `ioreg` `IOPlatformExpertDevice` (`IOPlatformSerialNumber` → `IOPlatformUUID`) | `ioreg` `AppleNVMeSMARTUserClient` / `IOBlockStorageDevice` → `system_profiler` |

> Design rationale: the motherboard is physically bound to the CPU (replacing the motherboard means replacing the CPU), so it serves as the primary dimension; the disk can be upgraded independently and serves as the secondary dimension; the network adapter is meaningless in an offline-verification scenario and is therefore not collected.
>
> **fail-closed**: Windows, Linux, and macOS collectors all run with zero external dependencies; whenever a valid board/system identity cannot be obtained (or on an unsupported OS), collection **returns an error (activation refused)** rather than letting empty values pass.

### 4.2 Hardware-Code Normalization

1. Each dimension's raw value goes through `trim().to_uppercase()`
2. Each dimension is hashed with `SHA-256(value)`; the first 16 bytes are taken as hex
3. The `mid` in the license key is the compact form `board_hash:disk_hash` (32 hex characters each)

### 4.3 Weighted Fuzzy Matching (fail-closed)

During verification the current machine is re-collected and each dimension hash is compared against `mid` in the license key:

```
Weight table:
  board  0.7   (core; replacing it means a new machine)
  disk   0.3   (non-core; replacing it does not affect the result)

Matching rules (fail-closed, 2026-09-01 update):
  1. The board dimension must exist on both sides and be equal; otherwise it is
     judged a mismatch outright (independent of the threshold);
  2. A disk hit scores 0.3; if both sides are missing it scores 0 (no longer
     counted as a hit);
  3. Total score >= threshold (default 0.7) -> verification passes; otherwise
     return -1.
```

**Examples**:
- User replaced the disk: board (0.7) = 0.7 ≥ 0.7 → pass
- User replaced the motherboard: disk (0.3) = 0.3 < 0.7 → treated as a new machine
- Board serial missing/placeholder: falls back to the SMBIOS UUID and is still missing → refuse outright (never allow merely because "both sides are missing")

### 4.4 Fault Tolerance and Edge Cases

- When the board serial number is an OEM placeholder ("To Be Filled By O.E.M.", "NONE", "NULL", empty string), it is normalized to empty and collection falls back to the SMBIOS system UUID as the board dimension;
- If the board dimension is still missing after the fallback → the machine **cannot be activated** (fail-closed); the issuing master also refuses to sign machine codes whose board dimension is empty;
- A missing disk does not prevent activation (a board hit alone reaches the threshold), but when both sides are missing the score is 0;
- Virtual machines: the SMBIOS UUID is usually available on Windows; non-Windows platforms to be documented once collection is implemented.

---

## 5. Anti-Tamper Design

### 5.1 Rollback-Protection Counter & Timestamp High-Water Mark

- The verification library maintains `state.bin` in a system-writable directory (fully encrypted with AES-256-GCM; the key is derived from "build seed + device identity", cached via `OnceLock`, and persisted atomically via temp-file rename; see `crates/verify/src/state_key.rs`):
  ```
  [ 8B magic "LICSTV01" ]
  [ 8B monotonic_counter ]   <- incremented by 1 on each successful verification
  [ 8B last_verified_time ]  <- monotonic high-water mark max(last_verified, now)
  (the 24 plaintext bytes above are encrypted as a whole and atomically persisted)
  ```
- On verification:
  1. `last_verified_time` maintains a monotonic high-water mark (`max(last_verified, now)`). If `last_verified_time > now + tolerance (default 7 days)` → the system clock is judged to have been rolled back (blocking stepwise clock-rollback attacks as well), returning `-5` (`STATE_ERROR`);
  2. Both verification and state advancement compare against the on-disk `monotonic_counter`; replacing `state.bin` with an older snapshot whose counter is smaller than already observed is immediately rejected with `-5` (`STATE_ERROR`).

### 5.2 Reverse-Engineering Protection

- Run `strip` on the binary after `cargo build --release` (Rust release builds already remove debug symbols by default)
- Optionally enable `obfuscator-llvm` compile-time control-flow flattening (raises the cost of reverse engineering; not enabled by default)
- The public key is embedded as a byte-array constant to avoid an obvious characteristic string in the binary
- No heavy packing/obfuscation: packers tend to trigger antivirus false positives and conflict with the "zero-dependency single file" goal

### 5.3 Integration-Side Recommendations

- The host software should call `VerifyLicense` at multiple execution points (at startup and before critical features), to avoid a single-point patch bypass
- The verification result should not merely decide whether to exit; it should also be a precondition for subsequent critical calls

---

## 6. C ABI Specification

### 6.1 Header File `license_verify.h`

```c
#ifndef LICENSE_VERIFY_H
#define LICENSE_VERIFY_H

#ifdef __cplusplus
extern "C" {
#endif

/* 生成当前机器的机器码（供用户提交） */
/* outBuffer: 输出缓冲区  |  bufferSize: 缓冲区大小 */
/* 返回: 实际写入长度（含 '\0'），失败返回 -1 */
int GenerateMachineCode(char* outBuffer, int bufferSize);

/* 生成紧凑机器码（board_hash:disk_hash），供母端 `issue --mid` 使用 */
int GenerateMachineCodeEx(char* outBuffer, int bufferSize);

/* 验证激活码是否有效（幂等：同一激活码可重复验证，适用于每次启动验证） */
/* licenseKey: 激活码字符串  |  machineCode: 当前机器码（可为 NULL，库内部重新采集） */
/* 返回: 1=通过, 0=未激活, -1=机器不匹配, -2=签名无效, -3=已过期, -5=状态文件异常, -100=其他 */
int VerifyLicense(const char* licenseKey, const char* machineCode);

/* 一次性激活：验证通过后将 nonce 写入本地池，重复激活返回 -4（重放） */
/* 适用于「激活一次后由宿主自行记录激活状态」的集成方式 */
/* 返回: 1=通过, 0=未激活, -1=机器不匹配, -2=签名无效, -3=已过期, -4=重放检测, -5=状态文件异常, -100=其他 */
int ActivateLicense(const char* licenseKey, const char* machineCode);

/* 从文件加载并验证激活码 */
/* filePath: 激活码文件路径 */
/* 返回值同 VerifyLicense */
int VerifyLicenseFile(const char* filePath);

/* 获取最近一次错误的详细描述（线程本地） */
/* 返回: 实际写入长度，无错误返回 0 */
int GetLastErrorMsg(char* outBuffer, int bufferSize);

#ifdef __cplusplus
}
#endif

#endif /* LICENSE_VERIFY_H */
```

### 6.2 Buffer Conventions

- All strings are terminated with `\0`
- The caller is responsible for allocating the buffer; ≥ 128 bytes is recommended for `GenerateMachineCode`
- The return value is the actual length written (including `\0`); if the buffer is too small, return -1 and report the required length through `GetLastErrorMsg`

### 6.3 Thread Safety and Unwind Boundary

- All `extern "C"` exports are wrapped in `catch_unwind` to prevent unwinding across the C ABI boundary; error descriptions live in thread-local storage (TLS).
- Hardware collection executes **before** acquiring the process-level `VERIFIER` mutex; the `VERIFIER` mutex strictly serializes `state.bin` and `nonce_pool.bin` validation and persistence, preventing double initialization, replay-pool races, and lost counter updates under multi-threaded callers.
- The state files (`state.bin` / `nonce_pool.bin`) are process-shared resources; each product should use a dedicated state directory, or serialize concurrent multi-process verification.

---

## 7. Multi-Language Integration Examples

### 7.1 C# (P/Invoke)

```csharp
using System.Runtime.InteropServices;
using System.Text;

public static class LicenseVerify
{
    [DllImport("license_verify.dll", CallingConvention = CallingConvention.Cdecl)]
    private static extern int VerifyLicense(string licenseKey, string? machineCode);

    // GenerateMachineCodeEx 输出紧凑机器码（board_hash:disk_hash，总 65 字符），可直接作为母端 license-master issue --mid 参数
    [DllImport("license_verify.dll", CallingConvention = CallingConvention.Cdecl)]
    private static extern int GenerateMachineCodeEx(StringBuilder outBuffer, int bufferSize);

    public static bool Verify(string licenseKey) => VerifyLicense(licenseKey, null) == 1;

    public static string GetMachineCode()
    {
        var sb = new StringBuilder(128);
        GenerateMachineCodeEx(sb, sb.Capacity);
        return sb.ToString();
    }
}
```

### 7.2 Python (ctypes)

```python
from ctypes import CDLL, c_char_p, c_int, create_string_buffer

lib = CDLL("./license_verify.so")

def generate_machine_code() -> str:
    buf = create_string_buffer(128)
    # GenerateMachineCodeEx 输出紧凑格式 board_hash:disk_hash，可直接作为母端 license-master issue --mid 参数
    lib.GenerateMachineCodeEx(buf, 128)
    return buf.value.decode()

def verify(license_key: str) -> bool:
    return lib.VerifyLicense(license_key.encode(), None) == 1
```

### 7.3 Go (cgo)

```go
/*
#cgo LDFLAGS: -llicense_verify
#include "license_verify.h"
*/
import "C"
import "unsafe"

func Verify(licenseKey string) bool {
    cs := C.CString(licenseKey)
    defer C.free(unsafe.Pointer(cs))
    return C.VerifyLicense(cs, nil) == 1
}
```

---

## 8. Build and Release

### 8.1 Building the Verification Library

```bash
# Set compile-time security boundary variables before release builds:
# LIC_EMBED_PUBLIC_KEYS / LIC_EMBED_APP_ID / LIC_STATE_SEED

# Windows -> target/release/license_verify.dll
cargo build --release -p lic-ffi

# Linux   -> target/release/liblicense_verify.so
cargo build --release -p lic-ffi

# macOS   -> target/release/liblicense_verify.dylib
cargo build --release -p lic-ffi
```

### 8.2 Building the Generator

```bash
cd apps/generator
npm install
npm run tauri build
# Output:
#   Windows: .msi / .exe (NSIS)
#   Linux:   .deb / .AppImage
#   macOS:   .dmg
```

### 8.3 Cross-Compilation

Use the `cross` tool to cross-compile Windows/macOS targets on Linux, avoiding the need to maintain multiple build machines:

```bash
cargo install cross
cross build --release --target x86_64-pc-windows-gnu -p lic-ffi
cross build --release --target x86_64-apple-darwin -p lic-ffi
```

---

## 9. Security Parameter Summary

| Parameter | Value | Basis |
|-----------|-------|-------|
| Ed25519 public key | 32 B | RFC 8032 |
| Ed25519 signature | 64 B | RFC 8032 |
| AES-256-GCM nonce | 12 B | NIST SP 800-38D |
| AES-256-GCM tag | 16 B | NIST SP 800-38D |
| Argon2id memory | 64 MiB | OWASP 2024 recommendation |
| Argon2id iterations | 3 | OWASP 2024 recommendation |
| Argon2id parallelism | 4 | OWASP 2024 recommendation |
| Argon2id salt | 16 B (random) | RFC 9106 |
| nonce (payload) | 16 B (CSPRNG) | minimum entropy for replay prevention |
| SHA-256 output | 32 B | FIPS 180-4 |
| Fuzzy-match threshold | 0.7 | board = 0.7; a board replacement triggers it |

---

## 10. Configuration Management

### 10.1 Configuration Module

The verification library provides a centralized configuration module (`crates/verify/src/config.rs`) offering:

- **Type safety**: strongly typed `LicenseConfig` struct checked at compile time
- **Compile-time security boundary**: `LicenseConfig::from_embedded_only()` honours only embedded public keys and product IDs
- **Debug convenience**: `LicenseConfig::from_env()` is identical to `from_embedded_only()` in release builds and additionally honours runtime overrides in debug builds
- **Validation**: `validate()` verifies 64-hex key format and state directory accessibility up front

### 10.2 Configuration Fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `public_keys` | `HashMap<String, String>` | empty | Public key registry: `kid -> hex64` |
| `state_dir` | `PathBuf` | platform default | State file directory |
| `iat_skew_secs` | `u64` | `300` | Issued-at skew tolerance (seconds, capped at 30 days) |
| `rollback_tolerance_secs` | `u64` | `7 days` | Clock-rollback tolerance (seconds, capped at 30 days) |
| `app_id` | `Option<String>` | `None` | Expected product identifier (`None` skips `app` check) |

### 10.3 Environment Variables

| Variable | Category | Purpose | Format |
|----------|----------|---------|--------|
| `LIC_EMBED_PUBLIC_KEYS` | **Security boundary (compile-time)** | Trusted public keys; sole source in release | `kid=hex64;kid2=hex64` |
| `LIC_EMBED_APP_ID` | **Security boundary (compile-time)** | Expected product identifier compared against payload `app` | String |
| `LIC_STATE_SEED` | **Security boundary (compile-time)** | State-key derivation seed | 64-char hex |
| `LIC_VERIFY_STATE_DIR` | Operational (runtime) | State file directory | Absolute path |
| `LIC_VERIFY_IAT_SKEW_SECS` | Operational (runtime) | Issued-at skew tolerance | Seconds |
| `LIC_VERIFY_ROLLBACK_TOLERANCE_SECS` | Operational (runtime) | Clock-rollback tolerance | Seconds |
| `LIC_VERIFY_KEYS` / `LIC_VERIFY_APP_ID` | **Debug only** | Runtime overrides for development/testing (compiled out in release) | Same as above |

### 10.4 Configuration Precedence

**Principle: security boundaries are always embedded at compile time; runtime environment variables never participate in trust decisions.**

Security boundaries (public keys, product ID):

| Setting | release | debug |
|---|---|---|
| Public keys | **Only** `LIC_EMBED_PUBLIC_KEYS` | Embedded value, overridable via runtime `LIC_VERIFY_KEYS` |
| Product ID | **Only** `LIC_EMBED_APP_ID` | Embedded value, overridable via runtime `LIC_VERIFY_APP_ID` |

Operational settings (state directory, clock tolerances): runtime environment variable > default (clock tolerances capped at 30 days).

### 10.5 Concurrency Safety

The verifier is cached as a process-level singleton guarded by a `Mutex`:

- Expensive hardware-code collection runs **outside** the `with_verifier()` lock
- State-file checks and updates execute atomically under the `Mutex`, preventing double initialization or replay-pool races

---

## 11. Testing Strategy

| Layer | Tooling | Coverage target |
|-------|---------|-----------------|
| Unit tests | `cargo test` | function-level coverage ≥ 80% per crate |
| Integration tests | `crates/e2e-tests` / `apps/master/tests` | all AC1–AC9 scenarios + FFI concurrent activation race tests |
| Fuzzing | `lic-e2e-tests` deterministic fuzz | license decoding, hardware-code parsing, full verification panic-freedom |
| Interop tests | language examples | C#/Python/Go/Node/Java/Delphi/Rust all pass |
| Performance benchmarks | `criterion` | single verification < 10 ms (including hardware-code collection) |
| Security audit | self-audit checklist + `cargo deny` | against OWASP Top 10 / license & advisory databases |

---

## 12. Key-Rotation Procedure

1. The administrator generates a new key pair in the generator, with `kid` incremented (e.g., `key_002`)
2. The new public key is appended to the verification library's built-in public-key list, and the library is recompiled and released
3. During the transition period (e.g., 90 days), the old and new public keys verify side by side
4. After the transition period ends, the old public key is removed from the list and old license keys become invalid
5. Affected users re-submit their machine codes and have new license keys issued under the new key
