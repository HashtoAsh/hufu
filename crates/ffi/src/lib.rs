//! C ABI 导出层。
//!
//! 通过 thread-local 错误缓冲返回人类可读错误描述。
//! 验证器状态与公钥注册表进程级单例，由 Mutex 保护；所有 `extern "C"` 入口均由
//! `catch_unwind` 兜底，杜绝跨 FFI 边界栈展开（Undefined Behavior）。

// FFI 导出函数按 C ABI 约定接收调用方裸指针，指针有效性由 C 调用方保证，
// 属 FFI 边界的固有设计（无法在 Rust 侧标记 unsafe）。
#![allow(clippy::not_unsafe_ptr_arg_deref)]

mod error_buffer;
mod globals;

use globals::FfiError;
use lic_hwinfo::{HardwareCode, RawHardwareCode};
use lic_verify::{generate_machine_code, VerifyError};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::panic::{catch_unwind, AssertUnwindSafe};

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

/// 生成当前机器的机器码（64 位 hex 全码，供展示/核对）。
///
/// outBuffer: 输出缓冲区；bufferSize: 缓冲区大小
/// 返回: 实际写入长度（含 '\0'），失败返回 -1
#[no_mangle]
pub extern "C" fn GenerateMachineCode(out_buffer: *mut c_char, buffer_size: c_int) -> c_int {
    catch_ffi(-1, || {
        if out_buffer.is_null() || buffer_size <= 0 {
            set_err("invalid buffer");
            return -1;
        }
        match generate_machine_code() {
            Ok(code) => write_c_string(&code, out_buffer, buffer_size),
            Err(e) => {
                set_err(&e.to_string());
                -1
            }
        }
    })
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
    catch_ffi(-1, || {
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
        write_c_string(&compact, out_buffer, buffer_size)
    })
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
    catch_ffi(OTHER, || verify_c_ptrs(license_key, machine_code, false))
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
    catch_ffi(OTHER, || verify_c_ptrs(license_key, machine_code, true))
}

/// 从文件加载并验证激活码。
///
/// 文件不存在视为「未激活」（返回 0）；文件内容为空同样返回 0。
#[no_mangle]
pub extern "C" fn VerifyLicenseFile(file_path: *const c_char) -> c_int {
    catch_ffi(OTHER, || {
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
            Ok(s) => s,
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
        // 直接走安全 Rust 字符串切片验证路径，绝不将无 '\0' 结尾的 String::as_ptr() 当作 C 字符串读取
        verify_key_str(&key, None, false)
    })
}

/// 获取最近一次错误的描述（线程本地）。
///
/// out_buffer: 输出缓冲区；buffer_size: 大小
/// 返回: 实际写入长度（含 '\0'），无错误或缓冲区不足返回 0
#[no_mangle]
pub extern "C" fn GetLastErrorMsg(out_buffer: *mut c_char, buffer_size: c_int) -> c_int {
    catch_ffi(0, || {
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
        let n = match c_int::try_from(bytes.len()) {
            Ok(len) => len,
            Err(_) => return 0,
        };
        if n > buffer_size {
            return 0;
        }
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr() as *const c_char, out_buffer, bytes.len());
        }
        n
    })
}

/// 解析 C 指针入参并委托给安全 Rust 实现。
fn verify_c_ptrs(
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

    // machine_code：可为 NULL，由库内部采集当前机器硬件码；
    // 非空时须为紧凑格式 board_hash:disk_hash（GenerateMachineCodeEx 的输出）。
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

    verify_key_str(key, supplied_hw, consume_nonce)
}

/// 验证/激活核心实现（纯安全 Rust 入参）。
///
/// 空/空白激活码按「未激活」处理（返回 0，修复评审 FUN-02）。
/// 硬件采集在进入 `VERIFIER` 互斥锁前执行，使锁内耗时保持在亚毫秒级。
fn verify_key_str(key: &str, supplied_hw: Option<HardwareCode>, consume_nonce: bool) -> c_int {
    let key = key.trim();
    if key.is_empty() {
        error_buffer::set("");
        return NOT_ACTIVATED;
    }

    // 在获取 VERIFIER 锁之前采集硬件码，避免耗时 WMI 调用阻塞其他并发线程
    let hw = match supplied_hw {
        Some(hw) => hw,
        None => match RawHardwareCode::collect() {
            Ok(raw) => HardwareCode::from_raw(&raw),
            Err(e) => {
                let err = VerifyError::CollectFailed(e.to_string());
                let (code, msg) = err_to_code(&err);
                set_err(&msg);
                return code;
            }
        },
    };

    let result = globals::with_verifier(|verifier| {
        if consume_nonce {
            verifier.activate(key, Some(&hw))
        } else {
            verifier.verify(key, Some(&hw))
        }
    });

    match result {
        Ok(_) => {
            error_buffer::set("");
            OK
        }
        Err(FfiError::Verify(ref e)) => {
            let (code, msg) = err_to_code(e);
            set_err(&msg);
            code
        }
        Err(FfiError::Init(msg)) => {
            set_err(&msg);
            OTHER
        }
    }
}

