//! 进程级单例：验证器缓存（含公钥注册表与状态目录）。
//!
//! 安全边界（公钥、产品标识）配置规则：
//! - **Release 构建**：仅调用 [`LicenseConfig::from_embedded_only()`]，只信任编译期内嵌
//!   `LIC_EMBED_PUBLIC_KEYS` / `LIC_EMBED_APP_ID`，运行时环境变量被完全剔除，杜绝同名 `kid` 公钥注入绕过；
//! - **Debug 构建**：调用 [`LicenseConfig::from_env()`]，允许通过 `LIC_VERIFY_KEYS` /
//!   `LIC_VERIFY_APP_ID` 在本地开发与多语言联调时注入测试公钥。
//!
//! 运维项（`LIC_VERIFY_STATE_DIR`、时间容差）在所有构建下均可由环境变量覆盖。
//!
//! 并发与锁粒度（修复 CONC-01 及取放竞态）：
//! - 耗时的硬件码采集（WMI / IOKit / sysfs）在 `lib.rs` 中于进入本锁**之前**完成；
//! - `VERIFIER` 互斥锁严格串行化状态文件（`state.bin` / `nonce_pool.bin`）读写，
//!   绝不在执行期间将单例置回 `None`，从而彻底消除多线程重复初始化与重放池/计数器丢失更新竞态。

use lic_verify::{LicenseConfig, Verifier, VerifyError};
use std::sync::{Mutex, MutexGuard};

static VERIFIER: Mutex<Option<Verifier>> = Mutex::new(None);

/// FFI 验证器调用错误（区分配置初始化错误与验证业务错误，保留强类型错误码映射）。
#[derive(Debug)]
pub enum FfiError {
    Init(String),
    Verify(VerifyError),
}

fn lock_verifier() -> MutexGuard<'static, Option<Verifier>> {
    VERIFIER
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// 确保验证器已初始化（内部辅助）。
fn ensure_init(guard: &mut MutexGuard<'static, Option<Verifier>>) -> Result<(), FfiError> {
    if guard.is_none() {
        #[cfg(not(debug_assertions))]
        let config =
            LicenseConfig::from_embedded_only().map_err(|e| FfiError::Init(e.to_string()))?;
        #[cfg(debug_assertions)]
        let config = LicenseConfig::from_env().map_err(|e| FfiError::Init(e.to_string()))?;

        config
            .validate()
            .map_err(|e| FfiError::Init(e.to_string()))?;
        **guard = Some(Verifier::from_config(config).map_err(|e| FfiError::Init(e.to_string()))?);
    }
    Ok(())
}

/// 在进程级单例验证器上串行执行验证/激活操作。
///
/// 注意：调用方应先在锁外完成硬件信息采集，使锁内仅执行微秒级验签与状态持久化。
pub fn with_verifier<F, R>(f: F) -> Result<R, FfiError>
where
    F: FnOnce(&mut Verifier) -> Result<R, VerifyError>,
{
    let mut guard = lock_verifier();
    ensure_init(&mut guard)?;
    let verifier = guard
        .as_mut()
        .ok_or_else(|| FfiError::Init("verifier not initialized".into()))?;
    f(verifier).map_err(FfiError::Verify)
}

#[cfg(test)]
pub(crate) fn reset_with_config_for_test(config: LicenseConfig) -> Result<(), String> {
    let mut guard = lock_verifier();
    config.validate().map_err(|e| e.to_string())?;
    *guard = Some(Verifier::from_config(config).map_err(|e| e.to_string())?);
    Ok(())
}
