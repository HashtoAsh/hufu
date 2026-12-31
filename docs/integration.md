# 集成指南

> **English**: [integration.md](en/integration.md)

> **项目**: 虎符（Hufu）单机软件激活码验证系统
> **版本**: v1.2
> **日期**: 2026-09-02

本指南帮助开发者在 30 分钟内完成接入。覆盖 DLL 部署、公钥配置、各语言调用示例及常见问题。

---

## 目录

- [1. 前置准备](#1-前置准备)
- [2. 快速开始（5 分钟）](#2-快速开始5-分钟)
- [3. 分语言接入](#3-分语言接入)
  - [3.1 C# / .NET](#31-c--net)
  - [3.2 Python](#32-python)
  - [3.3 Go](#33-go)
  - [3.4 Node.js](#34-nodejs)
  - [3.5 Java](#35-java)
  - [3.6 Delphi](#36-delphi)
  - [3.7 C/C++](#37-cc)
- [4. 生成器使用](#4-生成器使用)
- [5. 部署清单](#5-部署清单)
- [6. 常见问题](#6-常见问题)

---

## 1. 前置准备

### 1.1 获取验证库

```bash
# 编译 Release 版本
cargo build -p lic-ffi --release
```

产物位于 `target/release/`：

| 平台 | 文件 |
|------|------|
| Windows | `license_verify.dll` |
| Linux | `liblicense_verify.so` |
| macOS | `liblicense_verify.dylib` |

将动态库复制到你的应用可执行文件同目录，或加入系统搜索路径。

### 1.2 获取生成器

```bash
cd apps/generator
cargo tauri build
```

产物位于 `src-tauri/target/release/`，Windows 下生成 `.msi` / `.exe` 安装包。

### 1.3 生成密钥对

1. 启动生成器应用
2. 进入「密钥管理」页
3. 填写密钥标识（kid，如 `key_001`）和加密口令（至少 8 位）
4. 点击「生成并导出私钥文件」，保存 `.lickey` 文件（妥善保管！）
5. 复制显示的公钥 hex（64 字符），用于下一步配置

---

## 2. 快速开始（5 分钟）

以 Windows + C# 为例：

**Step 1**：将 `license_verify.dll` 复制到应用输出目录。

**Step 2**：编译时内嵌公钥与产品标识：

```
set LIC_EMBED_PUBLIC_KEYS=key_001=9a3f...e1b2
set LIC_EMBED_APP_ID=yreg_warehouse
```

公钥 hex 从生成器获取（见 [1.3](#13-生成密钥对)）。

> ⚠️ **不要在客户端用 `LIC_VERIFY_KEYS` 注册公钥。** 运行时环境变量可被本机任意用户注入，
> 攻击者用同名 kid 替换公钥即可自签激活码。可信公钥必须编译期内嵌。
> （`LIC_VERIFY_KEYS` 仅在 debug 构建生效，release 下被编译剔除。）

**Step 3**：调用验证：

```csharp
// 生成机器码（首次运行）
string machineCode = LicenseVerify.GetMachineCode();
// → 将机器码提交给管理员

// 验证激活码（用户拿到激活码后）
bool ok = LicenseVerify.Verify(licenseKey);
```

完成。详细分语言步骤见下文。

---

## 3. 分语言接入

所有语言示例位于 `examples/` 目录，可直接运行。

### 3.1 C# / .NET

**项目文件**：`examples/csharp/Program.cs`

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

**运行**：

```bash
cd examples/csharp
dotnet run
```

**返回码映射**：

| 返回码 | 含义 |
|:------:|------|
| 1 | 通过 |
| 0 | 未激活 |
| -1 | 机器不匹配 |
| -2 | 签名无效 |
| -3 | 已过期 |
| -4 | 重放检测（仅 `ActivateLicense` 一次性激活接口返回） |
| -5 | 状态异常 |

> **2026-09-01 更新**：`VerifyLicense` 为幂等校验，同一激活码可重复验证通过（每次启动验证），不再返回 -4。

### 3.2 Python

**项目文件**：`examples/python/verify_example.py`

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

**运行**：

```bash
cd examples/python
python verify_example.py
```

### 3.3 Go

**项目文件**：`examples/go/main.go`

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

**运行**：

```bash
cd examples/go
# 将 license_verify.dll 放到当前目录
go run main.go
```

### 3.4 Node.js

**项目文件**：`examples/nodejs/verify_example.js`（使用 `koffi`，无需本地 C++ 编译工具链）

```javascript
const koffi = require('koffi');

const lib = koffi.load('./license_verify.dll');
const GenerateMachineCodeEx = lib.func('int GenerateMachineCodeEx(uint8_t* outBuffer, int bufferSize)');
const VerifyLicense = lib.func('int VerifyLicense(const char* licenseKey, const char* machineCode)');
const GetLastErrorMsg = lib.func('int GetLastErrorMsg(uint8_t* outBuffer, int bufferSize)');

function getMachineCode() {
  const buf = Buffer.alloc(256);
  // GenerateMachineCodeEx 输出紧凑格式 board_hash:disk_hash，可直接作为母端 license-master issue --mid 参数
  const len = GenerateMachineCodeEx(buf, buf.length);
  if (len < 0) throw new Error(getError());
  return buf.toString('utf8', 0, len - 1);
}

function verify(licenseKey) {
  return VerifyLicense(licenseKey, null) === 1;
}
```

**运行**：

```bash
cd examples/nodejs
npm install
node verify_example.js
```

### 3.5 Java

**项目文件**：`examples/java/VerifyExample.java`

使用 JNA（Java Native Access），无需编写 JNI 桥接代码。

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

**运行**：

```bash
cd examples/java
javac -cp jna.jar VerifyExample.java
java -cp .:jna.jar VerifyExample
```

### 3.6 Delphi

**项目文件**：`examples/delphi/VerifyExample.dpr`

```pascal
// GenerateMachineCodeEx 输出紧凑机器码（board_hash:disk_hash），可直接作为母端 license-master issue --mid 参数
function GenerateMachineCodeEx(outBuffer: PAnsiChar; bufferSize: Integer): Integer; cdecl; external 'license_verify.dll';
function VerifyLicense(licenseKey, machineCode: PAnsiChar): Integer; cdecl; external 'license_verify.dll';
function GetLastErrorMsg(outBuffer: PAnsiChar; bufferSize: Integer): Integer; cdecl; external 'license_verify.dll';
```

**运行**：在 Delphi IDE 中打开 `.dpr` 文件编译运行。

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

    const char* license = "eyJ2ZXIiOiIxLjIi..."; // 用户输入
    int result = VerifyLicense(license, NULL);
    if (result != 1) {
        char err[512];
        GetLastErrorMsg(err, sizeof(err));
        printf("Verify failed (%d): %s\n", result, err);
    }
    return 0;
}
```

**编译**（链接静态库或动态库）：

```bash
gcc app.c -L. -llicense_verify -o app
```

---

## 4. 生成器使用

生成器是 Tauri 桌面应用，采用 Windows 10 Fluent Design 风格，仅供管理员使用。

### 4.1 界面说明

| 页面 | 功能 |
|------|------|
| 密钥管理 | 生成 Ed25519 密钥对、导入已加密私钥文件 |
| 签发激活码 | 根据用户提交的机器码签发激活码 |
| 验证测试 | 生成本机机器码、测试验证流程 |

### 4.2 签发流程

1. 用户在客户端软件中生成机器码并提交给你（管理员）
2. 打开生成器 → 进入「签发激活码」页
3. 填写应用标识（app，须与产品配置的 `app_id` 一致）、机器硬件码（mid）
4. 选择过期日期或勾选「永不过期」
5. 点击「签发激活码」→ 复制或保存生成的激活码
6. 将激活码发送给用户

### 4.3 密钥轮换

支持多密钥共存：生成新密钥对后，在构建验证库时将新公钥追加到编译期内嵌变量 `LIC_EMBED_PUBLIC_KEYS`（重新编译发布）：

```text
LIC_EMBED_PUBLIC_KEYS=key_001=aaa...;key_002=bbb...
```

验证器根据激活码中的 `kid` 字段自动选择对应公钥。过渡期内旧激活码继续有效，新激活码使用新密钥签发。（注：运行时 `LIC_VERIFY_KEYS` 仅限本地 debug 构建调试使用，release 下不生效。）

---

## 5. 部署清单

### 5.1 客户端部署

| 项目 | 说明 |
|------|------|
| `license_verify.dll` | 放置在应用可执行文件同目录 |
| `LIC_EMBED_PUBLIC_KEYS` | **编译期内嵌**：可信公钥（release 下唯一来源） |
| `LIC_EMBED_APP_ID` | **编译期内嵌**：产品标识，比对激活码的 `app` 字段 |
| `LIC_STATE_SEED` | **编译期内嵌**：防回滚状态种子（缺失则编译失败） |
| `LIC_VERIFY_STATE_DIR` | 状态目录（可选，默认 `%PROGRAMDATA%\license_verify\`） |
| 状态目录权限 | 应用需对该目录有读写权限 |
| license.key | 首次验证成功后保存的激活码文件 |

> ⚠️ **`app` 标识一经发布永久不得更改**——它被签名覆盖，改动会作废该产品所有已签发的激活码。
> 产品改名（中文名/英文名/品牌）时不要动这个字符串。

### 5.2 编译期内嵌（必需，非可选）

公钥与产品标识**必须**在编译时内嵌，客户端无需也不应再配置：

```bash
# 编译验证库时设置（三者都要）
set LIC_EMBED_PUBLIC_KEYS=key_001=9a3f...e1b2
set LIC_EMBED_APP_ID=yreg_warehouse
set LIC_STATE_SEED=<64位hex随机值>
cargo build -p lic-ffi --release
```

Rust crate 用户使用 `LicenseConfig::from_embedded_only()`——它只认编译期内嵌值，
**忽略**运行时 `LIC_VERIFY_KEYS` / `LIC_VERIFY_APP_ID`，无内嵌公钥时明确报错。

**多产品接入**：每个产品用独立密钥对（`--kid` + 独立 `--dir`），只内嵌自己那一把公钥。
这样跨产品隔离是**密码学**层面的，不依赖字符串比对。

### 5.3 状态目录

状态目录存放两个文件：

| 文件 | 作用 |
|------|------|
| `state.bin` | 防回滚计数器 + 最近验证时间戳（AES-256-GCM 加密） |
| `nonce_pool.bin` | nonce 池（仅 `ActivateLicense` 一次性激活使用，AES-256-GCM 加密） |

**注意**：删除状态目录会导致防回滚失效（验签仍然有效）。建议将状态目录设置在用户不易触及的位置。

---

## 6. 常见问题

### Q1: 验证返回 -2（签名无效）

**原因**：客户端配置的公钥与签发激活码的私钥不匹配，或激活码为旧版（v1.1）载荷。

**排查**：
1. 在生成器「密钥管理」页确认公钥 hex
2. 检查编译期 `LIC_EMBED_PUBLIC_KEYS` 中的 hex 是否一致（`LIC_VERIFY_KEYS` 仅在 debug 构建生效）
3. 确认 `kid` 一致（激活码中的 `kid` 必须与注册的 `kid` 匹配）
4. 旧版 v1.1 激活码不再有效（签名方案升级），需重新签发

### Q2: 验证返回 -1（机器不匹配）

**原因**：当前机器硬件码与签发时的硬件码差异超过阈值，或主板维度采集失败（fail-closed）。

**排查**：
1. 重新生成机器码，与签发时提交的机器码比对
2. 是否更换了主板（主板权重 0.7，更换即不匹配）
3. 若硬件确实变更，需重新签发激活码

### Q3: 验证返回 -4（重放）

**原因**：仅 `ActivateLicense`（一次性激活接口）返回——同一激活码重复激活。`VerifyLicense` 为幂等校验，不会返回 -4。

**说明**：若集成方式为「每次启动验证」，请使用 `VerifyLicense`；若需「激活一次后自行记录状态」，使用 `ActivateLicense` 且只在首次激活时调用。

**重置方法**：删除状态目录中的 `nonce_pool.bin`（仅限调试，生产环境不建议）。

### Q4: 硬件采集失败（返回 -100）

**原因**：WMI 服务未启动（Windows）或权限不足。

**排查**：
1. 确认 WMI 服务运行：`sc query winmgmt`
2. 以管理员权限运行应用
3. 检查 COM 初始化是否冲突（多线程 STA 模型）

### Q5: 更换磁盘后激活失效了吗？

**不会**。磁盘权重仅 0.3，单独更换不影响匹配（主板权重 0.7 ≥ 0.7）。只有更换主板才会触发重新激活。

### Q6: 如何在不同应用间隔离？

激活码中的 `app` 字段用于应用隔离。签发时指定 `app` 标识，验证时该字段参与签名（不可篡改），不同 `app` 的激活码无法互通。

### Q7: 私钥口令忘记了怎么办？

**无法恢复**。Argon2id + AES-256-GCM 加密，口令遗忘即永久丢失私钥。建议：
1. 生成密钥对后，将 `.lickey` 文件和口令分别妥善保管
2. 若私钥丢失，生成新密钥对并重新签发所有激活码

### Q8: 如何在无网络环境部署？

本系统完全离线运行，无需任何网络连接：
- 验证库自带所有依赖，零运行时依赖
- 公钥可编译期内嵌，无需配置文件
- 机器码采集、验签、防回滚均在本地完成
