# Hufu — Requirements Document

> **中文版**: [需求](../需求.md)

> **Version**: v1.2.1
> **Date**: 2026-08-26 (synced for v1.2.1: 2027-01-01)
> **Status**: Implemented & verified
> **Revision notes**: Based on v1.0, corrected the technology stack and cryptographic scheme; updated in v1.2.1 with the complete C ABI list, compile-time embedded trust-root boundary, and zero-dependency cross-platform hardware collection details

---

## 1. Project Background

A number of **local standalone software** products (with no networking capability, or which prefer not to depend on the network) currently lack **anti-forgery** and **anti-copy** measures. A **Hufu license-key verification system** needs to be developed to achieve **one machine one key**, preventing the software from being freely copied to and used on other computers.

### 1.1 Review of Major Issues in v1.0

| Issue | Original Approach | Conflict / Risk |
|--------|--------|-----------|
| Core library dependency | C++17 + libsodium/OpenSSL | Violates NF2 (zero external dependencies); requires shipping a .dll/.so alongside the library |
| Asymmetric algorithm | Ed25519 **or** RSA-2048 | Dual algorithms increase the testing surface and interoperability cost; RSA-2048 is disallowed after 2030 in NIST SP 800-131A rev2 |
| Generator GUI | C++ Qt or C# WPF | WPF is Windows-only (violates the cross-platform constraint); Qt is large (~50 MB) |
| Private key encryption | AES-256-GCM storage | No KDF specified; if passphrase derivation used PBKDF2, it is not resistant to GPU/ASIC |
| License payload | No nonce / iat | Lacks replay protection; the fields covered by the signature were undefined |

---

## 2. Functional Requirements

| ID | Requirement | Priority | Description |
|:----:|--------|:------:|------|
| F1 | **Machine binding activation** | P0 | The license key must be bound to the hardware information of the target computer; changing machines invalidates it |
| F2 | **Offline verification** | P0 | The verification process is entirely local and requires no network connection |
| F3 | **Reusable interface for multiple software** | P0 | The verification module is provided as a **standard library (DLL/.so/.dylib)** that existing software can call uniformly |
| F4 | **License key generation** | P0 | The administrator generates the corresponding license key based on the machine information submitted by the user and distributes it |
| F5 | **Anti-forgery signature** | P0 | The license key must include an asymmetric digital signature (Ed25519) to prevent users from forging a valid license key themselves |
| F6 | **Tamper resistance** | P1 | Prevent users from bypassing verification by modifying local files, rolling back the system time, and similar means |
| F7 | **Hardware change tolerance** | P1 | Allow the activation to remain valid after the user replaces part of the hardware (e.g., the disk) |
| F8 | **Replay protection** | P1 | The license payload contains an issue timestamp (iat) and a random nonce to prevent interception and replay. **Implementation semantics (updated 2026-09-01)**: `VerifyLicense` is an idempotent check (each startup verification does not consume the nonce); the one-time activation interface `ActivateLicense` consumes the nonce, and repeated activation returns -4 |

---

## 3. Non-Functional Requirements

