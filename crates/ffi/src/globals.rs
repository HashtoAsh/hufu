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

use lic_verify::{PublicKeyRegistry, Verifier};
use once_cell::sync::Lazy;
use std::sync::{Mutex, MutexGuard};

static VERIFIER: Lazy<Mutex<Option<Verifier>>> = Lazy::new(|| Mutex::new(None));

/// 获取验证器（首次调用时按环境配置构建并缓存，之后复用）。
pub fn verifier() -> Result<MutexGuard<'static, Option<Verifier>>, String> {
    let mut guard = VERIFIER.lock().unwrap();
    if guard.is_none() {
        let state_dir = state_dir();
        let keys = load_keys()?;
        let v = Verifier::new(&state_dir, keys).map_err(|e| e.to_string())?;
        *guard = Some(v);
    }
    Ok(guard)
}

fn load_keys() -> Result<PublicKeyRegistry, String> {
    let mut reg = PublicKeyRegistry::new();
    let raw = std::env::var("LIC_VERIFY_KEYS")
        .ok()
        .or_else(|| option_env!("LIC_EMBED_PUBLIC_KEYS").map(|s| s.to_string()))
        .unwrap_or_default();
    if raw.is_empty() {
        return Ok(reg);
    }
    for pair in raw.split(';') {
        let pair = pair.trim();
        if pair.is_empty() {
            continue;
        }
        let (kid, hex) = pair
            .split_once('=')
            .ok_or_else(|| format!("invalid key pair: {pair}"))?;
        let bytes = hex::decode(hex.trim()).map_err(|e| format!("hex decode: {e}"))?;
        if bytes.len() != 32 {
            return Err(format!("public key must be 32 bytes, got {}", bytes.len()));
        }
        reg.add_bytes(kid.trim(), &bytes)?;
    }
    Ok(reg)
}

fn state_dir() -> std::path::PathBuf {
    if let Ok(d) = std::env::var("LIC_VERIFY_STATE_DIR") {
        return std::path::PathBuf::from(d);
    }
    default_state_dir()
}

fn default_state_dir() -> std::path::PathBuf {
    #[cfg(windows)]
    {
        if let Ok(p) = std::env::var("PROGRAMDATA") {
            return std::path::PathBuf::from(p).join("license_verify");
        }
        std::path::PathBuf::from("C:\\ProgramData\\license_verify")
    }
    #[cfg(not(windows))]
    {
        if let Ok(home) = std::env::var("HOME") {
            return std::path::PathBuf::from(home).join(".local/share/license_verify");
        }
        std::path::PathBuf::from("/var/lib/license_verify")
    }
}