fn write_c_string(s: &str, out_buffer: *mut c_char, buffer_size: c_int) -> c_int {
    let Ok(len) = c_int::try_from(s.len()) else {
        set_err("output too large");
        return -1;
    };
    let Some(needed) = len.checked_add(1) else {
        set_err("output too large");
        return -1;
    };
    if needed > buffer_size {
        set_err(&format!("buffer too small, need {needed}"));
        return -1;
    }
    let cstr = match CString::new(s) {
        Ok(c) => c,
        Err(_) => {
            set_err("output contains nul");
            return -1;
        }
    };
    let bytes = cstr.as_bytes_with_nul();
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr() as *const c_char, out_buffer, bytes.len());
    }
    needed
}

fn catch_ffi<F>(fallback: c_int, f: F) -> c_int
where
    F: FnOnce() -> c_int,
{
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(code) => code,
        Err(_) => {
            set_err("internal panic caught at FFI boundary");
            fallback
        }
    }
}

fn err_to_code(e: &VerifyError) -> (c_int, String) {
    let code = match e {
        VerifyError::MachineMismatch => MACHINE_MISMATCH,
        VerifyError::BadSignature | VerifyError::UnknownKid => BAD_SIGNATURE,
        VerifyError::Expired | VerifyError::NotYetValid => EXPIRED,
        VerifyError::ReplayDetected => REPLAY,
        VerifyError::ClockRolledBack | VerifyError::StateCorrupt(_) | VerifyError::Io(_) => {
            STATE_ERROR
        }
        _ => OTHER,
    };
    (code, e.to_string())
}

fn set_err(msg: &str) {
    error_buffer::set(msg);
}

#[cfg(test)]
mod tests {
    use super::*;
    use lic_crypto::Keypair;
    use lic_license::{encode, LicenseBuilder};
    use lic_verify::LicenseConfig;
    use std::sync::Mutex;

    /// 测试串行化锁（FFI 单例共享进程级 VERIFIER）。
    static FFI_TEST_LOCK: Mutex<()> = Mutex::new(());

    fn setup_verifier(kp: &Keypair, app_id: Option<&str>) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let mut dir = std::env::temp_dir();
        dir.push(format!(
            "lic_ffi_test_{}_{}_{}",
            std::process::id(),
            nanos,
            seq
        ));
        std::fs::create_dir_all(&dir).unwrap();

