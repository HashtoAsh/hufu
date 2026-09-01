//! 状态文件加密密钥派生（方案 1：设备身份派生）。
//!
//! 密钥 = KDF(编译期内嵌种子, 设备身份)
//! - 种子：构建时经环境变量 `LIC_STATE_SEED`（64 字符 hex，32 字节）内嵌；
//!   未配置时回退到内置默认种子（开发/测试便利），生产构建必须显式设置。
//! - 设备身份：Windows 取注册表 `HKLM\SOFTWARE\Microsoft\Cryptography\MachineGuid`；
//!   其他平台读 `/etc/machine-id`；均失败时回退主机名。
//!
//! 效果：同一份二进制在不同机器上使用不同密钥，源码/二进制泄露不再直接等于
//! 状态文件可解密；攻击者需同时取得种子与目标机器设备身份。

use sha2::{Digest, Sha256};

/// 派生主状态密钥（nonce 池与防回滚共用）。
pub fn state_key() -> [u8; 32] {
    let seed = seed();
    derive_key(&seed, &device_id())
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
    // 开发/测试默认种子（生产构建务必通过 LIC_STATE_SEED 覆盖）
    [
        0x4c, 0x49, 0x43, 0x5f, 0x53, 0x54, 0x41, 0x54, 0x45, 0x5f, 0x53, 0x45, 0x45, 0x44, 0x00,
        0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
        0x10, 0x11,
    ]
}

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
    #[cfg(not(windows))]
    {
        if let Ok(id) = std::fs::read_to_string("/etc/machine-id") {
            let id = id.trim().to_string();
            if !id.is_empty() {
                return format!("machine-id:{id}");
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
