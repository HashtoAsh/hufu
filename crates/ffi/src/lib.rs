//! C ABI 导出层。
//!
//! 通过 thread-local 错误缓冲返回人类可读错误描述。
//! 验证器状态与公钥注册表进程级单例，由 Mutex 保护。

// FFI 导出函数按 C ABI 约定接收调用方裸指针，指针有效性由 C 调用方保证，
// 属 FFI 边界的固有设计（无法在 Rust 侧标记 unsafe）。
#![allow(clippy::not_unsafe_ptr_arg_deref)]

mod error_buffer;
mod globals;

use lic_hwinfo::{HardwareCode, RawHardwareCode};
use lic_verify::{generate_machine_code, VerifyError};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};

use error_buffer::last_error;

/// 返回码约定：1=通过, 0=未激活, 负数=错误
pub const OK: c_int = 1;
pub const NOT_ACTIVATED: c_int = 0;
pub const MACHINE_MISMATCH: c_int = -1;
pub const BAD_SIGNATURE: c_int = -2;
pub const EXPIRED: c_int = -3;
pub const REPLAY: c_int = -4;
pub const STATE_ERROR: c_int = -5;
pub const OTHER: c_int = -100;

/// 生成当前机器的机器码（供用户提交）。
///
/// outBuffer: 输出缓冲区；bufferSize: 缓冲区大小
/// 返回: 实际写入长度（含 '\0'），失败返回 -1
#[no_mangle]
pub extern "C" fn GenerateMachineCode(out_buffer: *mut c_char, buffer_size: c_int) -> c_int {
    if out_buffer.is_null() || buffer_size <= 0 {
        set_err("invalid buffer");
        return -1;
    }
    match generate_machine_code() {
        Ok(code) => {
            let len = code.len() as c_int;
            if len + 1 > buffer_size {
                set_err(&format!("buffer too small, need {}", len + 1));
                return -1;
            }
            let cstr = match CString::new(code) {
                Ok(s) => s,
                Err(_) => {
                    set_err("machine code contains nul");
                    return -1;
                }
            };
            let bytes = cstr.as_bytes_with_nul();
            unsafe {
                std::ptr::copy_nonoverlapping(
                    bytes.as_ptr() as *const c_char,
                    out_buffer,
                    bytes.len(),
                );
            }
            bytes.len() as c_int
        }
        Err(e) => {
            set_err(&e.to_string());
            -1
        }
    }
}

/// 生成当前机器的紧凑机器码（board_hash:disk_hash，供母端签发激活码）。
///
/// 与 `GenerateMachineCode`（64 位 hex 全码）不同，本函数直接输出母端
/// `issue --mid` 所需格式。客户端应优先使用本函数采集机器码。
///
/// outBuffer: 输出缓冲区；bufferSize: 缓冲区大小
/// 返回: 实际写入长度（含 '\0'），失败返回 -1
#[no_mangle]
pub extern "C" fn GenerateMachineCodeEx(out_buffer: *mut c_char, buffer_size: c_int) -> c_int {
    if out_buffer.is_null() || buffer_size <= 0 {
        set_err("invalid buffer");
        return -1;
    }
    let raw = match RawHardwareCode::collect() {
        Ok(r) => r,
        Err(e) => {
            set_err(&e.to_string());
            return -1;
        }
    };
    let compact = HardwareCode::from_raw(&raw).to_compact();
    let len = compact.len() as c_int;
    if len + 1 > buffer_size {
        set_err(&format!("buffer too small, need {}", len + 1));
        return -1;
    }
    let cstr = match CString::new(compact) {
        Ok(s) => s,
        Err(_) => {
            set_err("machine code contains nul");
            return -1;
        }
    };
    let bytes = cstr.as_bytes_with_nul();
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr() as *const c_char, out_buffer, bytes.len());
    }
    bytes.len() as c_int
}

/// 验证激活码（幂等）。
///
/// 同一激活码可重复验证通过（适用于「每次启动验证」），不消费 nonce。
///
/// license_key: 激活码字符串（空/空白按「未激活」返回 0）
/// machine_code: 当前机器码，可为 NULL（库内部采集）；非空须为
///               紧凑格式 board_hash:disk_hash（GenerateMachineCodeEx 输出）
/// 返回: 1=通过, 0=未激活, -1=机器不匹配, -2=签名无效, -3=已过期, -5=状态异常, -100=其他
#[no_mangle]
pub extern "C" fn VerifyLicense(license_key: *const c_char, machine_code: *const c_char) -> c_int {
    verify_impl(license_key, machine_code, false)
}

/// 一次性激活：验证通过后将 nonce 写入本地池，同一激活码重复激活返回 -4。
///
/// 适用于「激活一次后由宿主自行记录激活状态」的集成方式；
/// 常规「每次启动验证」请使用 VerifyLicense。
///
/// 返回: 1=通过, 0=未激活, -1=机器不匹配, -2=签名无效, -3=已过期, -4=重放, -5=状态异常, -100=其他
#[no_mangle]
pub extern "C" fn ActivateLicense(
    license_key: *const c_char,
    machine_code: *const c_char,
) -> c_int {
    verify_impl(license_key, machine_code, true)
}

