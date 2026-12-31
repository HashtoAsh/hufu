//! 状态文件加密密钥派生（方案 1：设备身份派生）。
//!
//! 密钥 = KDF(编译期内嵌种子, 设备身份)
//! - 种子：构建时经环境变量 `LIC_STATE_SEED`（64 字符 hex，32 字节）内嵌；
//!   release 构建缺失该变量时**编译期断言强制失败**（修复评审 SEC-03），
//!   不再静默回退公开默认种子；默认种子仅限 debug/测试构建。
//! - 设备身份：Windows 取注册表 `HKLM\SOFTWARE\Microsoft\Cryptography\MachineGuid`；
//!   其他平台读 `/etc/machine-id`；均失败时回退主机名。
//!
//! 效果：同一份二进制在不同机器上使用不同密钥，源码/二进制泄露不再直接等于
//! 状态文件可解密；攻击者需同时取得种子与目标机器设备身份。

use lic_crypto::{decrypt, DecryptionError};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::OnceLock;

/// 派生主状态密钥（nonce 池与防回滚共用，进程内首次计算后缓存，避免每次验证重复访问注册表）。
pub fn state_key() -> [u8; 32] {
    static CACHED_KEY: OnceLock<[u8; 32]> = OnceLock::new();
    *CACHED_KEY.get_or_init(|| {
        let seed = seed();
        derive_key(&seed, &device_id())
    })
}

/// 解密状态文件（`state.bin` / `nonce_pool.bin`）：优先使用当前派生密钥，失败时回退旧版固定密钥以支持平滑迁移。
pub(crate) fn decrypt_state_blob(blob: &[u8]) -> Result<Vec<u8>, DecryptionError> {
    match decrypt(&state_key(), blob) {
        Ok(pt) => Ok(pt),
        Err(_) => decrypt(&legacy_state_key(), blob),
    }
}

/// 原子写入状态文件：先写入同目录临时文件并 `sync_all`，再重命名替换，防止崩溃或断电造成半截损坏文件。
pub(crate) fn atomic_write(dir: &Path, filename: &str, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let target = dir.join(filename);
    let tmp = dir.join(format!(
        ".{filename}.{}.{}.tmp",
        std::process::id(),
        rand::random::<u32>()
    ));
    let write_res = (|| -> std::io::Result<()> {
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, &target)
    })();
    if write_res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    write_res
}

/// 旧版固定密钥（v1.1 早期版本使用），仅用于平滑迁移解密旧状态文件。
pub fn legacy_state_key() -> [u8; 32] {
    [
        0x4c, 0x49, 0x43, 0x5f, 0x52, 0x45, 0x50, 0x4c, 0x41, 0x59, 0x5f, 0x4b, 0x45, 0x59, 0x00,
        0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
        0x10, 0x11,
    ]
}

/// 编译期内嵌种子（32 字节）。优先 `LIC_STATE_SEED` 环境变量（hex 64 字符）。
///
/// 生产（release）构建强制要求该变量存在（见下方编译期断言），防止静默
/// 回退到公开默认种子导致状态文件可被解密/伪造（修复评审 SEC-03）；
/// 默认种子仅用于 debug/测试构建的便利。
fn seed() -> [u8; 32] {
    if let Some(raw) = option_env!("LIC_STATE_SEED") {
        if let Ok(bytes) = hex::decode(raw.trim()) {
            if bytes.len() == 32 {
                let mut s = [0u8; 32];
                s.copy_from_slice(&bytes);
                return s;
            }
        }
    }
    #[cfg(debug_assertions)]
    {
        // 开发/测试默认种子（仅 debug 构建使用；release 已由编译期断言拦截）
        [
            0x4c, 0x49, 0x43, 0x5f, 0x53, 0x54, 0x41, 0x54, 0x45, 0x5f, 0x53, 0x45, 0x45, 0x44,
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
            0x0e, 0x0f, 0x10, 0x11,
        ]
    }
    #[cfg(not(debug_assertions))]
    {
        unreachable!("release 构建必须设置 LIC_STATE_SEED（编译期断言已强制）")
    }
}

