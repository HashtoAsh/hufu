//! 生成器后端核心：密钥对生成、私钥文件加解密存储、激活码签发。
//!
//! 私钥文件（kid 感知）格式：
//! [ 12B magic "LICPRIVKEYv1" ]
//! [ 16B salt（Argon2id） ]
//! [ 12B nonce（AES-GCM） ]
//! [ 密文：1B kid 长度 + kid 字节 + 32B Ed25519 私钥 + 16B GCM tag（附尾） ]

use lic_crypto::{
    decrypt_with_nonce, derive_key, encrypt_with_nonce, Keypair, PublicKey, SecretKey,
    PRIVKEY_MAGIC,
};
use lic_hwinfo::HardwareCode;
use lic_license::{LicenseBuilder, SignedLicense};
use thiserror::Error;
use zeroize::Zeroizing;

/// 私钥文件错误。
#[derive(Debug, Error)]
pub enum KeyStoreError {
    #[error("invalid private key file: bad magic")]
    BadMagic,
    #[error("invalid private key file: truncated ({0} bytes)")]
    Truncated(usize),
    #[error("wrong password (decryption failed)")]
    WrongPassword,
    #[error("crypto operation failed: {0}")]
    Crypto(String),
    #[error("invalid key bytes: {0}")]
    InvalidKey(String),
    #[error("io error: {0}")]
    Io(String),
}

/// 校验密钥标识 `kid` 的合法性。
///
/// 规则：非空、长度 ≤ 255 字节、不以 `.` 开头、不含 `..` / 路径分隔符 / `:` / `=` / `;`
/// / 空白或控制字符（防止私钥文件路径穿越，以及与 `LIC_EMBED_PUBLIC_KEYS` 分隔符冲突）。
pub fn validate_kid(kid: &str) -> Result<(), KeyStoreError> {
    if kid.is_empty() || kid.trim() != kid {
        return Err(KeyStoreError::InvalidKey(
            "kid must not be empty or have leading/trailing whitespace".into(),
        ));
    }
    if kid.len() > 255 {
        return Err(KeyStoreError::InvalidKey(
            "kid too long (max 255 bytes)".into(),
        ));
    }
    if kid.starts_with('.') || kid.contains("..") {
        return Err(KeyStoreError::InvalidKey(
            "kid must not start with '.' or contain '..'".into(),
        ));
    }
    if kid
        .chars()
        .any(|c| matches!(c, '=' | ';' | '/' | '\\' | ':') || c.is_control() || c.is_whitespace())
    {
        return Err(KeyStoreError::InvalidKey(
            "kid must not contain '=', ';', '/', '\\', ':', whitespace, or control characters"
                .into(),
        ));
    }
    Ok(())
}

/// 密钥对信息（生成时返回）。
pub struct GeneratedKey {
    pub kid: String,
    pub secret: SecretKey,
    pub public: PublicKey,
}

/// 生成新的密钥对。
pub fn generate_keypair(kid: impl Into<String>) -> GeneratedKey {
    let kp = Keypair::generate();
    GeneratedKey {
        kid: kid.into(),
        secret: kp.secret,
        public: kp.public,
    }
}

/// 签发激活码。
pub fn issue_license(
    secret: &SecretKey,
    kid: &str,
    app: &str,
    hardware: &HardwareCode,
    exp: u64,
) -> SignedLicense {
    LicenseBuilder::new(kid, app, hardware)
        .exp(exp)
        .sign(secret)
}

/// 公钥导出为 hex（用于注册到验证库）。
pub fn public_key_hex(public: &PublicKey) -> String {
    hex::encode(public.to_bytes())
}

