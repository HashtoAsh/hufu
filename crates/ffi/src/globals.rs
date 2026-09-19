//! 进程级单例：验证器缓存（含公钥注册表与状态目录）。
//!
//! 配置来源（进程内**首次使用**时读取一次并缓存）：
//! 1. 运行时环境变量 `LIC_VERIFY_KEYS`（格式：`kid=hex64;kid2=hex64`）
//! 2. 编译期内嵌 `LIC_EMBED_PUBLIC_KEYS`（同格式）
//!
//! 状态目录：
//! - 运行时环境变量 `LIC_VERIFY_STATE_DIR`
//! - 否则回退到平台默认目录
//!
//! 线程安全（修复评审 SMELL-01/02）：验证器以进程级单例缓存于 `Mutex`，
//! 同一进程内多线程调用被串行化——既避免每次调用重复打开/解密状态文件，
//! 也避免并发读写同一状态文件造成丢失更新。
//!
//! CONC-01 修复：使用 `with_verifier` 替代直接持有 `MutexGuard`，
//! 锁仅在初始化和取放时短暂持有，验证期间不持锁。

use lic_verify::{LicenseConfig, VerifyError, Verifier};
use once_cell::sync::Lazy;
use std::sync::Mutex;

static VERIFIER: Lazy<Mutex<Option<Verifier>>> = Lazy::new(|| Mutex::new(None));

/// 确保验证器已初始化（内部辅助）。
fn ensure_init(guard: &mut std::sync::MutexGuard<'static, Option<Verifier>>) -> Result<(), String> {
    if guard.is_none() {
        let config = LicenseConfig::from_env().map_err(|e| e.to_string())?;
        config.validate().map_err(|e| e.to_string())?;
        **guard = Some(Verifier::from_config(config).map_err(|e| e.to_string())?);
    }
    Ok(())
}

/// 在验证器上执行操作，最小化锁持有时间（CONC-01 修复）。
///
/// 锁仅在初始化（首次）和取放 Verifier 时短暂持有，
/// 验证期间调用方闭包不持锁，允许其他线程并发初始化。
pub fn with_verifier<F, R>(f: F) -> Result<R, String>
where
    F: FnOnce(&mut Verifier) -> Result<R, VerifyError>,
{
    // 1. 持锁初始化（仅首次）
    let mut guard = VERIFIER.lock().map_err(|e| e.to_string())?;
    ensure_init(&mut guard)?;

    // 2. 取出 Verifier，释放锁
    let mut verifier = guard.take().unwrap();
    drop(guard);

    // 3. 闭包执行（不持锁）
    let result = f(&mut verifier);

    // 4. 放回 Verifier，短暂持锁
    let mut guard = VERIFIER.lock().map_err(|e| e.to_string())?;
    *guard = Some(verifier);

    result.map_err(|e| e.to_string())
}

/// 获取验证器（向后兼容，保持原有接口）。
/// 注意：返回的 MutexGuard 在整个使用期间持有锁。
/// 新代码建议使用 `with_verifier` 以减少锁竞争。
pub fn verifier() -> Result<std::sync::MutexGuard<'static, Option<Verifier>>, String> {
    let mut guard = VERIFIER.lock().unwrap();
    ensure_init(&mut guard)?;
    Ok(guard)
}