/// 验证/激活公共实现。
///
/// 空/空白激活码按「未激活」处理（返回 0，修复评审 FUN-02）：
/// `0` 为宿主区分「尚未激活」与「激活码无效」提供了明确信号。
fn verify_impl(
    license_key: *const c_char,
    machine_code: *const c_char,
    consume_nonce: bool,
) -> c_int {
    if license_key.is_null() {
        set_err("license_key is null");
        return OTHER;
    }
    let key = unsafe { CStr::from_ptr(license_key) };
    let key = match key.to_str() {
        Ok(s) => s,
        Err(_) => {
            set_err("license_key not utf8");
            return OTHER;
        }
    };
    if key.trim().is_empty() {
        // 未激活：无激活码（清空错误缓冲，避免残留上次的错误描述）
        error_buffer::set("");
        return NOT_ACTIVATED;
    }

    // machine_code：可为 NULL，由库内部采集当前机器硬件码；
    // 非空时须为紧凑格式 board_hash:disk_hash（GenerateMachineCodeEx 的输出），
    // 库将直接使用该值比对，避免重复采集（修复评审 SMELL-01）。
    let supplied_hw = if machine_code.is_null() {
        None
    } else {
        let mc = unsafe { CStr::from_ptr(machine_code) };
        match mc.to_str() {
            Ok(s) if s.trim().is_empty() => None,
            Ok(s) => match HardwareCode::from_compact(s.trim()) {
                Some(hw) => Some(hw),
                None => {
                    set_err("machine_code 格式不正确（应为紧凑格式 board_hash:disk_hash）");
                    return OTHER;
                }
            },
            Err(_) => {
                set_err("machine_code not utf8");
                return OTHER;
            }
        }
    };

    // 进程级单例（CONC-01 修复：with_verifier 最小化锁持有时间）
    let result = globals::with_verifier(|verifier| {
        if consume_nonce {
            verifier.activate(key, supplied_hw.as_ref())
        } else {
            verifier.verify(key, supplied_hw.as_ref())
        }
    });
    match result {
        Ok(_) => OK,
        Err(e) => {
            // with_verifier 返回 String：初始化错误是 String，验证错误也是 String
            // 用 err_to_code_from_str 做模糊匹配
            let (code, msg) = err_to_code_from_str(&e);
            set_err(&msg);
            code
        }
    }
}

/// 从文件加载并验证激活码。
///
/// 文件不存在视为「未激活」（返回 0）；文件内容为空同样返回 0。
#[no_mangle]
pub extern "C" fn VerifyLicenseFile(file_path: *const c_char) -> c_int {
    if file_path.is_null() {
        set_err("file_path is null");
        return OTHER;
    }
    let path = unsafe { CStr::from_ptr(file_path) };
    let path = match path.to_str() {
        Ok(s) => s,
        Err(_) => {
            set_err("path not utf8");
            return OTHER;
        }
    };
    let key = match std::fs::read_to_string(path) {
        Ok(s) => s.trim().to_string(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // 未找到激活码文件 = 尚未激活
            error_buffer::set("");
            return NOT_ACTIVATED;
        }
        Err(e) => {
            set_err(&format!("read file failed: {e}"));
            return OTHER;
        }
    };
    VerifyLicense(key.as_ptr() as *const c_char, std::ptr::null())
}

/// 获取最近一次错误的描述（线程本地）。
///
/// out_buffer: 输出缓冲区；buffer_size: 大小
/// 返回: 实际写入长度，无错误返回 0
#[no_mangle]
pub extern "C" fn GetLastErrorMsg(out_buffer: *mut c_char, buffer_size: c_int) -> c_int {
    if out_buffer.is_null() || buffer_size <= 0 {
        return 0;
    }
    let msg = last_error();
    if msg.is_empty() {
        return 0;
    }
    let cstr = match CString::new(msg) {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let bytes = cstr.as_bytes_with_nul();
    let n = bytes.len() as c_int;
    if n > buffer_size {
        return 0;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr() as *const c_char, out_buffer, bytes.len());
    }
    n
}

fn err_to_code(e: &VerifyError) -> (c_int, String) {
    let code = match e {
        VerifyError::MachineMismatch => MACHINE_MISMATCH,
        VerifyError::BadSignature => BAD_SIGNATURE,
        VerifyError::Expired => EXPIRED,
        VerifyError::ReplayDetected => REPLAY,
        VerifyError::ClockRolledBack => STATE_ERROR,
        VerifyError::StateCorrupt(_) => STATE_ERROR,
        VerifyError::Io(_) => STATE_ERROR,
        _ => OTHER,
    };
    (code, e.to_string())
}

/// 从错误字符串推断错误码（with_verifier 返回 String 时使用）。
fn err_to_code_from_str(msg: &str) -> (c_int, String) {
    let code = if msg.contains("machine mismatch") {
        MACHINE_MISMATCH
    } else if msg.contains("signature invalid") {
        BAD_SIGNATURE
    } else if msg.contains("license expired") {
        EXPIRED
    } else if msg.contains("replay detected") {
        REPLAY
    } else if msg.contains("clock rolled back") || msg.contains("state") {
        STATE_ERROR
    } else {
        OTHER
    };
    (code, msg.to_string())
}

fn set_err(msg: &str) {
    error_buffer::set(msg);
}
