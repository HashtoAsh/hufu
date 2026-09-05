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
├── Cargo.toml                    # workspace
├── crates/
│   ├── crypto/                   # crypto primitive wrappers
│   │   ├── src/lib.rs
│   │   ├── src/ed25519.rs        # signing / signature verification
│   │   ├── src/aes_gcm.rs        # symmetric encryption
│   │   └── src/argon2.rs         # password-based key derivation
│   ├── hwinfo/                   # hardware-code collection
│   │   ├── src/lib.rs
│   │   ├── src/windows.rs        # WMI
│   │   ├── src/linux.rs          # dmidecode + /sys
│   │   └── src/macos.rs          # IOKit
│   ├── license/                  # license-code codec
│   │   ├── src/lib.rs
│   │   ├── src/payload.rs        # payload structure
│   │   └── src/codec.rs          # JSON + Base64
│   ├── verify/                   # verification engine (core library)
│   │   ├── src/lib.rs
│   │   ├── src/hardware.rs       # weighted fuzzy matching
│   │   ├── src/state.rs          # rollback-protection counter
│   │   ├── src/replay.rs         # nonce pool
│   │   └── src/error.rs          # thread-local error buffer
│   ├── ffi/                      # C ABI exports
│   │   ├── src/lib.rs            # extern "C" functions
│   │   └── include/
│   │       └── license_verify.h  # C header
│   └── generator-core/           # generator backend logic (reused by Tauri)
│       └── src/lib.rs
├── apps/
│   └── generator/                # Tauri desktop app
│       ├── src-tauri/
│       ├── src/                  # frontend (Vue/Svelte/React)
│       └── package.json
├── examples/
│   ├── csharp/
│   ├── python/
│   ├── go/
│   ├── nodejs/
│   ├── java/
│   └── delphi/
├── docs/
│   ├── api.md
│   └── integration.md
└── tests/
    └── integration/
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
[ 16B  magic      "LICPRIVKEYv1"               ]
[ 16B  salt       (Argon2id salt)              ]
[ 12B  nonce      (AES-GCM IV)                 ]
[ 32B  ciphertext (encrypted 32B private key)  ]
[ 16B  tag        (AES-GCM authentication tag) ]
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
| Windows | WMI `Win32_BaseBoard.SerialNumber`; **when missing or an OEM placeholder (e.g., "To Be Filled By O.E.M."), falls back to `Win32_ComputerSystemProduct.UUID`** | WMI `Win32_DiskDrive.SerialNumber` |
| Linux | `dmidecode -t baseboard` (planned) | `lsblk -o SERIAL` / `/sys/block/*/device/serial` (planned) |
| macOS | `ioreg` IOPlatformUUID (planned) | `diskutil info` (planned) |

> Design rationale: the motherboard is physically bound to the CPU (replacing the motherboard means replacing the CPU), so it serves as the primary dimension; the disk can be upgraded independently and serves as the secondary dimension; the network adapter is meaningless in an offline-verification scenario and is therefore not collected.
>
> **fail-closed (2026-09-01 update; fixes review finding SEC-01)**: while collection on non-Windows platforms is not yet implemented, the collection functions **return an error (activation is refused)**, rather than returning all-empty values that would let any license key pass.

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

### 5.1 Rollback-Protection Counter

- The verification library maintains `state.bin` in a system-writable directory (fully encrypted with AES-256-GCM; the key is derived from the "build seed + device identity", see `crates/verify/src/state_key.rs`):
  ```
  [ 8B magic "LICSTV01" ]
  [ 8B monotonic_counter ]   <- incremented by 1 on each successful verification
  [ 8B last_verified_time ]
  (the 24 plaintext bytes above are encrypted as a whole and written to disk)
  ```
- On verification: if current time < `last_verified_time` and the difference is > 7 days → the system clock is judged to have been rolled back, and verification is refused (return -5, state anomaly)
- The counter is strictly monotonic; rolling `state.bin` back to an old version is rejected because the counter would decrease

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

### 6.3 Thread Safety

- `GenerateMachineCode` / `VerifyLicense` / `ActivateLicense` / `VerifyLicenseFile`: thread-safe (each call constructs an independent verifier; there is no shared mutable in-process state; error messages are stored in thread-local storage)
- The state files (`state.bin` / `nonce_pool.bin`) are process-shared resources; when multiple processes verify concurrently, the caller should serialize access (the current implementation has no file locking)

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
# Windows
cargo build --release -p ffi
# 产出: target/release/license_verify.dll

# Linux
cargo build --release -p ffi
# 产出: target/release/liblicense_verify.so

# macOS
cargo build --release -p ffi
# 产出: target/release/liblicense_verify.dylib
```

### 8.2 Building the Generator

```bash
cd apps/generator
npm install
npm run tauri build
# 产出:
#   Windows: .msi / .exe (NSIS)
#   Linux:   .deb / .AppImage
#   macOS:   .dmg
```

### 8.3 Cross-Compilation

Use the `cross` tool to cross-compile Windows/macOS targets on Linux, avoiding the need to maintain multiple build machines:

```bash
cargo install cross
cross build --release --target x86_64-pc-windows-gnu -p ffi
cross build --release --target x86_64-apple-darwin -p ffi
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

## 10. Testing Strategy

| Layer | Tooling | Coverage target |
|-------|---------|-----------------|
| Unit tests | `cargo test` | function-level coverage ≥ 80% per crate |
| Integration tests | `tests/integration` | all AC1–AC9 scenarios |
| Fuzzing | `cargo fuzz` | license-key parsing, C ABI argument boundary cases |
| Interop tests | language examples | C#/Python/Go/Node/Java/Delphi all pass |
| Performance benchmarks | `criterion` | single verification < 10 ms (including hardware-code collection) |
| Security audit | self-audit checklist | against OWASP Top 10 / CVE database |

---

## 11. Key-Rotation Procedure

1. The administrator generates a new key pair in the generator, with `kid` incremented (e.g., `key_002`)
2. The new public key is appended to the verification library's built-in public-key list, and the library is recompiled and released
3. During the transition period (e.g., 90 days), the old and new public keys verify side by side
4. After the transition period ends, the old public key is removed from the list and old license keys become invalid
5. Affected users re-submit their machine codes and have new license keys issued under the new key
