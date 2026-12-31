# API 文档

> **English**: [api.md](en/api.md)

> **项目**: 虎符（Hufu）单机软件激活码验证系统
> **版本**: v1.2（2026-09-01 更新：新增 `ActivateLicense`、`VerifyLicense` 改为幂等、载荷版本 1.2）
> **日期**: 2026-08-26（初版）/ 2026-09-01（更新）

本文档覆盖两套接口：

1. **C ABI**（`license_verify.dll` / `.so` / `.dylib`）——供宿主语言（C#、Python、Java、Go、Node.js、Delphi）调用。
2. **Rust Crate API**——供 Rust 项目直接依赖，或二次开发时使用。

---

## 目录

- [1. C ABI 接口](#1-c-abi-接口)
  - [1.1 编译产物](#11-编译产物)
  - [1.2 返回码约定](#12-返回码约定)
  - [1.3 环境变量配置](#13-环境变量配置)
  - [1.4 函数：GenerateMachineCode](#14-函数generatemachinecode)
  - [1.5 函数：GenerateMachineCodeEx](#15-函数generatemachinecodeex)
  - [1.6 函数：VerifyLicense](#16-函数verifylicense)
  - [1.7 函数：ActivateLicense](#17-函数activatelicense)
  - [1.8 函数：VerifyLicenseFile](#18-函数verifylicensefile)
  - [1.9 函数：GetLastErrorMsg](#19-函数getlasterrormsg)
  - [1.10 典型调用流程](#110-典型调用流程)
- [2. Rust Crate API](#2-rust-crate-api)
  - [2.1 lic-crypto](#21-lic-crypto)
  - [2.2 lic-hwinfo](#22-lic-hwinfo)
  - [2.3 lic-license](#23-lic-license)
  - [2.4 lic-verify](#24-lic-verify)
  - [2.5 lic-generator-core](#25-lic-generator-core)
- [3. 数据格式](#3-数据格式)
  - [3.1 激活码格式](#31-激活码格式)
  - [3.2 机器码格式](#32-机器码格式)
  - [3.3 私钥文件格式](#33-私钥文件格式)

---

## 1. C ABI 接口

### 1.1 编译产物

| 平台 | 文件名 | 构建命令 |
|------|--------|----------|
| Windows | `license_verify.dll` | `cargo build -p lic-ffi --release` |
| Linux | `liblicense_verify.so` | 同上 |
| macOS | `liblicense_verify.dylib` | 同上 |

产物位于 `target/release/`。同时生成静态库 `license_verify.lib` / `liblicense_verify.a`，可供静态链接。

### 1.2 返回码约定

所有验证函数遵循统一返回码：

| 返回码 | 常量名 | 含义 |
|:------:|--------|------|
| `1` | `OK` | 验证通过 |
| `0` | `NOT_ACTIVATED` | 未激活——未提供激活码（空/空白）、激活码文件缺失或内容为空（2026-09-01 起真正实现，修复评审 FUN-02） |
| `-1` | `MACHINE_MISMATCH` | 机器不匹配（硬件码低于阈值，或主板维度缺失 fail-closed） |
| `-2` | `BAD_SIGNATURE` | 签名无效（激活码被篡改或公钥不匹配） |
| `-3` | `EXPIRED` | 激活码已过期 |
| `-4` | `REPLAY` | 重放检测——**仅 `ActivateLicense` 返回**（同一激活码重复激活） |
| `-5` | `STATE_ERROR` | 状态文件异常（防回滚/重放防护出错） |
| `-100` | `OTHER` | 其他错误（解码失败、硬件采集失败等） |

> **2026-09-01 语义更新（修复评审 FUN-01）**：`VerifyLicense` 为**幂等校验**，同一激活码可无限次重复验证通过，不再返回 `-4`；`-4` 仅由一次性激活接口 `ActivateLicense` 返回。

### 1.3 环境变量配置

**安全边界（可信公钥、产品标识）一律编译期内嵌，运行时环境变量不参与信任判定。**

| 变量 | 类别 | 作用 | 格式 | 示例 |
|----------|------|------|------|------|
| `LIC_EMBED_PUBLIC_KEYS` | **安全边界（编译期）** | 可信公钥，release 下唯一来源 | `kid=hex64;kid2=hex64` | 构建时设置 |
| `LIC_EMBED_APP_ID` | **安全边界（编译期）** | 期望产品标识，比对载荷 `app` | 字符串 | `yreg_warehouse` |
| `LIC_STATE_SEED` | **安全边界（编译期）** | 防回滚状态密钥派生种子 | 64 位 hex | 见构建说明 |
| `LIC_VERIFY_STATE_DIR` | 运维项（运行时） | 状态文件目录 | 绝对路径 | `C:\ProgramData\myapp\lic` |
| `LIC_VERIFY_IAT_SKEW_SECS` | 运维项（运行时） | 签发时间容差（秒） | 秒数 | `600` |
| `LIC_VERIFY_ROLLBACK_TOLERANCE_SECS` | 运维项（运行时） | 回拨容差（秒） | 秒数 | `604800`（7天） |
| `LIC_VERIFY_KEYS` | **仅 debug** | 运行时注册公钥 | 同上 | 仅开发构建生效 |
| `LIC_VERIFY_APP_ID` | **仅 debug** | 运行时产品标识 | 字符串 | 仅开发构建生效 |

> **为什么公钥不能走运行时环境变量**：本机任意用户都能设置环境变量。若公钥可从运行时读取，
> 攻击者用**同名 kid** 注入自己的公钥即可自签激活码、让全部校验通过——编译期内嵌的信任根形同虚设。
> 该绕过路径已实测复现并封堵（内嵌厂商公钥的 DLL，设一个环境变量即接受攻击者自签的激活码）。
>
> 因此 `LIC_VERIFY_KEYS` / `LIC_VERIFY_APP_ID` **只在 debug 构建生效**，release 下被编译剔除。

**产品标识（`LIC_EMBED_APP_ID`）**：内嵌后，验签通过时会额外比对激活码载荷中的 `app` 字段；
不一致返回 `app mismatch`，激活被拒。未设置则不校验。
校验刻意放在验签**之后**，避免未验签即泄露期望值。

> ⚠️ **`app` 标识一经发布，永久不得更改。**
> 它被签名覆盖，更改等于作废该产品**所有已签发**的激活码。
> 它是与产品显示名**解耦**的不透明标识：产品改名（中文名/英文名/品牌）时**不要**动这个字符串。

> **配置管理模块**（2026-09-01）：验证库提供 `LicenseConfig` 结构体，支持类型安全的配置管理。
> 环境变量在**进程内首次调用**时读取一次并复用；耗时的硬件采集在锁外完成，单次验签与状态持久化由 `with_verifier()` 互斥锁严格串行化。

**状态目录默认值**：
- Windows: `%PROGRAMDATA%\license_verify\`
- Linux: `~/.local/share/license_verify/`
- macOS: `~/.local/share/license_verify/`

> 状态目录存放防回滚计数器与 nonce 池，需保证应用有读写权限。建议每款软件使用独立目录。

### 1.4 函数：GenerateMachineCode

生成当前机器的机器码，供用户提交给管理员签发激活码。

```c
int GenerateMachineCode(char* outBuffer, int bufferSize);
```

**参数**

| 参数 | 类型 | 方向 | 说明 |
|------|------|:----:|------|
| `outBuffer` | `char*` | 输出 | 接收机器码字符串的缓冲区 |
| `bufferSize` | `int` | 输入 | 缓冲区大小（字节） |

**返回值**

- 成功：实际写入的字节数（含 `\0` 终止符）
- 失败：`-1`（缓冲区不足或采集失败，调用 `GetLastErrorMsg` 获取详情）

**缓冲区建议**：256 字节。机器码为 64 字符 hex 字符串。

**示例**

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

### 1.5 函数：GenerateMachineCodeEx

生成当前机器的**紧凑机器码**（`board_hash:disk_hash`），可直接作为母端 `issue --mid` 参数。客户端应优先使用本函数（`GenerateMachineCode` 输出的 64 位 hex 全码不可用于签发）。

```c
int GenerateMachineCodeEx(char* outBuffer, int bufferSize);
```

**参数**

| 参数 | 类型 | 方向 | 说明 |
|------|------|:----:|------|
| `outBuffer` | `char*` | 输出 | 接收紧凑机器码字符串的缓冲区 |
| `bufferSize` | `int` | 输入 | 缓冲区大小（字节） |

**返回值**

- 成功：实际写入的字节数（含 `\0` 终止符）
- 失败：`-1`（缓冲区不足或采集失败，调用 `GetLastErrorMsg` 获取详情）

**缓冲区建议**：256 字节。紧凑机器码为 `32hex:32hex`（65 字符）。

**示例**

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

### 1.6 函数：VerifyLicense

验证激活码是否有效。

```c
int VerifyLicense(const char* licenseKey, const char* machineCode);
```

**参数**

| 参数 | 类型 | 方向 | 说明 |
|------|------|:----:|------|
| `licenseKey` | `const char*` | 输入 | 激活码字符串（Base64 编码），不可为 NULL |
| `machineCode` | `const char*` | 输入 | 当前机器码（紧凑格式 `board_hash:disk_hash`，即 `GenerateMachineCodeEx` 输出）；可为 NULL——由库内部采集。传非空紧凑码可跳过库内重复采集（修复评审 SMELL-01） |

**返回值**

见 [1.2 返回码约定](#12-返回码约定)。

**说明**

- 验证流程：解码 → 载荷版本校验 → 验签 → 时间校验 → 防回滚检查 → 硬件码模糊匹配（fail-closed）。
- **幂等**：不消费 nonce，同一激活码可重复验证通过，适用于「每次启动验证」。
- 若系统时钟被回拨超过 7 天，返回 `-5`（STATE_ERROR）。
- 若需要「激活一次后由宿主自行记录状态」，请使用 [1.7 ActivateLicense](#17-函数activatelicense)。

### 1.7 函数：ActivateLicense

一次性激活：与 `VerifyLicense` 校验逻辑相同，但验证通过后将 nonce 写入本地池；同一激活码重复激活返回 `-4`（REPLAY）。

```c
int ActivateLicense(const char* licenseKey, const char* machineCode);
```

**参数**

| 参数 | 类型 | 方向 | 说明 |
|------|------|:----:|------|
| `licenseKey` | `const char*` | 输入 | 激活码字符串（Base64 编码），不可为 NULL |
| `machineCode` | `const char*` | 输入 | 当前机器码（紧凑格式 `board_hash:disk_hash`，即 `GenerateMachineCodeEx` 输出）；可为 NULL——由库内部采集。传非空紧凑码可跳过库内重复采集（修复评审 SMELL-01） |

**返回值**

见 [1.2 返回码约定](#12-返回码约定)。

**说明**

- 适用于「激活一次后由宿主自行记录激活状态」的集成方式；常规「每次启动验证」请使用 `VerifyLicense`。
- nonce 池上限 1024 条（LRU 淘汰），持久化于状态目录 `nonce_pool.bin`（AES-256-GCM 加密）。

### 1.8 函数：VerifyLicenseFile

从文件读取激活码并验证。文件内容应为单行 Base64 字符串（首尾空白自动去除）。
**文件不存在或内容为空按「未激活」处理（返回 `0`）**——适用于「宿主从未激活过」的判别（修复评审 FUN-02）。

```c
int VerifyLicenseFile(const char* filePath);
```

**参数**

| 参数 | 类型 | 方向 | 说明 |
|------|------|:----:|------|
| `filePath` | `const char*` | 输入 | 激活码文件路径，不可为 NULL |

**返回值**

见 [1.2 返回码约定](#12-返回码约定)。

### 1.9 函数：GetLastErrorMsg

获取当前线程最近一次错误的描述。线程本地存储，线程安全。

```c
int GetLastErrorMsg(char* outBuffer, int bufferSize);
```

**参数**

| 参数 | 类型 | 方向 | 说明 |
|------|------|:----:|------|
| `outBuffer` | `char*` | 输出 | 接收错误描述的缓冲区 |
| `bufferSize` | `int` | 输入 | 缓冲区大小（字节） |

**返回值**

- 有错误：实际写入的字节数（含 `\0`）
- 无错误或缓冲区不足：`0`

**调用时机**：在 `GenerateMachineCode` / `VerifyLicense` / `VerifyLicenseFile` 返回非 `1` 后立即调用。错误信息会被下一次调用覆盖。

### 1.10 典型调用流程

```
┌─────────────────────────────────────────────────┐
│  首次运行（未激活）                                │
│                                                   │
│  GenerateMachineCodeEx(buf, 256)                  │
│      ↓                                            │
│  显示紧凑机器码 → 用户提交给管理员                  │
│      ↓                                            │
│  管理员用生成器/母端签发激活码 → 用户拿到激活码      │
│      ↓                                            │
│  VerifyLicense(licenseKey, NULL)                  │
│      ↓                                            │
│  返回 1 → 激活成功，保存激活码到文件                 │
└─────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────┐
│  后续运行（已激活）                                │
│                                                   │
│  VerifyLicenseFile("license.key")                 │
│      ↓                                            │
│  返回 1 → 正常运行（幂等，可每次启动调用）          │
│  返回 -1 → 机器硬件变更（主板更换），需重新激活      │
│  返回 -3 → 激活码已过期，需重新签发                 │
└─────────────────────────────────────────────────┘
```

---

## 2. Rust Crate API

本项目为 Cargo workspace，各 crate 可独立依赖。

### 2.1 lic-crypto

加密原语封装：Ed25519 签名、AES-256-GCM 对称加密、Argon2id 口令派生。

```toml
[dependencies]
lic-crypto = { path = "../crates/crypto" }
```

**常量**

| 常量 | 值 | 说明 |
|------|:---:|------|
| `PRIVKEY_MAGIC` | `b"LICPRIVKEYv1"` | 私钥文件魔数 |
| `AES_NONCE_LEN` | `12` | AES-GCM nonce 长度（字节） |
| `AES_TAG_LEN` | `16` | GCM 认证标签长度（字节） |
| `ARGON2_SALT_LEN` | `16` | Argon2id 盐长度（字节） |
| `SIGNATURE_LEN` | `64` | Ed25519 签名长度（字节） |
| `PUBLIC_KEY_LEN` | `32` | 公钥长度（字节） |
| `SECRET_KEY_LEN` | `32` | 私钥长度（字节） |

**核心函数**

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

// Argon2id（OWASP 推荐参数：m=64MB, t=3, p=4, output=32B）
pub fn derive_key(password: &[u8], salt: &[u8]) -> Result<[u8; 32], DeriveError>;

// 密钥对
pub struct Keypair { pub public: PublicKey, pub secret: SecretKey }
impl Keypair { pub fn generate() -> Self; }
```

### 2.2 lic-hwinfo

硬件码采集与归一化（主板 + 磁盘）。

```toml
[dependencies]
lic-hwinfo = { path = "../crates/hwinfo" }
```

**类型**

```rust
pub type FieldHash = String; // 32 字符 hex（SHA-256 前 16 字节）

pub struct RawHardwareCode {
    pub board: Option<FieldHash>,
    pub disk: Option<FieldHash>,
}

impl RawHardwareCode {
    pub fn collect() -> Result<Self, HwError>;
    pub fn machine_code(&self) -> String; // 64 字符 hex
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

**模糊匹配**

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

权重说明（fail-closed，2026-09-01 更新）：主板（0.7）+ 磁盘（0.3）。主板与 CPU 物理绑定（换主板即换 CPU），作为主维度——**主板任一方缺失直接判不匹配（与阈值无关）**；磁盘可单独升级，变更不影响匹配。

### 2.3 lic-license

激活码载荷定义、签名、编解码。

```toml
[dependencies]
lic-license = { path = "../crates/license" }
```

**载荷结构**

```rust
pub struct License {
    pub ver: String,   // 载荷版本，当前 "1.2"（v1.2 = 确定性 JSON 签名方案）
    pub kid: String,   // 密钥标识
    pub mid: String,   // 机器硬件码紧凑格式 board_hash:disk_hash
    pub app: String,   // 应用标识
    pub iat: u64,      // 签发时间（Unix 秒）
    pub exp: u64,      // 过期时间（Unix 秒，0=永不过期）
    pub nonce: String, // 16 字节随机数 hex
}

pub struct SignedLicense {
    pub license: License,
    pub sig: String,   // Base64 签名
}
```

**签发（生成器侧）**

```rust
let builder = LicenseBuilder::new("key_001", "software_a", &hardware)
    .iat(1693036800)   // 可选，默认当前时间
    .exp(2000000000);  // 可选，0=永不过期
let signed: SignedLicense = builder.sign(&secret_key);
```

**编解码**

```rust
pub fn encode(signed: &SignedLicense) -> Result<String, EncodeError>;
pub fn decode(s: &str) -> Result<SignedLicense, DecodeError>;
```

编码方式：紧凑 JSON → URL 安全 Base64（无填充）→ 单行字符串。

**验签**

```rust
impl SignedLicense {
    pub fn verify_signature(&self, public: &PublicKey) -> Result<(), LicenseError>;
    pub fn hardware_code(&self) -> Result<HardwareCode, LicenseError>;
}
```

签名覆盖（v1.2 起）：License 全部字段的**确定性 JSON 序列化**（serde 按声明顺序输出，`sig` 不参与；新增字段自动被签名覆盖）。

### 2.4 lic-verify

验证引擎：组合验签、硬件码匹配（fail-closed）、时间校验、防回滚；`verify` 幂等 / `activate` 一次性。

```toml
[dependencies]
lic-verify = { path = "../crates/verify" }
```

**公钥注册表**

```rust
let mut registry = PublicKeyRegistry::new();
registry.add("key_001", public_key);          // PublicKey 类型
registry.add_bytes("key_001", &[u8; 32])?;     // 32 字节原始公钥
registry.get("key_001");                        // → Option<&PublicKey>
```

**配置与验证器**

```rust
pub struct LicenseConfig {
    pub public_keys: HashMap<String, String>,
    pub state_dir: PathBuf,
    pub iat_skew_secs: u64,
    pub rollback_tolerance_secs: u64,
    pub app_id: Option<String>,
}

impl LicenseConfig {
    /// 生产推荐入口：仅使用编译期内嵌 LIC_EMBED_PUBLIC_KEYS / LIC_EMBED_APP_ID
    pub fn from_embedded_only() -> Result<Self, ConfigError>;
    /// 开发便利入口：release 下等价于 from_embedded_only，仅 debug 允许运行时覆盖
    pub fn from_env() -> Result<Self, ConfigError>;
    pub fn validate(&self) -> Result<(), ConfigError>;
}

pub struct Verifier { /* ... */ }

impl Verifier {
    pub fn from_config(config: LicenseConfig) -> Result<Self, VerifyError>;
    pub fn new(state_dir: impl AsRef<Path>, keys: PublicKeyRegistry)
        -> Result<Self, VerifyError>;
    pub fn with_threshold(self, threshold: f64) -> Self;
    /// 幂等校验：可重复调用（每次启动验证），不消费 nonce
    pub fn verify(&mut self, license_key: &str, machine_code: Option<&HardwareCode>)
        -> Result<SignedLicense, VerifyError>;
    /// 一次性激活：验证通过后消费 nonce，重复激活返回 ReplayDetected
    pub fn activate(&mut self, license_key: &str, machine_code: Option<&HardwareCode>)
        -> Result<SignedLicense, VerifyError>;
}
```

`machine_code` 传 `None` 时，库内部自动采集当前机器硬件码。`lic-verify` 同时重导出 `SignedLicense`。

**错误类型**

```rust
pub enum VerifyError {
    BadLicense(String),      // 解码失败 / 载荷版本不支持
    UnknownKid,              // 未知密钥标识
    BadSignature,            // 签名无效
    WrongApp(String),        // 产品标识 app 不匹配（验签通过后校验）
    NotYetValid,             // 尚未生效
    Expired,                 // 已过期
    ReplayDetected,          // 重放（仅 activate 返回）
    MachineMismatch,         // 机器不匹配
    BadHardwareCode,         // 硬件码格式错误
    CollectFailed(String),   // 硬件采集失败
    StateCorrupt(String),    // 状态文件损坏或计数器回滚
    ClockRolledBack,         // 系统时钟回拨
    Io(String),              // IO 错误
    Config(String),          // 配置无效（如未配置公钥）
}
```

### 2.5 lic-generator-core

生成器后端核心：密钥对生成、私钥文件加解密、激活码签发。

```toml
[dependencies]
lic-generator-core = { path = "../crates/generator-core" }
```

**密钥对生成**

```rust
pub fn generate_keypair(kid: impl Into<String>) -> GeneratedKey;
// GeneratedKey { kid: String, secret: SecretKey, public: PublicKey }
```

**私钥文件存储**

```rust
pub fn validate_kid(kid: &str) -> Result<(), KeyStoreError>;
pub fn save_keyfile(kid: &str, secret: &SecretKey, password: &[u8])
    -> Result<Vec<u8>, KeyStoreError>;
pub fn load_keyfile(blob: &[u8], password: &[u8])
    -> Result<(String, SecretKey), KeyStoreError>;
pub fn public_key_hex(public: &PublicKey) -> String;
```

**签发激活码**

```rust
pub fn issue_license(
    secret: &SecretKey,
    kid: &str,
    app: &str,
    hardware: &HardwareCode,
    exp: u64,            // 0 = 永不过期
) -> SignedLicense;

pub fn parse_hardware_code(mid: &str) -> Result<HardwareCode, KeyStoreError>;
```

---

## 3. 数据格式

### 3.1 激活码格式

激活码为单行 URL 安全 Base64 字符串，解码后为紧凑 JSON：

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

| 字段 | 类型 | 说明 |
|------|------|------|
| `ver` | string | 载荷版本，当前 `"1.2"`（验证侧拒绝旧版本） |
| `kid` | string | 密钥标识，用于选择验证公钥 |
| `mid` | string | 机器硬件码，紧凑格式 `board:disk` |
| `app` | string | 应用标识，不同应用隔离 |
| `iat` | u64 | 签发时间（Unix 秒） |
| `exp` | u64 | 过期时间（Unix 秒），`0` 表示永不过期 |
| `nonce` | string | 16 字节随机数 hex，供 `ActivateLicense` 一次性消费 |
| `sig` | string | Ed25519 签名 Base64（对除 `sig` 外全部字段的确定性 JSON 签名） |

### 3.2 机器码格式

机器码为 64 字符 hex 字符串（SHA-256 全文），由两个维度拼接后哈希：

```
SHA-256(board_hash || "|" || disk_hash || "|")
```

每个维度为 SHA-256 前 16 字节的 hex（32 字符）。缺失维度以 `\x00` 占位。

紧凑硬件码格式（嵌入激活码 `mid` 字段）：`board_hash:disk_hash`

### 3.3 私钥文件格式

私钥文件（`.lickey`）二进制布局：

```
偏移    长度    内容
0       12      魔数 "LICPRIVKEYv1"
12      16      Argon2id salt
28      12      AES-GCM nonce
40      可变    ciphertext + 16B GCM tag
```

密文内容：`[1B kid长度][kid字节][32B Ed25519私钥]`

加密方案：Argon2id（m=64MB, t=3, p=4）派生密钥 → AES-256-GCM 加密。
