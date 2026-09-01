//! 加密原语封装：Ed25519 签名、AES-256-GCM 对称加密、Argon2id 口令派生。

mod aes_gcm;
mod argon2;
mod ed25519;

pub use aes_gcm::{
    decrypt, decrypt_with_nonce, encrypt, encrypt_with_nonce, DecryptionError, EncryptionError,
};
pub use argon2::{derive_key, DeriveError};
pub use ed25519::{
    sign, signature_from_base64, signature_to_base64, verify, Keypair, PublicKey, SecretKey,
    SignError, Signature, VerifyError,
};

/// 私钥文件魔数，用于格式识别。
pub const PRIVKEY_MAGIC: &[u8] = b"LICPRIVKEYv1";

/// AES-GCM nonce 长度（12 字节，NIST SP 800-38D）。
pub const AES_NONCE_LEN: usize = 12;

/// AES-GCM 认证标签长度（16 字节）。
pub const AES_TAG_LEN: usize = 16;

/// Argon2id 盐长度（16 字节）。
pub const ARGON2_SALT_LEN: usize = 16;

/// Ed25519 签名长度（64 字节，RFC 8032）。
pub const SIGNATURE_LEN: usize = 64;

/// Ed25519 公钥长度（32 字节）。
pub const PUBLIC_KEY_LEN: usize = 32;

/// Ed25519 私钥长度（32 字节）。
pub const SECRET_KEY_LEN: usize = 32;
