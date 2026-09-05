# 验证码验证接入 Wiki

> **English**: [wiki.md](en/wiki.md)

> **适用读者**：需要在自己的软件中接入激活码验证的开发者
> **版本**：v1.1
> **平台**：Windows（Linux/macOS 见文末说明）

本 Wiki 面向「**程序启动时验证，失败则进入受限模式**」这一典型场景，覆盖动态库与静态链接两种集成方式，以及 Python / Go / Node.js / Java(Kotlin) / C/C++ / Rust 六种语言的接入示例。

---

## 目录

- [1. 概述](#1-概述)
- [2. 接入架构](#2-接入架构)
- [3. 快速接入五步](#3-快速接入五步)
- [4. 通用启动验证模式](#4-通用启动验证模式)
- [5. 分语言接入](#5-分语言接入)
  - [5.1 C / C++](#51-c--c)
  - [5.2 Rust](#52-rust)
  - [5.3 Go](#53-go)
  - [5.4 Python](#54-python)
  - [5.5 Java / Kotlin](#55-java--kotlin)
  - [5.6 Node.js](#56-nodejs)
- [6. 机器码与激活码流转](#6-机器码与激活码流转)
- [7. 部署清单](#7-部署清单)
- [8. 常见问题](#8-常见问题)
- [9. 安全注意事项](#9-安全注意事项)

---

## 1. 概述

虎符（Hufu）由两部分组成：

| 组件 | 形态 | 用途 |
|------|------|------|
| **验证库** | `license_verify.dll` / `.lib` | 供你的软件调用，完成激活码校验 |
| **生成器** | 桌面应用（仅管理员使用） | 生成密钥对、签发激活码 |

你的软件只需要做三件事：

1. **生成机器码** —— 首次运行时采集本机硬件码，展示给用户
2. **验证激活码** —— 程序启动时校验用户输入的激活码
3. **分支处理** —— 通过进入完整模式，失败进入受限模式

### 1.1 产物清单（Release 构建）

| 文件 | 大小 | 用途 |
|------|------|------|
| `license_verify.dll` | ~450 KB | 动态库，随程序分发 |
| `license_verify.lib` | ~4.4 MB | 静态库，编译期链接（不需要 dll） |
| `license_verify.dll.lib` | ~2.5 KB | 导入库，动态链接时使用（需要 dll） |
| `license_verify.pdb` | ~1 MB | 调试符号（可不下发） |

### 1.2 C ABI 接口

验证库导出 4 个 C 函数（`extern "C"`，C 调用约定）：

```c
// 生成当前机器的机器码（64 字符 hex 字符串）
int GenerateMachineCode(char* out_buffer, int buffer_size);

// 验证激活码（machine_code 传 NULL，库内部自动采集）
int VerifyLicense(const char* license_key, const char* machine_code);

// 从文件读取激活码并验证
int VerifyLicenseFile(const char* file_path);

// 获取最近一次错误的描述（线程本地）
int GetLastErrorMsg(char* out_buffer, int buffer_size);
```

**返回码约定**（`VerifyLicense` / `VerifyLicenseFile`）：

| 返回码 | 含义 | 处理建议 |
|:------:|------|----------|
| `1` | 验证通过 | 进入完整模式 |
| `0` | 未激活 | 进入受限模式 |
| `-1` | 机器不匹配（主板变更/采集失败） | 提示重新激活 |
| `-2` | 签名无效（激活码被篡改/公钥不匹配/旧版载荷） | 提示激活码无效 |
| `-3` | 已过期 | 提示续期 |
| `-4` | 重放——**仅 `ActivateLicense` 返回**（同一激活码重复激活） | 提示已激活过 |
| `-5` | 状态文件异常 | 提示检查状态目录 |
| `-100` | 其他错误 | 调用 `GetLastErrorMsg` 查看详情 |

> **2026-09-01 更新**：`VerifyLicense` 为幂等校验，同一激活码可每次启动重复验证通过，不再返回 `-4`；`-4` 仅由一次性激活接口 `ActivateLicense` 返回。

`GenerateMachineCode` 返回写入的字节数（含 `\0`），失败返回 `-1`。

---

## 2. 接入架构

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

### 2.1 受限模式设计建议

- 用一个全局标志（如 `bool g_licensed`）记录验证结果
- 启动时验证一次，写入标志
- 核心功能入口统一检查该标志，未授权则拒绝并提示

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

## 3. 快速接入五步

| 步骤 | 动作 | 产出 |
|:----:|------|------|
| 1 | 获取验证库 `license_verify.dll` | 放入软件可执行文件同目录 |
| 2 | 配置公钥（环境变量或编译期内嵌） | 见 [7. 部署清单](#7-部署清单) |
| 3 | 在启动流程调用 `VerifyLicense` | 完整/受限模式分支 |
| 4 | 未激活时调用 `GenerateMachineCodeEx` 展示机器码 | 用户提交给管理员 |
| 5 | 用户拿到激活码后保存并重新验证 | 进入完整模式 |

---

## 4. 通用启动验证模式

各语言的接入本质相同，只是 FFI 写法不同。统一流程如下（以 C 为基准，其余语言见第 5 节）：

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

## 5. 分语言接入

### 5.1 C / C++

**方式 A：动态加载（推荐，无需链接配置）**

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

**方式 B：动态链接（链接导入库 `license_verify.dll.lib`，需 dll 随程序分发）**

```c
// 声明后直接调用，编译时链接 license_verify.dll.lib
#pragma comment(lib, "license_verify.dll.lib")
// 声明改用 GenerateMachineCodeEx（紧凑格式 board_hash:disk_hash，可直接作母端 license-master issue --mid 参数）
extern int GenerateMachineCodeEx(char*, int);
extern int VerifyLicense(const char*, const char*);
extern int GetLastErrorMsg(char*, int);
```

**方式 C：静态链接（编译进 exe，无需 dll）**

链接 `license_verify.lib` 及以下系统库（顺序可能影响链接）：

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

> 获取准确的系统库列表：`cargo rustc -p lic-ffi --release -- --print native-static-libs`
> `windows.0.53.0.lib` 是 Rust 编译产物，需把 `target/release/deps/` 加入库搜索路径。

---

### 5.2 Rust

如果你的其他项目也是 Rust，**推荐直接依赖 crate**（源码级，无需 FFI，最简洁）：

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

**若需通过 C ABI 调用（与其他语言统一）**：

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

**方式 A：动态加载（纯 Go，Windows）**

```go
package main

import (
    "fmt"
    "syscall"
    "unsafe"
)

var (
    dll             = syscall.NewLazyDLL("license_verify.dll")
    procVerify      = dll.NewProc("VerifyLicense")
    // procGenMachine 绑定 GenerateMachineCodeEx（紧凑格式），输出可直接作母端 license-master issue --mid 参数
    procGenMachine  = dll.NewProc("GenerateMachineCodeEx")
    procLastError   = dll.NewProc("GetLastErrorMsg")
)

func VerifyLicense(key string) int32 {
    cKey, _ := syscall.UTF16PtrFromString(key)
    r, _, _ := procVerify.Call(uintptr(unsafe.Pointer(cKey)), 0)
    return int32(r)
}

// GenerateMachineCodeEx 生成紧凑机器码（board_hash:disk_hash），供用户提交给管理员签发，可直接作母端 license-master issue --mid 参数
func GenerateMachineCodeEx() string {
    buf := make([]byte, 256)
    n, _, _ := procGenMachine.Call(uintptr(unsafe.Pointer(&buf[0])), uintptr(256))
    if n <= 0 { return "" }
    return string(buf[:n-1])
}
```

**方式 B：静态链接（cgo）**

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

> cgo 静态链接需额外链接 `windows.0.53.0.lib` 与上述系统库，且需 `CGO_ENABLED=1`。

---

### 5.4 Python

Python 用标准库 `ctypes` 动态加载（无静态链接概念）：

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

Java 用 **JNA**（动态加载，无需写 JNI 桥接）：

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

> 依赖：`net.java.dev.jna:jna`。Java 没有"静态链接"，原生库始终通过 JNI/JNA 动态加载。

---

### 5.6 Node.js

Node.js 用 `koffi`（现代，无需编译）或 `ffi-napi` 动态加载：

```javascript
const koffi = require('koffi');

const lib = koffi.load('license_verify.dll');
// GenerateMachineCodeEx 输出紧凑格式 board_hash:disk_hash，可直接作母端 license-master issue --mid 参数
const GenerateMachineCodeEx = lib.func('int GenerateMachineCodeEx(char* buf, int size)');
const VerifyLicense = lib.func('int VerifyLicense(const char* key, const char* mcode)');
const GetLastErrorMsg = lib.func('int GetLastErrorMsg(char* buf, int size)');

function isLicensed(key) {
  return VerifyLicense(key, null) === 1;
}

function machineCode() {
  const buf = Buffer.alloc(256);
  const n = GenerateMachineCodeEx(buf, 256);
  return n > 0 ? buf.toString('utf8', 0, n - 1) : '';
}
```

> Node.js 无静态链接概念，均通过 FFI 动态加载 dll。

---

## 6. 机器码与激活码流转

```
用户软件                         管理员
─────────                        ────────
1. GenerateMachineCodeEx()  ──────►  收到机器码
   （得到紧凑格式 board_hash:disk_hash，各 32 hex，总 65 字符）
                                  
4. 收到激活码，保存并验证 ◄──────── 2. 用生成器签发激活码
   VerifyLicense(激活码, NULL)        （填写 app + 机器码 + 过期日期）

5. 返回 1 → 激活成功
```

- **机器码**：紧凑格式 `board_hash:disk_hash`（各 32 位 hex，总 65 字符，`GenerateMachineCodeEx` 输出），基于主板 + 磁盘两维硬件哈希，同一台机器稳定不变，可直接作母端 `license-master issue --mid` 参数（64 位 hex 全码仅用于展示/核对，不可直接签发）
- **激活码**：单行 Base64 字符串，内含硬件码、应用标识、过期时间、签名
- **绑定性**：激活码与机器码绑定，换主板即失效（需重新激活）；换磁盘不影响

---

## 7. 部署清单

| 项 | 说明 |
|----|------|
| `license_verify.dll` | 放在程序可执行文件同目录（动态链接时） |
| 公钥配置 | 二选一：环境变量 `LIC_VERIFY_KEYS`，或编译期内嵌 `LIC_EMBED_PUBLIC_KEYS` |
| 状态目录 | 默认 `%PROGRAMDATA%\license_verify\`，可用 `LIC_VERIFY_STATE_DIR` 覆盖 |
| 目录权限 | 状态目录需读写权限（存放防回滚计数器与 nonce 池） |
| 激活码存储 | 程序自行保存（文件/注册表），首次激活成功后写入 |

**公钥配置格式**：

```text
LIC_VERIFY_KEYS=key_001=<64字符公钥hex>;key_002=<64字符公钥hex>
```

> 公钥 hex 由生成器的「密钥管理」页显示。支持多 kid 共存（密钥轮换）。

---

## 8. 常见问题

**Q1：验证返回 -1（机器不匹配）？**
主板更换导致。重新生成机器码提交给管理员重新签发。

**Q2：验证返回 -2（签名无效）？**
客户端公钥与签发激活码的私钥不匹配，或激活码被篡改。检查 `LIC_VERIFY_KEYS` 中的公钥 hex 与 kid 是否一致。

**Q3：验证返回 -4（重放）？**
仅 `ActivateLicense`（一次性激活接口）返回。常规「每次启动验证」使用 `VerifyLicense`，同一激活码可重复验证通过，不会返回 -4。

**Q4：换了磁盘会失效吗？**
不会。磁盘权重 0.3，主板权重 0.7，只有换主板才触发重新激活（主板采集失败时 fail-closed 直接拒绝）。

**Q5：如何隔离不同应用？**
签发时指定 `app` 标识，激活码中的 `app` 参与签名，不同 app 的激活码无法互通。

**Q6：无网络环境可用吗？**
可以。系统完全离线运行，验证库零运行时依赖。

---

## 9. 安全注意事项

1. **私钥绝不嵌入客户端**。客户端只内嵌公钥，私钥仅存于管理员的加密 `.lickey` 文件
2. **激活码只在启动时验证一次**，不要高频调用（每次验证会写状态文件）
3. **状态目录不可随意删除**，删除会破坏防回滚
4. **生产环境建议编译期内嵌公钥**（`LIC_EMBED_PUBLIC_KEYS`），避免客户端被篡改环境变量
5. **验证结果不要完全信任客户端**。若涉及高价值功能，建议核心逻辑仍做服务端二次校验

---

## 附：Linux / macOS 说明

> **2026-09-01 更新（fail-closed）**：非 Windows 平台硬件采集尚未实现，采集函数返回错误——**非 Windows 平台暂无法激活**（拒绝放行，而非跳过机器绑定）。若需跨平台接入，请先补充对应平台的硬件采集实现（Linux：`dmidecode`/`machine-id`；macOS：IOKit）。
