//! AES-256-GCM 对称加密，用于私钥文件与本地状态文件。

use aes_gcm::aead::{Aead, KeyInit, OsRng};
use aes_gcm::{AeadCore, Aes256Gcm, Key, Nonce};
use thiserror::Error;

/// 32 字节密钥。
pub type SymKey = [u8; 32];

#[derive(Debug, Error)]
pub enum EncryptionError {
    #[error("aes-gcm encryption failed: {0}")]
    Encrypt(String),
}

#[derive(Debug, Error)]
pub enum DecryptionError {
    #[error("invalid nonce length (expected 12)")]
    NonceLength,
    #[error("aes-gcm decryption failed (wrong key or tampered): {0}")]
    Decrypt(String),
}

/// 用 `key` 加密 `plaintext`，返回 `nonce || ciphertext+tag`。
pub fn encrypt(key: &SymKey, plaintext: &[u8]) -> Result<Vec<u8>, EncryptionError> {
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ciphertext = cipher
        .encrypt(&nonce, plaintext)
        .map_err(|e| EncryptionError::Encrypt(e.to_string()))?;
    let mut out = Vec::with_capacity(12 + ciphertext.len());
    out.extend_from_slice(nonce.as_slice());
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// 解密 `nonce || ciphertext+tag` 格式的数据，需要使用相同的 `key`。
pub fn decrypt(key: &SymKey, blob: &[u8]) -> Result<Vec<u8>, DecryptionError> {
    if blob.len() < 12 {
        return Err(DecryptionError::NonceLength);
    }
    let (nonce_bytes, ciphertext) = blob.split_at(12);
    let nonce = Nonce::from_slice(nonce_bytes);
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| DecryptionError::Decrypt(e.to_string()))
}

/// 使用显式 nonce 加密（用于固定结构文件，nonce 由调用方提供）。
pub fn encrypt_with_nonce(
    key: &SymKey,
    nonce: &[u8; 12],
    plaintext: &[u8],
) -> Result<Vec<u8>, EncryptionError> {
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    cipher
        .encrypt(Nonce::from_slice(nonce), plaintext)
        .map_err(|e| EncryptionError::Encrypt(e.to_string()))
}

/// 使用显式 nonce 解密。
pub fn decrypt_with_nonce(
    key: &SymKey,
    nonce: &[u8; 12],
    ciphertext: &[u8],
) -> Result<Vec<u8>, DecryptionError> {
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    cipher
        .decrypt(Nonce::from_slice(nonce), ciphertext)
        .map_err(|e| DecryptionError::Decrypt(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_decrypt_roundtrip() {
        let key = [0x42u8; 32];
        let pt = b"secret private key bytes";
        let ct = encrypt(&key, pt).unwrap();
        let pt2 = decrypt(&key, &ct).unwrap();
        assert_eq!(pt, pt2.as_slice());
    }

    #[test]
    fn tampered_ciphertext_fails() {
        let key = [0x42u8; 32];
        let ct = encrypt(&key, b"plaintext").unwrap();
        let mut tampered = ct.clone();
        tampered[20] ^= 0xff;
        assert!(decrypt(&key, &tampered).is_err());
    }
}