/// 生产构建（release）编译期断言：必须提供 64 位 hex 的 `LIC_STATE_SEED`，
/// 否则拒绝编译——绝不静默使用源码中可见的默认种子（修复评审 SEC-03）。
#[cfg(not(debug_assertions))]
const _LIC_STATE_SEED_REQUIRED: () = {
    const LIC_STATE_SEED: Option<&str> = option_env!("LIC_STATE_SEED");
    const fn is_valid_hex64(s: &str) -> bool {
        let bytes = s.as_bytes();
        if bytes.len() != 64 {
            return false;
        }
        let mut i = 0;
        while i < bytes.len() {
            if !bytes[i].is_ascii_hexdigit() {
                return false;
            }
            i += 1;
        }
        true
    }
    assert!(
        matches!(LIC_STATE_SEED, Some(s) if is_valid_hex64(s)),
        "release 构建必须设置 LIC_STATE_SEED（64 位 hex 随机值）"
    );
};

/// 设备身份标识（字符串）。
fn device_id() -> String {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok(k) = hklm.open_subkey(r"SOFTWARE\Microsoft\Cryptography") {
            if let Ok(guid) = k.get_value::<String, _>("MachineGuid") {
                if !guid.trim().is_empty() {
                    return format!("win-guid:{guid}");
                }
            }
        }
        hostname_fallback()
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = std::process::Command::new("ioreg")
            .args(["-rd1", "-c", "IOPlatformExpertDevice"])
            .output()
        {
            if out.status.success() {
                if let Ok(text) = String::from_utf8(out.stdout) {
                    for line in text.lines() {
                        if let Some(pos) = line.find("\"IOPlatformUUID\"") {
                            if let Some(eq) = line[pos..].find('=') {
                                let rhs = line[pos + eq + 1..].trim().trim_matches('"').trim();
                                let stripped = rhs.replace('-', "");
                                let is_placeholder = stripped.is_empty()
                                    || stripped.bytes().all(|b| b == b'0')
                                    || stripped.bytes().all(|b| b == b'f' || b == b'F');
                                if !is_placeholder {
                                    return format!("mac-uuid:{rhs}");
                                }
                            }
                        }
                    }
                }
            }
        }
        hostname_fallback()
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        for p in ["/etc/machine-id", "/var/lib/dbus/machine-id"] {
            if let Ok(id) = std::fs::read_to_string(p) {
                let id = id.trim().to_string();
                if !id.is_empty() {
                    return format!("machine-id:{id}");
                }
            }
        }
        hostname_fallback()
    }
}

/// 主机名兜底（不理想但保证跨平台可用）。
fn hostname_fallback() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "unknown-host".to_string())
}

/// 双层 SHA-256 派生：seed 与设备身份均参与，输出 32 字节密钥。
fn derive_key(seed: &[u8; 32], device: &str) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"lic-state-v1|");
    h.update(seed);
    h.update(b"|");
    h.update(device.as_bytes());
    let d1 = h.finalize();

    let mut h2 = Sha256::new();
    h2.update(b"lic-state-v1-final|");
    h2.update(d1);
    let d2 = h2.finalize();

    let mut out = [0u8; 32];
    out.copy_from_slice(&d2);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_is_stable_and_32_bytes() {
        let k1 = state_key();
        let k2 = state_key();
        assert_eq!(k1.len(), 32);
        assert_eq!(k1, k2, "同一设备上密钥应稳定");
    }

    #[test]
    fn legacy_key_has_expected_len() {
        assert_eq!(legacy_state_key().len(), 32);
    }

    #[test]
    fn device_id_not_empty() {
        assert!(!device_id().is_empty());
    }
}
