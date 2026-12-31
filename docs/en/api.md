# API Documentation

> **中文版**: [api](../api.md)

> **Project**: Hufu (虎符) — offline single-machine software license-key verification system
> **Version**: v1.2 (2026-09-01 update: added `ActivateLicense`; `VerifyLicense` changed to idempotent; payload version 1.2)
> **Date**: 2026-08-26 (initial) / 2026-09-01 (update)

This document covers two interfaces:

1. **C ABI** (`license_verify.dll` / `.so` / `.dylib`) — for host languages (C#, Python, Java, Go, Node.js, Delphi) to call.
2. **Rust Crate API** — for Rust projects to depend on directly, or for secondary development.

---

## Table of Contents

- [1. C ABI Interface](#1-c-abi-interface)
  - [1.1 Build Artifacts](#11-build-artifacts)
  - [1.2 Return Code Conventions](#12-return-code-conventions)
  - [1.3 Environment Variable Configuration](#13-environment-variable-configuration)
  - [1.4 Function: GenerateMachineCode](#14-function-generatemachinecode)
  - [1.5 Function: GenerateMachineCodeEx](#15-function-generatemachinecodeex)
  - [1.6 Function: VerifyLicense](#16-function-verifylicense)
  - [1.7 Function: ActivateLicense](#17-function-activatelicense)
  - [1.8 Function: VerifyLicenseFile](#18-function-verifylicensefile)
  - [1.9 Function: GetLastErrorMsg](#19-function-getlasterrormsg)
  - [1.10 Typical Call Flow](#110-typical-call-flow)
- [2. Rust Crate API](#2-rust-crate-api)
  - [2.1 lic-crypto](#21-lic-crypto)
  - [2.2 lic-hwinfo](#22-lic-hwinfo)
  - [2.3 lic-license](#23-lic-license)
  - [2.4 lic-verify](#24-lic-verify)
  - [2.5 lic-generator-core](#25-lic-generator-core)
- [3. Data Formats](#3-data-formats)
  - [3.1 License Key Format](#31-license-key-format)
  - [3.2 Machine Code Format](#32-machine-code-format)
  - [3.3 Private Key File Format](#33-private-key-file-format)

---

## 1. C ABI Interface

### 1.1 Build Artifacts

| Platform | File name | Build command |
|------|--------|----------|
| Windows | `license_verify.dll` | `cargo build -p lic-ffi --release` |
| Linux | `liblicense_verify.so` | Same as above |
| macOS | `liblicense_verify.dylib` | Same as above |

The artifacts are located in `target/release/`. Static libraries `license_verify.lib` / `liblicense_verify.a` are also produced, for static linking.

### 1.2 Return Code Conventions

All verification functions follow a unified return code:

| Return code | Constant name | Meaning |
|:------:|--------|------|
| `1` | `OK` | Verification passed |
| `0` | `NOT_ACTIVATED` | Not activated — no license key provided (empty/blank), the license key file is missing or its content is empty (actually implemented since 2026-09-01, fixing review item FUN-02) |
| `-1` | `MACHINE_MISMATCH` | Machine mismatch (hardware code below the threshold, or the board dimension is missing, fail-closed) |
| `-2` | `BAD_SIGNATURE` | Invalid signature (license key tampered with, or public key mismatch) |
| `-3` | `EXPIRED` | License key expired |
| `-4` | `REPLAY` | Replay detection — **returned only by `ActivateLicense`** (repeated activation with the same license key) |
| `-5` | `STATE_ERROR` | State file error (anti-rollback / replay protection malfunction) |
| `-100` | `OTHER` | Other errors (decode failure, hardware collection failure, etc.) |

> **2026-09-01 semantic update (fixing review item FUN-01)**: `VerifyLicense` is an **idempotent verification** — the same license key can be re-verified successfully any number of times and no longer returns `-4`; `-4` is returned only by the one-time activation interface `ActivateLicense`.

### 1.3 Environment Variable Configuration

**Security boundaries (trusted public keys, product identifier) are always embedded at compile time.
Runtime environment variables never take part in trust decisions.**

| Variable | Category | Purpose | Format | Example |
|----------|------|------|------|------|
| `LIC_EMBED_PUBLIC_KEYS` | **Security (compile time)** | Trusted public keys; the only source in release | `kid=hex64;kid2=hex64` | Set at build time |
| `LIC_EMBED_APP_ID` | **Security (compile time)** | Expected product id, compared against payload `app` | String | `yreg_warehouse` |
| `LIC_STATE_SEED` | **Security (compile time)** | Seed for the rollback-protection state key | 64-char hex | See build notes |
| `LIC_VERIFY_STATE_DIR` | Operational (runtime) | State file directory | Absolute path | `C:\ProgramData\myapp\lic` |
| `LIC_VERIFY_IAT_SKEW_SECS` | Operational (runtime) | Issued-at skew tolerance (seconds) | Seconds | `600` |
| `LIC_VERIFY_ROLLBACK_TOLERANCE_SECS` | Operational (runtime) | Rollback tolerance (seconds) | Seconds | `604800` (7 days) |
| `LIC_VERIFY_KEYS` | **debug only** | Runtime public keys | Same as above | Honoured only in dev builds |
| `LIC_VERIFY_APP_ID` | **debug only** | Runtime product id | String | Honoured only in dev builds |

> **Why public keys must not come from runtime environment variables**: any local user can set
> environment variables. If the key source were runtime-readable, an attacker could inject their own
> key under the **same kid**, self-sign a license and pass every check — making the compile-time
> embedded trust root worthless. This bypass was reproduced in practice and has been closed
> (a DLL with the vendor key embedded accepted an attacker-signed license after one env var was set).
>
> `LIC_VERIFY_KEYS` / `LIC_VERIFY_APP_ID` are therefore **compiled out in release builds**.

**Product identifier (`LIC_EMBED_APP_ID`)**: when embedded, the payload's `app` field is compared
after signature verification; a mismatch returns `app mismatch` and activation is rejected.
Unset means no check. The check deliberately runs *after* signature verification to avoid leaking
the expected value before verification.

> ⚠️ **The `app` identifier must never change once released.**
> It is covered by the signature, so changing it invalidates **every activation code ever issued**
> for that product. It is an opaque identifier **decoupled** from the product's display name:
> renaming the product (localised or brand name) must **not** change this string.

> **In-process caching** (2026-09-01, fixing review items SMELL-01/02): the verification library caches the verifier (including the public key registry and the state directory) as a process-level singleton;
> environment variables are read once at the **first in-process call** and then reused; multi-threaded calls within the same process are serialized by a Mutex.
> To switch public keys / the state directory, restart the host process.

**State directory defaults**:
- Windows: `%PROGRAMDATA%\license_verify\`
- Linux: `~/.local/share/license_verify/`
- macOS: `~/.local/share/license_verify/`

> The state directory stores the anti-rollback counter and the nonce pool; the application must have read/write permission on it. It is recommended that each piece of software use its own dedicated directory.

### 1.4 Function: GenerateMachineCode

Generates the machine code of the current machine, for the user to submit to the administrator for issuing a license key.

```c
int GenerateMachineCode(char* outBuffer, int bufferSize);
```

**Parameters**

| Parameter | Type | Direction | Description |
|------|------|:----:|------|
| `outBuffer` | `char*` | Output | Buffer that receives the machine code string |
| `bufferSize` | `int` | Input | Buffer size (bytes) |

**Return value**

- On success: the number of bytes actually written (including the `\0` terminator)
- On failure: `-1` (insufficient buffer or collection failure; call `GetLastErrorMsg` for details)

**Suggested buffer size**: 256 bytes. The machine code is a 64-character hex string.

**Example**

```c
char buf[256];
int len = GenerateMachineCode(buf, sizeof(buf));
if (len < 0) {
    char err[512];
    GetLastErrorMsg(err, sizeof(err));
    fprintf(stderr, "error: %s\n", err);
} else {
    printf("Machine code: %s\n", buf);
}
```

### 1.5 Function: GenerateMachineCodeEx

Generates the current machine's **compact machine code** (`board_hash:disk_hash`), which can be passed directly as the `issue --mid` argument on the issuing (master) side. Clients should prefer this function (the full 64-character hex machine code produced by `GenerateMachineCode` cannot be used for issuing).

```c
int GenerateMachineCodeEx(char* outBuffer, int bufferSize);
```

**Parameters**

| Parameter | Type | Direction | Description |
|------|------|:----:|------|
| `outBuffer` | `char*` | Output | Buffer that receives the compact machine code string |
| `bufferSize` | `int` | Input | Buffer size (bytes) |

**Return value**

- On success: the number of bytes actually written (including the `\0` terminator)
- On failure: `-1` (insufficient buffer or collection failure; call `GetLastErrorMsg` for details)

**Suggested buffer size**: 256 bytes. The compact machine code is `32hex:32hex` (65 characters).

**Example**

```c
char buf[256];
int len = GenerateMachineCodeEx(buf, sizeof(buf));
if (len < 0) {
    char err[512];
    GetLastErrorMsg(err, sizeof(err));
    fprintf(stderr, "error: %s\n", err);
} else {
    printf("Machine code (compact): %s\n", buf);
}
```

### 1.6 Function: VerifyLicense

Verifies whether a license key is valid.

```c
int VerifyLicense(const char* licenseKey, const char* machineCode);
```

**Parameters**

| Parameter | Type | Direction | Description |
|------|------|:----:|------|
| `licenseKey` | `const char*` | Input | License key string (Base64-encoded); must not be NULL |
| `machineCode` | `const char*` | Input | Current machine code (compact format `board_hash:disk_hash`, i.e. the output of `GenerateMachineCodeEx`); may be NULL — collected internally by the library. Passing a non-empty compact code skips the library's repeated in-process collection (fixing review item SMELL-01) |

**Return value**

See [1.2 Return Code Conventions](#12-return-code-conventions).

**Notes**

- Verification flow: decode → payload version check → signature verification → time check → anti-rollback check → fuzzy matching of the hardware code (fail-closed).
- **Idempotent**: no nonce is consumed; the same license key can be re-verified successfully any number of times, suitable for "verify at every startup".
- If the system clock has been rolled back by more than 7 days, `-5` (STATE_ERROR) is returned.
- If you need "activate once and let the host record the state itself", use [1.7 ActivateLicense](#17-function-activatelicense).

### 1.7 Function: ActivateLicense

One-time activation: the verification logic is the same as `VerifyLicense`, but after verification passes, the nonce is written to the local pool; activating the same license key again returns `-4` (REPLAY).

```c
int ActivateLicense(const char* licenseKey, const char* machineCode);
```

**Parameters**

| Parameter | Type | Direction | Description |
|------|------|:----:|------|
| `licenseKey` | `const char*` | Input | License key string (Base64-encoded); must not be NULL |
| `machineCode` | `const char*` | Input | Current machine code (compact format `board_hash:disk_hash`, i.e. the output of `GenerateMachineCodeEx`); may be NULL — collected internally by the library. Passing a non-empty compact code skips the library's repeated in-process collection (fixing review item SMELL-01) |

**Return value**

See [1.2 Return Code Conventions](#12-return-code-conventions).

**Notes**

- Suitable for the integration style of "activate once, then the host records the activation state itself"; for the regular "verify at every startup" flow, use `VerifyLicense`.
- The nonce pool holds up to 1024 entries (LRU eviction), persisted in the state directory as `nonce_pool.bin` (AES-256-GCM encrypted).

### 1.8 Function: VerifyLicenseFile

Reads a license key from a file and verifies it. The file content should be a single-line Base64 string (leading/trailing whitespace is stripped automatically).
**A missing file or empty content is treated as "not activated" (returns `0`)** — suitable for determining that "the host has never been activated" (fixing review item FUN-02).

```c
int VerifyLicenseFile(const char* filePath);
```

**Parameters**

| Parameter | Type | Direction | Description |
|------|------|:----:|------|
| `filePath` | `const char*` | Input | License key file path; must not be NULL |

**Return value**

See [1.2 Return Code Conventions](#12-return-code-conventions).

### 1.9 Function: GetLastErrorMsg

Retrieves the description of the most recent error of the current thread. Thread-local storage; thread-safe.

```c
int GetLastErrorMsg(char* outBuffer, int bufferSize);
```

**Parameters**

| Parameter | Type | Direction | Description |
|------|------|:----:|------|
| `outBuffer` | `char*` | Output | Buffer that receives the error description |
| `bufferSize` | `int` | Input | Buffer size (bytes) |

**Return value**

- An error exists: the number of bytes actually written (including `\0`)
- No error or insufficient buffer: `0`

**When to call**: call it immediately after `GenerateMachineCode` / `VerifyLicense` / `VerifyLicenseFile` returns a value other than `1`. The error message is overwritten by the next call.

### 1.10 Typical Call Flow

```
┌───────────────────────────────────────────────────────────────────────┐
│   First run (not activated)                                           │
│                                                                       │
│   GenerateMachineCodeEx(buf, 256)                                     │
│      ↓                                                                │
│   Show compact machine code → user submits to the admin               │
│      ↓                                                                │
│   Admin issues a license key with Generator/Master; user receives it  │
│      ↓                                                                │
│   VerifyLicense(licenseKey, NULL)                                     │
│      ↓                                                                │
│   Returns 1 → activation succeeded; save the license key to a file    │
└───────────────────────────────────────────────────────────────────────┘

┌───────────────────────────────────────────────────────────────────────┐
│   Subsequent runs (already activated)                                 │
│                                                                       │
│   VerifyLicenseFile("license.key")                                    │
│      ↓                                                                │
│   Returns 1 → normal run (idempotent; callable at every startup)      │
│   Returns -1 → hardware changed (motherboard replaced); re-activate   │
│   Returns -3 → license key expired; reissue required                  │
└───────────────────────────────────────────────────────────────────────┘
```

---

## 2. Rust Crate API

This project is a Cargo workspace; each crate can be depended on independently.

### 2.1 lic-crypto

Cryptographic primitive wrappers: Ed25519 signing, AES-256-GCM symmetric encryption, Argon2id password-based key derivation.

```toml
[dependencies]
lic-crypto = { path = "../crates/crypto" }
```

**Constants**

| Constant | Value | Description |
|------|:---:|------|
| `PRIVKEY_MAGIC` | `b"LICPRIVKEYv1"` | Private key file magic |
| `AES_NONCE_LEN` | `12` | AES-GCM nonce length (bytes) |
| `AES_TAG_LEN` | `16` | GCM authentication tag length (bytes) |
| `ARGON2_SALT_LEN` | `16` | Argon2id salt length (bytes) |
| `SIGNATURE_LEN` | `64` | Ed25519 signature length (bytes) |
| `PUBLIC_KEY_LEN` | `32` | Public key length (bytes) |
| `SECRET_KEY_LEN` | `32` | Secret key length (bytes) |

**Core functions**

```rust
// Ed25519
pub fn sign(secret: &SecretKey, msg: &[u8]) -> Signature;
pub fn verify(public: &PublicKey, msg: &[u8], sig: &Signature) -> Result<(), VerifyError>;
pub fn signature_to_base64(sig: &Signature) -> String;
pub fn signature_from_base64(s: &str) -> Result<Signature, ...>;

// AES-256-GCM
pub fn encrypt(key: &[u8; 32], plaintext: &[u8]) -> Result<Vec<u8>, EncryptionError>;
pub fn decrypt(key: &[u8; 32], ciphertext: &[u8]) -> Result<Vec<u8>, DecryptionError>;
pub fn encrypt_with_nonce(key: &[u8; 32], nonce: &[u8; 12], plaintext: &[u8])
    -> Result<Vec<u8>, EncryptionError>;
pub fn decrypt_with_nonce(key: &[u8; 32], nonce: &[u8; 12], ciphertext: &[u8])
    -> Result<Vec<u8>, DecryptionError>;

// Argon2id (OWASP recommended parameters: m=64MB, t=3, p=4, output=32B)
pub fn derive_key(password: &[u8], salt: &[u8]) -> Result<[u8; 32], DeriveError>;

// Keypair
pub struct Keypair { pub public: PublicKey, pub secret: SecretKey }
impl Keypair { pub fn generate() -> Self; }
```

### 2.2 lic-hwinfo

Hardware code collection and normalization (board + disk).

```toml
[dependencies]
lic-hwinfo = { path = "../crates/hwinfo" }
```

**Types**

```rust
pub type FieldHash = String; // 32-character hex (first 16 bytes of SHA-256)

pub struct RawHardwareCode {
    pub board: Option<FieldHash>,
    pub disk: Option<FieldHash>,
}

impl RawHardwareCode {
    pub fn collect() -> Result<Self, HwError>;
    pub fn machine_code(&self) -> String; // 64-character hex
}

pub struct HardwareCode {
    pub board: Option<String>,
    pub disk: Option<String>,
}

impl HardwareCode {
    pub fn from_raw(raw: &RawHardwareCode) -> Self;
    pub fn to_compact(&self) -> String;  // "board:disk"
    pub fn from_compact(s: &str) -> Option<Self>;
}
```

**Fuzzy matching**

```rust
pub const W_BOARD: f64 = 0.7;
pub const W_DISK: f64 = 0.3;
pub const DEFAULT_THRESHOLD: f64 = 0.7;

pub enum HardwareMatch { Match, Mismatch }

pub fn fuzzy_match(
    current: &HardwareCode,
    expected: &HardwareCode,
    threshold: f64,
) -> HardwareMatch;
```

Weight notes (fail-closed, 2026-09-01 update): board (0.7) + disk (0.3). The board is physically bound to the CPU (replacing the board means replacing the CPU) and serves as the primary dimension — **if either side's board is missing, the match fails directly (regardless of the threshold)**; the disk can be upgraded independently, and such a change does not affect the match.

### 2.3 lic-license

License key payload definition, signing, and encoding/decoding.

```toml
[dependencies]
lic-license = { path = "../crates/license" }
```

**Payload structure**

```rust
pub struct License {
    pub ver: String,   // Payload version, currently "1.2" (v1.2 = deterministic JSON signing scheme)
    pub kid: String,   // Key identifier
    pub mid: String,   // Machine hardware code in compact format board_hash:disk_hash
    pub app: String,   // Application identifier
    pub iat: u64,      // Issued at (Unix seconds)
    pub exp: u64,      // Expiration time (Unix seconds; 0 = never expires)
    pub nonce: String, // 16-byte random nonce as hex
}

pub struct SignedLicense {
    pub license: License,
    pub sig: String,   // Base64 signature
}
```

**Issuing (generator side)**

```rust
let builder = LicenseBuilder::new("key_001", "software_a", &hardware)
    .iat(1693036800)   // optional; defaults to the current time
    .exp(2000000000);  // optional; 0 = never expires
let signed: SignedLicense = builder.sign(&secret_key);
```

**Encoding/decoding**

```rust
pub fn encode(signed: &SignedLicense) -> Result<String, EncodeError>;
pub fn decode(s: &str) -> Result<SignedLicense, DecodeError>;
```

Encoding scheme: compact JSON → URL-safe Base64 (no padding) → single-line string.

**Signature verification**

```rust
impl SignedLicense {
    pub fn verify_signature(&self, public: &PublicKey) -> Result<(), LicenseError>;
    pub fn hardware_code(&self) -> Result<HardwareCode, LicenseError>;
}
```

Signature coverage (since v1.2): the **deterministic JSON serialization** of all fields of `License` (serde outputs them in declaration order; `sig` is not included; newly added fields are automatically covered by the signature).

### 2.4 lic-verify

Verification engine: combines signature verification, hardware code matching (fail-closed), time checks, and anti-rollback; `verify` is idempotent / `activate` is one-time.

```toml
[dependencies]
lic-verify = { path = "../crates/verify" }
```

**Public key registry**

```rust
let mut registry = PublicKeyRegistry::new();
registry.add("key_001", public_key);          // PublicKey type
registry.add_bytes("key_001", &[u8; 32])?;     // 32-byte raw public key
registry.get("key_001");                        // → Option<&PublicKey>
```

**Configuration & Verifier**

```rust
pub struct LicenseConfig {
    pub public_keys: HashMap<String, String>,
    pub state_dir: PathBuf,
    pub iat_skew_secs: u64,
    pub rollback_tolerance_secs: u64,
    pub app_id: Option<String>,
}

impl LicenseConfig {
    /// Recommended production entry: honours only compile-time LIC_EMBED_PUBLIC_KEYS / LIC_EMBED_APP_ID
    pub fn from_embedded_only() -> Result<Self, ConfigError>;
    /// Dev convenience entry: identical to from_embedded_only in release; honours runtime overrides in debug only
    pub fn from_env() -> Result<Self, ConfigError>;
    pub fn validate(&self) -> Result<(), ConfigError>;
}

pub struct Verifier { /* ... */ }

impl Verifier {
    pub fn from_config(config: LicenseConfig) -> Result<Self, VerifyError>;
    pub fn new(state_dir: impl AsRef<Path>, keys: PublicKeyRegistry)
        -> Result<Self, VerifyError>;
    pub fn with_threshold(self, threshold: f64) -> Self;
    /// Idempotent verification: can be called repeatedly (verify at every startup); does not consume the nonce
    pub fn verify(&mut self, license_key: &str, machine_code: Option<&HardwareCode>)
        -> Result<SignedLicense, VerifyError>;
    /// One-time activation: consumes the nonce after verification passes; repeated activation returns ReplayDetected
    pub fn activate(&mut self, license_key: &str, machine_code: Option<&HardwareCode>)
        -> Result<SignedLicense, VerifyError>;
}
```

When `machine_code` is `None`, the library automatically collects the current machine's hardware code internally. `lic-verify` also re-exports `SignedLicense`.

**Error types**

```rust
pub enum VerifyError {
    BadLicense(String),      // decode failure / unsupported payload version
    UnknownKid,              // unknown key identifier
    BadSignature,            // invalid signature
    WrongApp(String),        // product app_id mismatch (checked after signature verification)
    NotYetValid,             // not yet valid
    Expired,                 // expired
    ReplayDetected,          // replay (returned only by activate)
    MachineMismatch,         // machine mismatch
    BadHardwareCode,         // malformed hardware code
    CollectFailed(String),   // hardware collection failed
    StateCorrupt(String),    // state file corrupted or counter rolled back
    ClockRolledBack,         // system clock rolled back
    Io(String),              // IO error
    Config(String),          // invalid configuration (e.g., no public keys configured)
}
```

### 2.5 lic-generator-core

Generator backend core: keypair generation, private key file encryption/decryption, license key issuing.

```toml
[dependencies]
lic-generator-core = { path = "../crates/generator-core" }
```

**Keypair generation**

```rust
pub fn generate_keypair(kid: impl Into<String>) -> GeneratedKey;
// GeneratedKey { kid: String, secret: SecretKey, public: PublicKey }
```

**Private key file storage**

```rust
pub fn validate_kid(kid: &str) -> Result<(), KeyStoreError>;
pub fn save_keyfile(kid: &str, secret: &SecretKey, password: &[u8])
    -> Result<Vec<u8>, KeyStoreError>;
pub fn load_keyfile(blob: &[u8], password: &[u8])
    -> Result<(String, SecretKey), KeyStoreError>;
pub fn public_key_hex(public: &PublicKey) -> String;
```

**Issuing a license key**

```rust
pub fn issue_license(
    secret: &SecretKey,
    kid: &str,
    app: &str,
    hardware: &HardwareCode,
    exp: u64,            // 0 = never expires
) -> SignedLicense;

pub fn parse_hardware_code(mid: &str) -> Result<HardwareCode, KeyStoreError>;
```

---

## 3. Data Formats

### 3.1 License Key Format

A license key is a single-line, URL-safe Base64 string that decodes to compact JSON:

```json
{
  "ver": "1.2",
  "kid": "key_001",
  "mid": "a1b2...:c3d4...",
  "app": "software_a",
  "iat": 1693036800,
  "exp": 2000000000,
  "nonce": "9f8e7d6c5b4a3210",
  "sig": "c8d9...=="
}
```

| Field | Type | Description |
|------|------|------|
| `ver` | string | Payload version; currently `"1.2"` (the verification side rejects older versions) |
| `kid` | string | Key identifier; used to select the verification public key |
| `mid` | string | Machine hardware code in compact format `board:disk` |
| `app` | string | Application identifier; isolates different applications |
| `iat` | u64 | Issued at (Unix seconds) |
| `exp` | u64 | Expiration time (Unix seconds); `0` means never expires |
| `nonce` | string | 16-byte random nonce as hex, consumed one-time by `ActivateLicense` |
| `sig` | string | Ed25519 signature in Base64 (deterministic JSON signature over all fields except `sig`) |

### 3.2 Machine Code Format

The machine code is a 64-character hex string (full SHA-256 digest), computed by hashing the concatenation of the two dimensions:

```
SHA-256(board_hash || "|" || disk_hash || "|")
```

Each dimension is the hex of the first 16 bytes of SHA-256 (32 characters). A missing dimension is padded with `\x00`.

Compact hardware code format (embedded in the `mid` field of a license key): `board_hash:disk_hash`

### 3.3 Private Key File Format

Binary layout of the private key file (`.lickey`):

```
Offset  Length    Content
0       12        Magic "LICPRIVKEYv1"
12      16        Argon2id salt
28      12        AES-GCM nonce
40      variable  ciphertext + 16B GCM tag
```

Ciphertext content: `[1B kid length][kid bytes][32B Ed25519 secret key]`

Encryption scheme: key derived via Argon2id (m=64MB, t=3, p=4) → encrypted with AES-256-GCM.
