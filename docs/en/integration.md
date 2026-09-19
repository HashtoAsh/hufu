# Integration Guide

> **中文版**: [integration](../integration.md)

> **Project**: Hufu (虎符) — standalone software license-key verification system
> **Version**: v1.2
> **Date**: 2026-09-02

This guide helps developers complete the integration within 30 minutes. It covers DLL deployment, public key configuration, language-specific call examples, and frequently asked questions.

---

## Table of Contents

- [1. Prerequisites](#1-prerequisites)
- [2. Quick Start (5 minutes)](#2-quick-start-5-minutes)
- [3. Language-Specific Integration](#3-language-specific-integration)
  - [3.1 C# / .NET](#31-c--net)
  - [3.2 Python](#32-python)
  - [3.3 Go](#33-go)
  - [3.4 Node.js](#34-nodejs)
  - [3.5 Java](#35-java)
  - [3.6 Delphi](#36-delphi)
  - [3.7 C/C++](#37-cc)
- [4. Using the Generator](#4-using-the-generator)
- [5. Deployment Checklist](#5-deployment-checklist)
- [6. FAQ](#6-faq)

---

## 1. Prerequisites

### 1.1 Obtain the Verification Library

```bash
# 编译 Release 版本
cargo build -p lic-ffi --release
```

Artifacts are located in `target/release/`:

| Platform | File |
|------|------|
| Windows | `license_verify.dll` |
| Linux | `liblicense_verify.so` |
| macOS | `liblicense_verify.dylib` |

Copy the shared library to the same directory as your application executable, or add it to the system search path.

### 1.2 Obtain the Generator

```bash
cd apps/generator
cargo tauri build
```

Artifacts are located in `src-tauri/target/release/`; on Windows a `.msi` / `.exe` installer is produced.

### 1.3 Generate a Key Pair

1. Launch the generator application
2. Go to the "Key Management" page
3. Fill in the key identifier (kid, e.g., `key_001`) and an encryption passphrase (at least 8 characters)
4. Click "Generate and export private key file" and save the `.lickey` file (keep it safe!)
5. Copy the displayed public key hex (64 characters) for the next step of configuration

---

## 2. Quick Start (5 minutes)

Using Windows + C# as an example:

**Step 1**: Copy `license_verify.dll` to the application output directory.

**Step 2**: Set an environment variable to register the public key:

```
set LIC_VERIFY_KEYS=key_001=9a3f...e1b2
```

Obtain the public key hex from the generator (see [1.3](#13-generate-a-key-pair)).

**Step 3**: Call the verification:

```csharp
// 生成机器码（首次运行）
string machineCode = LicenseVerify.GetMachineCode();
// → 将机器码提交给管理员

// 验证激活码（用户拿到激活码后）
bool ok = LicenseVerify.Verify(licenseKey);
```

Done. See the detailed per-language steps below.

---

## 3. Language-Specific Integration

All language examples are in the `examples/` directory and can be run directly.

### 3.1 C# / .NET

**Project file**: `examples/csharp/Program.cs`

```csharp
using System.Runtime.InteropServices;
using System.Text;

public static class LicenseVerify
{
    private const string LibName = "license_verify.dll";

    // GenerateMachineCodeEx 输出紧凑机器码（board_hash:disk_hash），可直接作为母端 license-master issue --mid 参数
    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
    private static extern int GenerateMachineCodeEx(StringBuilder outBuffer, int bufferSize);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
    private static extern int VerifyLicense(string licenseKey, string? machineCode);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl, CharSet = CharSet.Ansi)]
    private static extern int GetLastErrorMsg(StringBuilder outBuffer, int bufferSize);

    public static string GetMachineCode()
    {
        var sb = new StringBuilder(256);
        int len = GenerateMachineCodeEx(sb, sb.Capacity);
        if (len < 0) throw new Exception("生成失败: " + GetError());
        return sb.ToString(0, len - 1);
    }

    public static bool Verify(string licenseKey)
        => VerifyLicense(licenseKey, null) == 1;

    public static string GetError()
    {
        var sb = new StringBuilder(512);
        GetLastErrorMsg(sb, sb.Capacity);
        return sb.ToString();
    }
}
```

**Run**:

```bash
cd examples/csharp
dotnet run
```

**Return code mapping**:

| Return code | Meaning |
|:------:|------|
| 1 | Passed |
| 0 | Not activated |
| -1 | Machine mismatch |
| -2 | Invalid signature |
| -3 | Expired |
| -4 | Replay detected (returned only by the one-time activation API `ActivateLicense`) |
| -5 | Abnormal state |

> **2026-09-01 update**: `VerifyLicense` is an idempotent check — the same license key can be verified successfully any number of times (e.g., on every startup) and no longer returns -4.

### 3.2 Python

**Project file**: `examples/python/verify_example.py`

```python
import ctypes
import os

# 加载动态库
lib = ctypes.CDLL("./license_verify.dll")

# 函数签名
lib.GenerateMachineCodeEx.argtypes = [ctypes.c_char_p, ctypes.c_int]
lib.GenerateMachineCodeEx.restype = ctypes.c_int

lib.VerifyLicense.argtypes = [ctypes.c_char_p, ctypes.c_char_p]
lib.VerifyLicense.restype = ctypes.c_int

lib.GetLastErrorMsg.argtypes = [ctypes.c_char_p, ctypes.c_int]
lib.GetLastErrorMsg.restype = ctypes.c_int

def get_machine_code():
    buf = ctypes.create_string_buffer(256)
    # GenerateMachineCodeEx 输出紧凑格式 board_hash:disk_hash，可直接作为母端 license-master issue --mid 参数
    length = lib.GenerateMachineCodeEx(buf, 256)
    if length < 0:
        raise RuntimeError(get_error())
    return buf.value.decode()

def verify(license_key):
    return lib.VerifyLicense(license_key.encode(), None) == 1

def get_error():
    buf = ctypes.create_string_buffer(512)
    lib.GetLastErrorMsg(buf, 512)
    return buf.value.decode()
```

**Run**:

```bash
cd examples/python
python verify_example.py
```

### 3.3 Go

**Project file**: `examples/go/main.go`

```go
//#cgo LDFLAGS: -L. -llicense_verify
//#include <stdlib.h>
//int GenerateMachineCodeEx(char*, int);
//int VerifyLicense(const char*, const char*);
//int GetLastErrorMsg(char*, int);
import "C"
import (
    "unsafe"
)

func GetMachineCode() (string, error) {
    buf := make([]byte, 256)
    // GenerateMachineCodeEx 输出紧凑格式 board_hash:disk_hash，可直接作为母端 license-master issue --mid 参数
    n := C.GenerateMachineCodeEx((*C.char)(unsafe.Pointer(&buf[0])), C.int(256))
    if n < 0 {
        return "", errors.New(getError())
    }
    return string(buf[:n-1]), nil
}

func Verify(licenseKey string) bool {
    cKey := C.CString(licenseKey)
    defer C.free(unsafe.Pointer(cKey))
    return C.VerifyLicense(cKey, nil) == 1
}
```

**Run**:

```bash
cd examples/go
# 将 license_verify.dll 放到当前目录
go run main.go
```

### 3.4 Node.js

**Project file**: `examples/nodejs/verify_example.js`

```javascript
const ffi = require('ffi-napi');

const lib = new ffi.Library('./license_verify', {
  GenerateMachineCodeEx: ['int', ['char*', 'int']],
  VerifyLicense: ['int', ['string', 'string']],
  GetLastErrorMsg: ['int', ['char*', 'int']],
});

function getMachineCode() {
  const buf = Buffer.alloc(256);
  // GenerateMachineCodeEx 输出紧凑格式 board_hash:disk_hash，可直接作为母端 license-master issue --mid 参数
  const len = lib.GenerateMachineCodeEx(buf, 256);
  if (len < 0) throw new Error(getError());
  return buf.toString('utf8', 0, len - 1);
}

function verify(licenseKey) {
  return lib.VerifyLicense(licenseKey, null) === 1;
}
```

**Run**:

```bash
cd examples/nodejs
npm install
node verify_example.js
```

### 3.5 Java

**Project file**: `examples/java/VerifyExample.java`

Uses JNA (Java Native Access); no JNI bridging code is required.

```java
import com.sun.jna.Library;
import com.sun.jna.Native;
import com.sun.jna.Pointer;

public class VerifyExample {
    public interface LicenseLib extends Library {
        // GenerateMachineCodeEx 输出紧凑机器码（board_hash:disk_hash），可直接作为母端 license-master issue --mid 参数
        int GenerateMachineCodeEx(byte[] outBuffer, int bufferSize);
        int VerifyLicense(String licenseKey, String machineCode);
        int GetLastErrorMsg(byte[] outBuffer, int bufferSize);
    }

    public static void main(String[] args) {
        LicenseLib lib = Native.load("license_verify", LicenseLib.class);

        byte[] buf = new byte[256];
        int len = lib.GenerateMachineCodeEx(buf, 256);
        // ...
    }
}
```

**Run**:

```bash
cd examples/java
javac -cp jna.jar VerifyExample.java
java -cp .:jna.jar VerifyExample
```

### 3.6 Delphi

**Project file**: `examples/delphi/VerifyExample.dpr`

```pascal
// GenerateMachineCodeEx 输出紧凑机器码（board_hash:disk_hash），可直接作为母端 license-master issue --mid 参数
function GenerateMachineCodeEx(outBuffer: PAnsiChar; bufferSize: Integer): Integer; cdecl; external 'license_verify.dll';
function VerifyLicense(licenseKey, machineCode: PAnsiChar): Integer; cdecl; external 'license_verify.dll';
function GetLastErrorMsg(outBuffer: PAnsiChar; bufferSize: Integer): Integer; cdecl; external 'license_verify.dll';
```

**Run**: Open the `.dpr` file in the Delphi IDE to compile and run.

### 3.7 C/C++

```c
#include <stdio.h>

// GenerateMachineCodeEx 输出紧凑格式 board_hash:disk_hash，可直接作为母端 license-master issue --mid 参数
extern int GenerateMachineCodeEx(char* outBuffer, int bufferSize);
extern int VerifyLicense(const char* licenseKey, const char* machineCode);
extern int GetLastErrorMsg(char* outBuffer, int bufferSize);

int main() {
    char mcode[256];
    int len = GenerateMachineCodeEx(mcode, sizeof(mcode));
    if (len > 0) {
        printf("Machine code: %s\n", mcode);
    }

    const char* license = "eyJ2ZXIiOiIxLjEi..."; // 用户输入
    int result = VerifyLicense(license, NULL);
    if (result != 1) {
        char err[512];
        GetLastErrorMsg(err, sizeof(err));
        printf("Verify failed (%d): %s\n", result, err);
    }
    return 0;
}
```

**Compile** (link against the static or shared library):

```bash
gcc app.c -L. -llicense_verify -o app
```

---

## 4. Using the Generator

The generator is a Tauri desktop application with a Windows 10 Fluent Design style. It is intended for administrators only.

### 4.1 Interface Description

| Page | Function |
|------|------|
| Key management | Generate Ed25519 key pairs; import an encrypted private key file |
| Issue license key | Issue license keys from machine codes submitted by users |
| Verification test | Generate the local machine code; test the verification flow |

### 4.2 Issuance Flow

1. The user generates a machine code in the client software and submits it to you (the administrator)
2. Open the generator → go to the "Issue license key" page
3. Fill in the application identifier (app, must match the product's configured `app_id`) and the machine hardware code (mid)
4. Choose an expiration date or check "Never expires"
5. Click "Issue license key" → copy or save the generated license key
6. Send the license key to the user

### 4.3 Key Rotation

Multiple keys can coexist: after generating a new key pair, append the new public key to `LIC_VERIFY_KEYS`:

```
LIC_VERIFY_KEYS=key_001=aaa...;key_002=bbb...
```

The verifier automatically selects the matching public key based on the `kid` field in the license key. Old license keys remain valid, while new license keys are signed with the new key.

---

## 5. Deployment Checklist

### 5.1 Client Deployment

| Item | Description |
|------|------|
| `license_verify.dll` | Place it in the same directory as the application executable |
| `LIC_VERIFY_KEYS` | Environment variable that registers the public key (or embed at compile time) |
| `LIC_VERIFY_STATE_DIR` | State directory (optional; default `%PROGRAMDATA%\license_verify\`) |
| State directory permissions | The application needs read/write permission on this directory |
| license.key | The license-key file saved after the first successful verification |

### 5.2 Compile-Time Embedded Public Key (Recommended)

To avoid setting environment variables on the client, you can embed the public key at compile time:

```bash
# 编译验证库时设置环境变量
set LIC_EMBED_PUBLIC_KEYS=key_001=9a3f...e1b2
cargo build -p lic-ffi --release
```

The public key is compiled into the binary, so the client needs no extra configuration.

### 5.3 State Directory

The state directory stores two files:

| File | Purpose |
|------|------|
| `state.bin` | Rollback-protection counter + most recent verification timestamp (encrypted with AES-256-GCM) |
| `nonce_pool.bin` | Nonce pool (used only by one-time activation via `ActivateLicense`; encrypted with AES-256-GCM) |

**Note**: Deleting the state directory disables rollback protection (signature verification still works). It is recommended to place the state directory where users cannot easily reach it.

---

## 6. FAQ

### Q1: Verification returns -2 (invalid signature)

**Reason**: The public key configured on the client does not match the private key used to issue the license key, or the license key uses the old (v1.1) payload.

**Troubleshooting**:
1. Confirm the public key hex on the generator's "Key Management" page
2. Check that the hex in `LIC_VERIFY_KEYS` or `LIC_EMBED_PUBLIC_KEYS` matches
3. Confirm that the `kid` matches (the `kid` in the license key must match the registered `kid`)
4. Old v1.1 license keys are no longer valid (the signature scheme was upgraded) and must be reissued

### Q2: Verification returns -1 (machine mismatch)

**Reason**: The current machine's hardware code differs from the code submitted at issuance time beyond the threshold, or the motherboard dimension could not be collected (fail-closed).

**Troubleshooting**:
1. Regenerate the machine code and compare it with the one submitted at issuance
2. Check whether the motherboard was replaced (motherboard weight is 0.7; replacing it always causes a mismatch)
3. If the hardware really changed, the license key must be reissued

### Q3: Verification returns -4 (replay)

**Reason**: Returned only by `ActivateLicense` (the one-time activation interface) — when the same license key is activated more than once. `VerifyLicense` is an idempotent check and does not return -4.

**Note**: If your integration verifies on every startup, use `VerifyLicense`; if you need to "activate once and record the state yourself", use `ActivateLicense` and call it only on the first activation.

**Reset**: Delete `nonce_pool.bin` in the state directory (debugging only; not recommended in production).

### Q4: Hardware collection failure (returns -100)

**Reason**: The WMI service is not running (Windows) or permissions are insufficient.

**Troubleshooting**:
1. Confirm that the WMI service is running: `sc query winmgmt`
2. Run the application as administrator
3. Check for COM initialization conflicts (multi-threaded STA model)

### Q5: Does activation break after replacing the disk?

**No.** The disk weight is only 0.3, so replacing the disk alone does not affect matching (motherboard weight 0.7 ≥ 0.7). Only replacing the motherboard triggers re-activation.

### Q6: How do I isolate between different applications?

The `app` field in the license key is used for application isolation. Specify the `app` identifier at issuance; at verification time this field is covered by the signature (it cannot be tampered with), so license keys issued for different `app` values cannot be used interchangeably.

### Q7: What if I forget the private key passphrase?

**It cannot be recovered.** The private key is encrypted with Argon2id + AES-256-GCM; once the passphrase is lost, the private key is lost forever. Recommendations:
1. After generating a key pair, store the `.lickey` file and the passphrase separately and safely
2. If the private key is lost, generate a new key pair and reissue all license keys

### Q8: How do I deploy in an offline environment?

This system runs completely offline and requires no network connection at all:
- The verification library bundles all of its dependencies — zero runtime dependencies
- The public key can be embedded at compile time — no configuration file needed
- Machine-code collection, signature verification, and rollback protection are all performed locally