        let mut cfg = LicenseConfig::default();
        cfg.public_keys
            .insert("key_001".into(), hex::encode(kp.public.to_bytes()));
        cfg.state_dir = dir.clone();
        cfg.app_id = app_id.map(String::from);
        globals::reset_with_config_for_test(cfg).unwrap();
        dir
    }

    fn read_last_err() -> String {
        let mut buf = vec![0 as c_char; 512];
        let n = GetLastErrorMsg(buf.as_mut_ptr(), buf.len() as c_int);
        if n <= 0 {
            return String::new();
        }
        unsafe { CStr::from_ptr(buf.as_ptr()) }
            .to_string_lossy()
            .into_owned()
    }

    #[test]
    fn buffer_validation_and_not_activated_semantics() {
        let _g = FFI_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(GenerateMachineCode(std::ptr::null_mut(), 64), -1);
        assert_eq!(GenerateMachineCodeEx(std::ptr::null_mut(), 64), -1);

        let empty = CString::new("   ").unwrap();
        assert_eq!(
            VerifyLicense(empty.as_ptr(), std::ptr::null()),
            NOT_ACTIVATED
        );
        assert!(read_last_err().is_empty(), "未激活不应残留错误消息");

        let missing = CString::new("nonexistent_dir_xyz/no_such_license.key").unwrap();
        assert_eq!(VerifyLicenseFile(missing.as_ptr()), NOT_ACTIVATED);
    }

    #[test]
    fn verify_license_file_and_error_codes_end_to_end() {
        let _g = FFI_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let kp = Keypair::generate();
        let dir = setup_verifier(&kp, Some("software_a"));

        // 使用本机真实硬件码测试完整 VerifyLicenseFile 链路（回归修复 String 非 NUL 结尾越界读 UB）
        let mut mc_buf = vec![0 as c_char; 256];
        let mc_len = GenerateMachineCodeEx(mc_buf.as_mut_ptr(), mc_buf.len() as c_int);
        assert!(
            mc_len > 0,
            "GenerateMachineCodeEx failed: {}",
            read_last_err()
        );
        let mc_str = unsafe { CStr::from_ptr(mc_buf.as_ptr()) }
            .to_str()
            .unwrap()
            .to_string();
        let hw = HardwareCode::from_compact(&mc_str).unwrap();

        let signed = LicenseBuilder::new("key_001", "software_a", &hw)
            .exp(0)
            .sign(&kp.secret);
        let encoded = encode(&signed).unwrap();

        let lic_file = dir.join("license.key");
        // 故意不加换行符，使 read_to_string 产生紧凑堆缓冲，验证无越界读取
        std::fs::write(&lic_file, &encoded).unwrap();
        let c_path = CString::new(lic_file.to_str().unwrap()).unwrap();
        assert_eq!(
            VerifyLicenseFile(c_path.as_ptr()),
            OK,
            "VerifyLicenseFile 应验证通过: {}",
            read_last_err()
        );
        // 幂等二次调用
        assert_eq!(VerifyLicenseFile(c_path.as_ptr()), OK);

        // 机器不匹配 -> -1
        let c_lic = CString::new(encoded.as_str()).unwrap();
        let wrong_mc =
            CString::new("00000000000000000000000000000001:00000000000000000000000000000002")
                .unwrap();
        assert_eq!(
            VerifyLicense(c_lic.as_ptr(), wrong_mc.as_ptr()),
            MACHINE_MISMATCH
        );

        // 签名篡改 -> -2
        let mut bad = encoded.clone();
        let ch = bad.pop().unwrap();
        bad.push(if ch == 'A' { 'B' } else { 'A' });
        let c_bad = CString::new(bad).unwrap();
        let c_mc = CString::new(mc_str.as_str()).unwrap();
        let bad_rc = VerifyLicense(c_bad.as_ptr(), c_mc.as_ptr());
        assert!(bad_rc == BAD_SIGNATURE || bad_rc == OTHER);

        // 未知 kid -> -2 (BAD_SIGNATURE)
        let unknown_kid_lic = encode(
            &LicenseBuilder::new("key_999", "software_a", &hw)
                .exp(0)
                .sign(&kp.secret),
        )
        .unwrap();
        let c_unk = CString::new(unknown_kid_lic).unwrap();
        assert_eq!(VerifyLicense(c_unk.as_ptr(), c_mc.as_ptr()), BAD_SIGNATURE);

        // 已过期 -> -3
        let expired_lic = encode(
            &LicenseBuilder::new("key_001", "software_a", &hw)
                .iat(100)
                .exp(200)
                .sign(&kp.secret),
        )
        .unwrap();
        let c_exp = CString::new(expired_lic).unwrap();
        assert_eq!(VerifyLicense(c_exp.as_ptr(), c_mc.as_ptr()), EXPIRED);

        // 产品标识不匹配 -> -100 且错误信息含 app mismatch
        let wrong_app_lic = encode(
            &LicenseBuilder::new("key_001", "other_app", &hw)
                .exp(0)
                .sign(&kp.secret),
        )
        .unwrap();
        let c_app = CString::new(wrong_app_lic).unwrap();
        assert_eq!(VerifyLicense(c_app.as_ptr(), c_mc.as_ptr()), OTHER);
        assert!(read_last_err().contains("app mismatch"));

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn concurrent_activate_allows_exactly_one_winner() {
        // CONC-01 竞态回归测试：8 个线程同时对同一激活码调用 ActivateLicense，
        // 必须严格只有 1 个线程返回 OK (1)，其余 7 个线程全部返回 REPLAY (-4)。
        let _g = FFI_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let kp = Keypair::generate();
        let dir = setup_verifier(&kp, None);

        let mc_str = "a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6:e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2";
        let hw = HardwareCode::from_compact(mc_str).unwrap();
        let encoded = encode(
            &LicenseBuilder::new("key_001", "software_a", &hw)
                .exp(0)
                .sign(&kp.secret),
        )
        .unwrap();

        let barrier = std::sync::Arc::new(std::sync::Barrier::new(8));
        let mut handles = Vec::new();
        for _ in 0..8 {
            let b = barrier.clone();
            let lic = CString::new(encoded.clone()).unwrap();
            let mc = CString::new(mc_str).unwrap();
            handles.push(std::thread::spawn(move || {
                b.wait();
                ActivateLicense(lic.as_ptr(), mc.as_ptr())
            }));
        }

        let results: Vec<c_int> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        let ok_count = results.iter().filter(|&&r| r == OK).count();
        let replay_count = results.iter().filter(|&&r| r == REPLAY).count();
        assert_eq!(
            ok_count, 1,
            "并发 ActivateLicense 只能成功 1 次: {results:?}"
        );
        assert_eq!(replay_count, 7, "其余 7 次必须全部触发 REPLAY: {results:?}");

        std::fs::remove_dir_all(&dir).ok();
    }
}
