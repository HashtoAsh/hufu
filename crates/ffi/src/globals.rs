//! 进程级单例：公钥注册表与验证器。
//!
//! 公钥来源优先级：
//! 1. 运行时环境变量 `LIC_VERIFY_KEYS`（格式：`kid=hex64;kid2=hex64`）
//! 2. 编译期内嵌 `LIC_EMBED_PUBLIC_KEYS`（同格式）
//!
//! 状态目录：
//! - 运行时环境变量 `LIC_VERIFY_STATE_DIR`
//! - 否则回退到平台默认目录

use lic_verify::{PublicKeyRegistry, Verifier};

/// 获取验证器单例的克隆引用（Verifier 内部状态由 Mutex 保护）。
///
/// 注意：每次返回重新构造的 Verifier，共享底层状态文件。
pub fn verifier() -> Result<Verifier, String> {
    let state_dir = state_dir();
    let keys = load_keys()?;
    Verifier::new(&state_dir, keys).map_err(|e| e.to_string())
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
