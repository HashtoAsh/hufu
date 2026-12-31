# License Verification Onboarding Wiki

> **中文版**: [wiki](../wiki.md)

> **Intended audience**: developers who need to onboard license-key verification into their own software
> **Version**: v1.1
> **Platform**: Windows (Linux/macOS: see the note at the end)

This Wiki covers the typical scenario of "**verify at program startup; fall back to restricted mode on failure**". It describes both integration approaches — dynamic library and static linking — plus onboarding examples in six languages: Python / Go / Node.js / Java (Kotlin) / C / C++ / Rust.

---

## Table of Contents

- [1. Overview](#1-overview)
- [2. Onboarding Architecture](#2-onboarding-architecture)
- [3. Quick Onboarding in Five Steps](#3-quick-onboarding-in-five-steps)
- [4. Common Startup Verification Pattern](#4-common-startup-verification-pattern)
- [5. Language-Specific Onboarding](#5-language-specific-onboarding)
  - [5.1 C / C++](#51-c--c)
  - [5.2 Rust](#52-rust)
  - [5.3 Go](#53-go)
  - [5.4 Python](#54-python)
  - [5.5 Java / Kotlin](#55-java--kotlin)
  - [5.6 Node.js](#56-nodejs)
- [6. Machine Code and License Key Flow](#6-machine-code-and-license-key-flow)
- [7. Deployment Checklist](#7-deployment-checklist)
- [8. FAQ](#8-faq)
- [9. Security Notes](#9-security-notes)

---

## 1. Overview

Hufu consists of two parts:

| Component | Form | Purpose |
|------|------|------|
| **Verification library** | `license_verify.dll` / `.lib` | Called by your software to validate license keys |
| **Generator** | Desktop application (administrators only) | Generates key pairs and issues license keys |

Your software only needs to do three things:

1. **Generate the machine code** — collect the local hardware code on first run and display it to the user
2. **Verify the license key** — validate the license key entered by the user at program startup
3. **Branch on the result** — enter full mode on success, restricted mode on failure

### 1.1 Artifacts (Release build)

| File | Size | Purpose |
|------|------|------|
| `license_verify.dll` | ~450 KB | Dynamic library, distributed alongside the program |
| `license_verify.lib` | ~4.4 MB | Static library, linked at compile time (no dll needed) |
| `license_verify.dll.lib` | ~2.5 KB | Import library, used when dynamically linking (dll needed) |
| `license_verify.pdb` | ~1 MB | Debug symbols (may be omitted from distribution) |

### 1.2 C ABI interface

The verification library exports 6 C functions (`extern "C"`, C calling convention):

```c
// Generate the current machine's 64-char hex full code (display/cross-check only)
int GenerateMachineCode(char* out_buffer, int buffer_size);

// Generate the current machine's compact hardware code (board_hash:disk_hash, preferred for issuing)
int GenerateMachineCodeEx(char* out_buffer, int buffer_size);

// Idempotent license verification (pass NULL for machine_code to collect internally)
int VerifyLicense(const char* license_key, const char* machine_code);

// One-time activation (consumes nonce; repeated activation returns -4)
int ActivateLicense(const char* license_key, const char* machine_code);

// Load a license key from a file and verify it (missing or empty file returns 0)
int VerifyLicenseFile(const char* file_path);

// Retrieve the most recent thread-local error message
int GetLastErrorMsg(char* out_buffer, int buffer_size);
```

**Return code conventions** (`VerifyLicense` / `VerifyLicenseFile`):

| Return code | Meaning | Handling suggestion |
|:------:|------|----------|
| `1` | Verification passed | Enter full mode |
| `0` | Not activated | Enter restricted mode |
| `-1` | Machine mismatch (mainboard changed / collection failed) | Prompt for re-activation |
| `-2` | Invalid signature (license key tampered with / public key mismatch / legacy payload) | Prompt that the license key is invalid |
| `-3` | Expired | Prompt for renewal |
| `-4` | Replay — **returned only by `ActivateLicense`** (the same license key activated again) | Prompt that it has already been activated |
| `-5` | State file anomaly | Prompt to check the state directory |
| `-100` | Other error | Call `GetLastErrorMsg` for details |

> **2026-09-01 update**: `VerifyLicense` is an idempotent check — the same license key can pass verification on every startup and no longer returns `-4`; `-4` is only returned by the one-time activation API `ActivateLicense`.

`GenerateMachineCode` returns the number of bytes written (including `\0`), or `-1` on failure.

---

## 2. Onboarding Architecture

```
┌────────────────────────────────────────────────────────────┐
│  你的软件启动流程                                            │
│                                                             │
│  1. 读取本地保存的激活码（文件/注册表）                       │
│         ↓                                                   │
│  2. 调用 VerifyLicense(激活码, NULL)                         │
│         ↓                                                   │
│     ┌───────── 返回 1 ─────────┐                            │
│     │ 完整模式：启用全部功能      │                            │
│     └───────────┬──────────────┘                            │
│                 │ 返回非 1                                   │
│                 ↓                                            │
│  3. 受限模式：禁用核心功能，提示激活                          │
│         ↓                                                   │
│  4. 用户点击"激活" → 生成机器码 → 提交管理员 → 拿到激活码      │
│         ↓                                                   │
│  5. 保存激活码，重新调用 VerifyLicense                        │
└────────────────────────────────────────────────────────────┘
```

### 2.1 Restricted-mode design suggestions

- Keep a single global flag (e.g. `bool g_licensed`) that records the verification result
- Verify once at startup and set the flag
- Core-feature entry points check the flag uniformly; if unlicensed, refuse and prompt

```text
// 受限模式的典型写法（伪代码）
bool is_licensed = (VerifyLicense(license_key, NULL) == 1);

if (is_licensed) {
    start_full_mode();
} else {
    start_limited_mode();   // 隐藏/禁用核心功能，保留"激活"入口
}
```

---

## 3. Quick Onboarding in Five Steps

| Step | Action | Output |
|:----:|------|------|
| 1 | Obtain the verification library `license_verify.dll` | Put it in the same directory as the executable |
| 2 | Configure the public key (environment variable or compile-time embedding) | See [7. Deployment Checklist](#7-deployment-checklist) |
| 3 | Call `VerifyLicense` in the startup flow | Full/restricted mode branching |
| 4 | When not activated, call `GenerateMachineCodeEx` to display the machine code | User submits it to the administrator |
| 5 | Once the user has the license key, save it and verify again | Enter full mode |

---

## 4. Common Startup Verification Pattern

Onboarding is essentially the same in every language; only the FFI syntax differs. The unified flow is as follows (using C as the baseline; other languages are covered in Section 5):

```c
#include <stdio.h>
#include <string.h>

// GenerateMachineCodeEx 输出紧凑格式 board_hash:disk_hash，可直接作母端 license-master issue --mid 参数
extern int GenerateMachineCodeEx(char* out_buffer, int buffer_size);
extern int VerifyLicense(const char* license_key, const char* machine_code);
extern int GetLastErrorMsg(char* out_buffer, int buffer_size);

// 读取本地保存的激活码（示例：从文件读取）
int load_license(char* buf, int size) {
    FILE* f = fopen("license.key", "r");
    if (!f) return -1;
    fgets(buf, size, f);
    fclose(f);
    // 去除换行
    buf[strcspn(buf, "\r\n")] = 0;
    return 0;
}

int main(void) {
    char license[1024];
    int result;

    if (load_license(license, sizeof(license)) == 0) {
        result = VerifyLicense(license, NULL);
    } else {
        result = 0;  // 无激活码，视为未激活
    }

    if (result == 1) {
        // 完整模式
        start_full_mode();
    } else {
        // 受限模式
        char err[512];
        if (result < 0) {
            GetLastErrorMsg(err, sizeof(err));
            printf("验证失败(%d): %s\n", result, err);
        }
        start_limited_mode();

        // 提供激活入口
        char mcode[256];
        GenerateMachineCodeEx(mcode, sizeof(mcode));
        printf("请将机器码提交给管理员: %s\n", mcode);
    }
    return 0;
}
```

---

## 5. Language-Specific Onboarding

### 5.1 C / C++

**Method A: dynamic loading (recommended, no linking configuration needed)**

```c
#include <windows.h>
#include <stdio.h>

typedef int (*fn_gen)(char*, int);
typedef int (*fn_verify)(const char*, const char*);
typedef int (*fn_err)(char*, int);

static HMODULE h = NULL;
static fn_gen Gen = NULL;
static fn_verify Verify = NULL;
static fn_err Err = NULL;

int license_init(void) {
    h = LoadLibraryA("license_verify.dll");
    if (!h) return -1;
    // Gen 绑定 GenerateMachineCodeEx（紧凑格式），输出可直接作母端 license-master issue --mid 参数
    Gen    = (fn_gen)GetProcAddress(h, "GenerateMachineCodeEx");
    Verify = (fn_verify)GetProcAddress(h, "VerifyLicense");
    Err    = (fn_err)GetProcAddress(h, "GetLastErrorMsg");
    return (Gen && Verify && Err) ? 0 : -1;
}
```

**Method B: dynamic linking (link the import library `license_verify.dll.lib`; the dll must be distributed with the program)**

```c
// 声明后直接调用，编译时链接 license_verify.dll.lib
#pragma comment(lib, "license_verify.dll.lib")
// 声明改用 GenerateMachineCodeEx（紧凑格式 board_hash:disk_hash，可直接作母端 license-master issue --mid 参数）
extern int GenerateMachineCodeEx(char*, int);
extern int VerifyLicense(const char*, const char*);
extern int GetLastErrorMsg(char*, int);
```

**Method C: static linking (compiled into the exe, no dll needed)**

Link `license_verify.lib` plus the following system libraries (order may affect linking):

```text
license_verify.lib
windows.0.53.0.lib      # Rust windows crate 静态库，位于 target/release/deps/
bcrypt.lib
advapi32.lib
kernel32.lib
ntdll.lib
userenv.lib
ws2_32.lib
dbghelp.lib
/defaultlib:msvcrt
```

> To get the exact list of system libraries: `cargo rustc -p lic-ffi --release -- --print native-static-libs`
> `windows.0.53.0.lib` is a Rust build artifact; add `target/release/deps/` to the library search path.

---

### 5.2 Rust

If your other projects are also in Rust, **depending on the crates directly is recommended** (source-level, no FFI needed, the simplest approach):

```toml
[dependencies]
lic-verify = { path = "../software_code/crates/verify" }
lic-hwinfo = { path = "../software_code/crates/hwinfo" }
lic-license = { path = "../software_code/crates/license" }
```

```rust
use lic_verify::{PublicKeyRegistry, Verifier};

fn check_license(license_key: &str, state_dir: &std::path::Path) -> bool {
    // 注册公钥（从环境变量或内嵌读取）
    let mut keys = PublicKeyRegistry::new();
    // keys.add_bytes("key_001", &public_key_bytes).unwrap();

    let mut verifier = Verifier::new(state_dir, keys).unwrap();
    verifier.verify(license_key, None).is_ok()
}
```

**If you need to call through the C ABI (to stay uniform with the other languages)**:

```rust
// 动态链接
#[link(name = "license_verify", kind = "dylib")]
extern "C" {
    fn VerifyLicense(license_key: *const std::os::raw::c_char,
                     machine_code: *const std::os::raw::c_char) -> std::os::raw::c_int;
}

// 静态链接
#[link(name = "license_verify", kind = "static")]
extern "C" {
    fn VerifyLicense(license_key: *const std::os::raw::c_char,
                     machine_code: *const std::os::raw::c_char) -> std::os::raw::c_int;
}
```

---

### 5.3 Go

**Method A: dynamic loading (pure Go, Windows)**

```go
package main

import (
    "runtime"
    "syscall"
    "unsafe"
)

var (
    dll            = syscall.NewLazyDLL("license_verify.dll")
    procVerify     = dll.NewProc("VerifyLicense")
    // Bind GenerateMachineCodeEx (compact format), ready for license-master issue --mid
    procGenMachine = dll.NewProc("GenerateMachineCodeEx")
    procLastError  = dll.NewProc("GetLastErrorMsg")
)

func VerifyLicense(key string) int32 {
    // Note: C ABI expects UTF-8/ASCII char*; always use BytePtrFromString (never UTF16PtrFromString)
    cKey, err := syscall.BytePtrFromString(key)
    if err != nil {
        return -100
    }
    r, _, _ := procVerify.Call(uintptr(unsafe.Pointer(cKey)), 0)
    runtime.KeepAlive(cKey)
    return int32(r)
}

// GenerateMachineCodeEx returns compact board_hash:disk_hash for submission to license-master issue --mid
func GenerateMachineCodeEx() string {
    buf := make([]byte, 256)
    r, _, _ := procGenMachine.Call(uintptr(unsafe.Pointer(&buf[0])), uintptr(len(buf)))
    n := int32(r) // cast unsigned uintptr to signed int32 before checking <= 0
    if n <= 0 {
        return ""
    }
    return string(buf[:n-1])
}

func GetLastErrorMsg() string {
    buf := make([]byte, 512)
    r, _, _ := procLastError.Call(uintptr(unsafe.Pointer(&buf[0])), uintptr(len(buf)))
    n := int32(r)
    if n <= 0 {
        return ""
    }
    return string(buf[:n-1])
}
```

**Method B: static linking (cgo)**

```go
/*
#cgo LDFLAGS: -L/path/to/lib -llicense_verify -lbcrypt -ladvapi32 -lws2_32 -luserenv -lntdll -ldbghelp
int VerifyLicense(const char* key, const char* mcode);
*/
import "C"
import "unsafe"

func Verify(key string) int32 {
    cKey := C.CString(key)
    defer C.free(unsafe.Pointer(cKey))
    return int32(C.VerifyLicense(cKey, nil))
}
```

> cgo static linking additionally requires linking `windows.0.53.0.lib` and the system libraries listed above, and requires `CGO_ENABLED=1`.

---

### 5.4 Python

Python loads dynamically with the standard-library `ctypes` (there is no static-linking concept):

```python
import ctypes

lib = ctypes.CDLL("license_verify.dll")

lib.GenerateMachineCodeEx.argtypes = [ctypes.c_char_p, ctypes.c_int]
lib.GenerateMachineCodeEx.restype = ctypes.c_int
lib.VerifyLicense.argtypes = [ctypes.c_char_p, ctypes.c_char_p]
lib.VerifyLicense.restype = ctypes.c_int
lib.GetLastErrorMsg.argtypes = [ctypes.c_char_p, ctypes.c_int]
lib.GetLastErrorMsg.restype = ctypes.c_int


def get_machine_code() -> str:
    buf = ctypes.create_string_buffer(256)
    # GenerateMachineCodeEx 输出紧凑格式 board_hash:disk_hash，可直接作母端 license-master issue --mid 参数
    n = lib.GenerateMachineCodeEx(buf, 256)
    if n < 0:
        raise RuntimeError(_get_error())
    return buf.value.decode()


def is_licensed(license_key: str) -> bool:
    return lib.VerifyLicense(license_key.encode(), None) == 1


def _get_error() -> str:
    buf = ctypes.create_string_buffer(512)
    lib.GetLastErrorMsg(buf, 512)
    return buf.value.decode()
```

---

### 5.5 Java / Kotlin

Java uses **JNA** (dynamic loading, no need to write a JNI bridge):

```java
import com.sun.jna.Library;
import com.sun.jna.Native;

public interface LicenseLib extends Library {
    LicenseLib INSTANCE = Native.load("license_verify", LicenseLib.class);

    // GenerateMachineCodeEx 输出紧凑机器码（board_hash:disk_hash），可直接作母端 license-master issue --mid 参数
    int GenerateMachineCodeEx(byte[] outBuffer, int bufferSize);
    int VerifyLicense(String licenseKey, String machineCode);
    int GetLastErrorMsg(byte[] outBuffer, int bufferSize);
}

public class LicenseGuard {
    public static boolean isLicensed(String key) {
        return LicenseLib.INSTANCE.VerifyLicense(key, null) == 1;
    }

    public static String machineCode() {
        byte[] buf = new byte[256];
        int n = LicenseLib.INSTANCE.GenerateMachineCodeEx(buf, 256);
        return n > 0 ? new String(buf, 0, n - 1) : "";
    }
}
```

> Dependency: `net.java.dev.jna:jna`. Java has no "static linking"; native libraries are always loaded dynamically via JNI/JNA.

---

### 5.6 Node.js

Node.js loads dynamically with `koffi` (modern, no compilation required):

```javascript
const koffi = require('koffi');

const lib = koffi.load('license_verify.dll');
// GenerateMachineCodeEx outputs compact board_hash:disk_hash, ready for license-master issue --mid
const GenerateMachineCodeEx = lib.func('int GenerateMachineCodeEx(uint8_t* outBuffer, int bufferSize)');
const VerifyLicense = lib.func('int VerifyLicense(const char* key, const char* mcode)');
const GetLastErrorMsg = lib.func('int GetLastErrorMsg(uint8_t* outBuffer, int bufferSize)');

function isLicensed(key) {
  return VerifyLicense(key, null) === 1;
}

function machineCode() {
  const buf = Buffer.alloc(256);
  const n = GenerateMachineCodeEx(buf, 256);
  return n > 0 ? buf.toString('utf8', 0, n - 1) : '';
}
```

> Node.js has no static-linking concept; the dll is always loaded dynamically via FFI.

---

## 6. Machine Code and License Key Flow

```
用户软件                         管理员
─────────                        ────────
1. GenerateMachineCodeEx()  ──────►  收到机器码
   （得到紧凑格式 board_hash:disk_hash，各 32 hex，总 65 字符）
                                  
4. 收到激活码，保存并验证 ◄──────── 2. 用生成器签发激活码
   VerifyLicense(激活码, NULL)        （填写 app + 机器码 + 过期日期）

5. 返回 1 → 激活成功
```

- **Machine code**: compact format `board_hash:disk_hash` (32 hex chars each, 65 characters in total, output by `GenerateMachineCodeEx`); a two-dimensional hardware hash based on the mainboard plus the disk that stays stable and unchanged on the same machine, and can be passed directly as the `license-master issue --mid` parameter on the issuer side (the full 64-char hex code is only for display/verification and cannot be used for issuance directly)
- **License key**: a single-line Base64 string containing the hardware code, application identifier, expiration time, and signature
- **Binding**: the license key is bound to the machine code; replacing the mainboard invalidates it (re-activation required); replacing the disk does not affect it

---

## 7. Deployment Checklist

| Item | Description |
|----|------|
| `license_verify.dll` | Place it in the same directory as the program executable (when dynamically linked) |
| Public key configuration | **Compile-time embedded** `LIC_EMBED_PUBLIC_KEYS` (runtime `LIC_VERIFY_KEYS` only applies in debug builds) |
| State directory | Defaults to `%PROGRAMDATA%\license_verify\`; can be overridden with `LIC_VERIFY_STATE_DIR` |
| Product identifier check | **Compile-time embedded** `LIC_EMBED_APP_ID` (e.g. `yreg_warehouse`) rejects codes issued for another product |
| Directory permissions | The state directory needs read/write permissions (it stores the rollback-protection counter and the nonce pool) |
| License key storage | Your program saves it itself (file/registry), written after the first successful activation |

**Public key configuration format**:

```text
LIC_EMBED_PUBLIC_KEYS=key_001=<64-char public key hex>;key_002=<64-char public key hex>
```

> The public key hex is shown on the generator's "Key Management" page. Multiple kids can coexist (key rotation).

**Product identifier check** (recommended):

```text
LIC_EMBED_APP_ID=yreg_warehouse
```

When set, the license payload's `app` field is compared after signature verification; a mismatch
rejects activation (message `app mismatch`). Unset means no check. This prevents activation codes
issued for another product (under the same signing key) from activating this product.

---

## 8. FAQ

**Q1: Verification returns -1 (machine mismatch)?**
The mainboard was replaced. Regenerate the machine code and submit it to the administrator for re-issuance.

**Q2: Verification returns -2 (invalid signature)?**
The client's public key does not match the private key that issued the license key, or the license key has been tampered with. Check that the public key hex and kid embedded as `LIC_EMBED_PUBLIC_KEYS` at build time are consistent.

**Q3: Verification returns -4 (replay)?**
Only `ActivateLicense` (the one-time activation API) returns it. The regular "verify at every startup" flow uses `VerifyLicense`; the same license key can pass verification repeatedly and never returns -4.

**Q4: Does replacing the disk invalidate the license?**
No. Disk weight is 0.3 and mainboard weight is 0.7; only a mainboard replacement triggers re-activation (when mainboard collection fails, it fails closed and is rejected outright).

**Q5: How do I isolate different applications?**

**Preferred** (multi-product commercial setups): **use a separate key pair per product** —
`license-master init --kid <product-kid> --dir <dedicated dir>` — and embed only that product's public key.
Cross-product isolation then rests on **cryptography** (another product's code simply fails to verify),
independent of any string.

**Secondary**: also embed `LIC_EMBED_APP_ID` and compare the payload `app` field after signature
verification, as defence in depth.

> ⚠️ **The `app` identifier must never change once released.** It is covered by the signature, so
> changing it invalidates **every activation code ever issued** for that product. It is an opaque
> identifier **decoupled** from the product's display name; product renames (localised or brand)
> must **not** change this string.

**Q6: Can it be used without a network?**
Yes. The system runs completely offline; the verification library has zero runtime dependencies.

---

## 9. Security Notes

1. **Never embed the private key in the client**. The client only embeds the public key; the private key exists solely in the administrator's encrypted `.lickey` file
2. **Verify the license key only once at startup**; do not call at high frequency (each verification writes to the state file)
3. **Do not delete the state directory casually**; deleting it breaks rollback protection
4. **In production, embed the public key at compile time** (`LIC_EMBED_PUBLIC_KEYS`) so clients cannot tamper with the environment variable
5. **Do not fully trust client-side verification results**. If high-value features are involved, consider a server-side secondary check of the core logic

---

## Appendix: Linux / macOS Notes

> **Cross-platform support (zero external dependencies, fail-closed)**:
> - **Linux**: collects the board dimension from `/sys/class/dmi/id/board_serial` → `product_uuid` → `dmidecode` → `/etc/machine-id`, and the disk dimension from `/sys/block/*/device/serial` (skipping virtual and removable block devices) → `lsblk`.
> - **macOS**: collects the board dimension via IOKit `ioreg` (`IOPlatformExpertDevice`: `IOPlatformSerialNumber` → `IOPlatformUUID`), and the disk dimension via `ioreg` / `system_profiler`.
> - All platforms enforce **fail-closed** semantics: if no valid board/system identifier can be obtained, collection returns an error and refuses activation rather than allowing empty values through.