| ID | Requirement | Priority | Description |
|:----:|--------|:------:|------|
| NF1 | **Cross-language invocation** | P0 | Software may use different technology stacks (C#/Python/Delphi/Go, etc.); the verification interface must be universal (C ABI) |
| NF2 | **Zero external dependencies** | P0 | The verification library is a single file with the runtime and the cryptographic implementation statically linked; no dependency needs to be installed in the user environment |
| NF3 | **Private key security** | P0 | The signing private key is kept only by the administrator and must never be leaked to any client; the private key file is encrypted with an Argon2id-derived key + AES-256-GCM |
| NF4 | **Reverse-engineering protection** | P1 | The verification logic needs a certain level of protection to prevent being directly patched to bypass it (symbol stripping, control-flow flattening) |
| NF5 | **Easy integration** | P0 | The cost of integrating verification into existing software should be low — ideally a few lines of code per call |
| NF6 | **Memory safety** | P0 | The core library is free of memory safety vulnerabilities such as buffer overflows / dangling pointers |
| NF7 | **Cross-platform** | P1 | Windows is primary; Linux/macOS must be compilable from the same source code |

---

## 4. User Stories

### Scenario 1: First-Time Activation Flow

```
The user installs the software and runs it for the first time
        │
        ▼
The software calls GenerateMachineCode() to generate a machine code
        │
        ▼
The user submits the machine code to the administrator (email / instant messaging)
        │
        ▼
The administrator uses the generator, imports the private key, enters the machine code, and signs a license key
        │
        ▼
The administrator sends the license key (a single-line Base64 string) back to the user
        │
        ▼
The user enters the license key in the software → the software calls VerifyLicense()
        │
        ▼
The verification library verifies the signature with the public key → weighted fuzzy comparison of machine codes → timestamp check
        │
        ▼
All checks pass → a local activation record is written (including an anti-rollback counter) → the software runs normally
```

### Scenario 2: Daily-Use Verification

- The software automatically invokes the verification interface at startup
- Verification passes → runs normally
- Verification fails → restricts features / prompts for activation / exits the program

### Scenario 3: Hardware Replacement Tolerance

- The user starts the software after replacing the disk
- The verification interface performs a **weighted fuzzy hardware-code match** (motherboard weight 0.7 + disk 0.3; pass when the total score ≥ 0.7)
- If replacing core hardware (the motherboard) makes the total score < 0.7 → the machine is treated as new and must be re-activated

### Scenario 4: Private Key Leak Emergency Response

- The administrator discovers that the private key may have leaked → generates a new key pair (version number +1)
- Newly signed license keys carry `kid` (key version); the verification library embeds a multi-version public key list
- Old license keys remain valid during a transition period; after the transition period ends, license keys signed by the old key are rejected

---

## 5. Boundaries and Constraints

| Constraint | Description |
|--------|------|
| **No network dependency** | A purely offline solution; an online license server is not considered |
| **Standalone desktop application** | The target software is a local client, not a Web/cloud service |
| **One machine one key** | Advanced features such as concurrency-count control, online revocation, and floating licensing are not pursued |
| **Manual authorization** | License keys are generated and issued manually by the administrator; an automated authorization platform is not considered for now |
| **Cross-platform** | Zero-dependency native hardware-code collection and unified source builds implemented for Windows, Linux, and macOS |
| **Single-algorithm principle** | Ed25519 is used uniformly for asymmetric signing; no multiple selectable algorithms are provided, reducing implementation and testing complexity |

---

## 6. Core Deliverables

| ID | Deliverable | Description |
|:----:|--------|------|
| D1 | **Verification engine library** | A Rust-compiled DLL/.so/.dylib, statically linked, exposing a C ABI interface |
| D2 | **License key generator** | A Tauri desktop application (Rust + Web frontend) that signs with the private key to generate license keys |
| D3 | **Multi-language call examples** | Integration examples for C# / Python / Java / Go / Node.js / Delphi, etc. |
| D4 | **Integration documentation** | API documentation, integration steps, and a common-issue troubleshooting guide |

---

## 7. Interface Requirements Draft (API Draft)

### 7.1 C ABI Interface

```c
// Generate the 64-char display machine code of the current machine
// outBuffer: output buffer  |  bufferSize: buffer size (including '\0')
// Returns: actual bytes written (including '\0'), or -1 on failure
int GenerateMachineCode(char* outBuffer, int bufferSize);

// Generate the compact machine code (board_hash:disk_hash) for submission to Master / Generator
// Returns: actual bytes written (including '\0'), or -1 on failure
int GenerateMachineCodeEx(char* outBuffer, int bufferSize);

// Idempotently verify whether the license key is valid (does not consume nonce; for startup checks)
// licenseKey: license key string  |  machineCode: current machine code (may be NULL to collect internally)
// Returns: 1=passed, 0=not activated, -1=machine mismatch, -2=invalid signature, -3=expired, -5=state error, -100=other error
int VerifyLicense(const char* licenseKey, const char* machineCode);

// One-time activation: consumes nonce on success; repeated activation returns -4 (replay detected)
// Returns: 1=passed, 0=not activated, -1=machine mismatch, -2=invalid signature, -3=expired, -4=replay detected, -5=state error, -100=other error
int ActivateLicense(const char* licenseKey, const char* machineCode);

// Load a license key from a file and verify it (missing or empty file returns 0)
// filePath: path to the license key file
// Return value: same as VerifyLicense
int VerifyLicenseFile(const char* filePath);

// Get a detailed description of the most recent error (thread-local)
int GetLastErrorMsg(char* outBuffer, int bufferSize);
```

### 7.2 License Key Payload Structure

```json
{
  "ver": "1.2",
  "kid": "key_001",
  "mid": "a1b2c3d4e5f6...",
  "app": "software_a",
  "iat": 1756166400,
  "exp": 1830297600,
  "nonce": "9f3c1a7b2e8d4f6a",
  "sig": "base64_ed25519_signature"
}
```

> **2026-09-01 update**: the payload version has been upgraded to `1.2`, and the signing scheme has been changed to **deterministic JSON serialization** (fixes review item SEC-02).

**Fields covered by the signature**: the deterministic JSON serialization bytes of all business fields of the License (except `sig`); the `sig` field itself does not participate. Newly added fields are automatically covered by the signature, so the field list no longer needs to be maintained manually.

**Final presentation**: the above JSON is compactly serialized (no whitespace) → Base64URL encoded → a single-line string
Example: `AX1B2C3D4E5F6G7H8I9J0K1L2M3N4O5P6Q7R8S9T0U1V2W3X4Y4Z5`

---

## 8. Technology Stack

| Component | Choice | Rationale |
|------|------|----------|
| Core verification library | **Rust (Edition 2021)** | Statically linked, zero runtime dependencies (satisfies NF2), memory safety (satisfies NF6), and can export a C ABI (satisfies NF1) |
| Asymmetric signing | **Ed25519** (pure-Rust `ed25519-dalek` implementation) | 64-byte signatures, fast verification, no parameter-selection pitfalls, no C dependency |
| Symmetric encryption | **AES-256-GCM** (`aes-gcm` crate) | Used for encrypting the private key file and the local activation record |
| Passphrase derivation | **Argon2id** (`argon2` crate) | PHC 2015 winning algorithm; resistant to GPU/ASIC brute-force cracking |
| Hardware-code hashing | **SHA-256** (`sha2` crate) | Normalizes the hardware code and outputs a fixed length |
| Hardware-code collection | Windows: WMI / Linux: `/sys` + `dmidecode` + `lsblk` / macOS: IOKit `ioreg` + `system_profiler` | Motherboard + disk dimensions, zero-dependency OS-native implementation, fail-closed |
| Interface standard | **C ABI** (`extern "C"` + `#[no_mangle]`) | The de facto standard for cross-language invocation |
| License key format | **Compact JSON + Base64** | Human-readable internal structure; a single line is convenient for transmission |
| Generator GUI | **Tauri 2.x** (Rust backend + Web frontend) | Cross-platform, installer ~5 MB, reuses the Rust cryptographic code |
| Private key protection | **Argon2id-derived + AES-256-GCM encryption**, optional YubiKey/HSM | The software-based scheme is sufficiently secure; the hardware-based scheme targets highly sensitive scenarios |
| Reverse-engineering protection | `strip` + `cargo-strip` + optional Obfuscator-LLVM | Strips symbols and raises the cost of reverse engineering |

### 8.1 Discarded Approaches and Rationale

| Discarded item | Rationale |
|--------|------|
| ~~C++17 + libsodium~~ | libsodium is an external C library, violating NF2; C++ requires manual memory management, violating NF6 |
| ~~OpenSSL RSA-2048~~ | OpenSSL is bulky and depends on the system version; RSA-2048 is disallowed after 2030 in NIST SP 800-131A rev2 |
| ~~RSA-2048 as a selectable dual algorithm~~ | Dual algorithms increase implementation and testing complexity, violate the "single-algorithm principle", and make interoperability error-prone |
| ~~C# WPF generator~~ | Windows-only, violating the cross-platform constraint; introduces a .NET runtime dependency |
| ~~C++ Qt generator~~ | ~50 MB footprint, excessively heavy; language heterogeneity with the core library adds build complexity |
| ~~PBKDF2 passphrase derivation~~ | Not resistant to parallel GPU/ASIC cracking; superseded by Argon2id |

---

## 9. Acceptance Criteria

| ID | Acceptance criterion |
|:----:|--------|
| AC1 | The verification library is a single .dll/.so/.dylib file; no runtime needs to be installed on the target machine |
| AC2 | Running the sample program on a machine that has not been issued a license key: VerifyLicense returns 0 |
| AC3 | A license key signed with the generator returns 1 on the corresponding machine |
| AC4 | Copying the license key to another machine returns -1 (machine mismatch) |
| AC5 | After tampering with any byte of the license key, it returns -2 (invalid signature) |
| AC6 | Setting the system time later than exp returns -3 (expired) |
| AC7 | The C# / Python / Go samples all invoke successfully and verify correctly |
| AC8 | The generator can be packaged and run on Windows / Linux / macOS |
| AC9 | A lost passphrase cannot decrypt the private key file; brute-forcing an 8-character passphrase on a single machine takes > 24 hours |