/// kid 感知的密钥文件：加密 {kid_len + kid + privkey} 一起存储。
///
/// 格式：[ 12B magic ][ 16B salt ][ 12B nonce ][ ciphertext+tag ]
pub fn save_keyfile(
    kid: &str,
    secret: &SecretKey,
    password: &[u8],
) -> Result<Vec<u8>, KeyStoreError> {
    use rand::RngCore;
    validate_kid(kid)?;

    let mut salt = [0u8; 16];
    let mut nonce = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut salt);
    rand::thread_rng().fill_bytes(&mut nonce);

    // 明文：1B kid 长度 + kid 字节 + 32B 私钥（Zeroizing 保证任何返回路径都自动清零）
    let kid_bytes = kid.as_bytes();
    let mut plaintext = Zeroizing::new(Vec::with_capacity(1 + kid_bytes.len() + 32));
    plaintext.push(kid_bytes.len() as u8);
    plaintext.extend_from_slice(kid_bytes);
    let raw_secret = Zeroizing::new(secret.to_bytes());
    plaintext.extend_from_slice(&*raw_secret);

    let key = Zeroizing::new(
        derive_key(password, &salt).map_err(|e| KeyStoreError::Crypto(e.to_string()))?,
    );
    let ciphertext = encrypt_with_nonce(&key, &nonce, &plaintext)
        .map_err(|e| KeyStoreError::Crypto(e.to_string()))?;

    let mut out = Vec::with_capacity(PRIVKEY_MAGIC.len() + 16 + 12 + ciphertext.len());
    out.extend_from_slice(PRIVKEY_MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// 从密钥文件加载，返回 (kid, 私钥)。
pub fn load_keyfile(blob: &[u8], password: &[u8]) -> Result<(String, SecretKey), KeyStoreError> {
    let magic_len = PRIVKEY_MAGIC.len(); // 12 ("LICPRIVKEYv1")
    if blob.len() < magic_len + 16 + 12 + 16 {
        return Err(KeyStoreError::Truncated(blob.len()));
    }
    if &blob[..magic_len] != PRIVKEY_MAGIC {
        return Err(KeyStoreError::BadMagic);
    }
    let salt = &blob[magic_len..magic_len + 16];
    let nonce_bytes = &blob[magic_len + 16..magic_len + 16 + 12];
    let ciphertext = &blob[magic_len + 16 + 12..];

    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(nonce_bytes);

    let key = Zeroizing::new(
        derive_key(password, salt).map_err(|e| KeyStoreError::Crypto(e.to_string()))?,
    );
    // 解密明文（含私钥字节）由 Zeroizing 托管，错误分支提前返回也会自动清零
    let plaintext = Zeroizing::new(
        decrypt_with_nonce(&key, &nonce, ciphertext).map_err(|_| KeyStoreError::WrongPassword)?,
    );

    if plaintext.len() < 1 + 32 {
        return Err(KeyStoreError::InvalidKey("bad keyfile payload".into()));
    }
    let kid_len = plaintext[0] as usize;
    if plaintext.len() != 1 + kid_len + 32 {
        return Err(KeyStoreError::InvalidKey("bad kid length".into()));
    }
    let kid = String::from_utf8(plaintext[1..1 + kid_len].to_vec())
        .map_err(|e| KeyStoreError::InvalidKey(format!("kid utf8: {e}")))?;
    validate_kid(&kid)?;
    let secret = SecretKey::from_bytes(&plaintext[1 + kid_len..1 + kid_len + 32])
        .map_err(|e| KeyStoreError::InvalidKey(e.to_string()))?;
    Ok((kid, secret))
}

/// 解析机器硬件码紧凑字符串为 HardwareCode，并做**严格校验**
/// （修复评审 FUN-04）：格式 `board_hash:disk_hash`，非空维度必须是 32 位 hex。
pub fn parse_hardware_code(mid: &str) -> Result<HardwareCode, KeyStoreError> {
    let hw = HardwareCode::from_compact(mid)
        .ok_or_else(|| KeyStoreError::InvalidKey("bad hardware code".into()))?;
    for (name, field) in [("board", &hw.board), ("disk", &hw.disk)] {
        if let Some(v) = field {
            if v.len() != 32 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(KeyStoreError::InvalidKey(format!(
                    "bad {name} hash: not 32 hex"
                )));
            }
        }
    }
    Ok(hw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyfile_roundtrip_preserves_kid() {
        let kp = Keypair::generate();
        let blob = save_keyfile("key_007", &kp.secret, b"my-password").unwrap();
        let (kid, restored) = load_keyfile(&blob, b"my-password").unwrap();
        assert_eq!(kid, "key_007");
        assert_eq!(restored.to_bytes(), kp.secret.to_bytes());
    }

    #[test]
    fn keyfile_wrong_password_fails() {
        let kp = Keypair::generate();
        let blob = save_keyfile("key_007", &kp.secret, b"correct").unwrap();
        assert!(matches!(
            load_keyfile(&blob, b"wrong"),
            Err(KeyStoreError::WrongPassword)
        ));
    }

    #[test]
    fn validate_kid_rejects_delimiters_and_empty() {
        assert!(validate_kid("key_001").is_ok());
        assert!(validate_kid("prod-2026.v1").is_ok());
        for bad in [
            "", " ", " key", "key ", "a=b", "a;b", "a b", "a\nb", "../evil", "..\\evil", "a/b",
            "a\\b", "c:key", ".hidden", "a..b",
        ] {
            assert!(validate_kid(bad).is_err(), "expected invalid kid: {bad:?}");
        }
    }

    #[test]
    fn parse_hardware_code_strict_hex_check() {
        let valid = "a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6:e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2";
        let hw = parse_hardware_code(valid).unwrap();
        assert_eq!(
            hw.board.as_deref(),
            Some("a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6")
        );
        assert_eq!(hw.disk.as_deref(), Some("e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2"));

        // 磁盘缺失允许解析（主板命中即可），33 位或非 hex 必须拒绝
        assert!(parse_hardware_code("a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6:").is_ok());
        assert!(parse_hardware_code(
            "a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6:e7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c"
        )
        .is_err());
        assert!(parse_hardware_code("no_colon").is_err());
    }
}
