//! Ed25519 签名与验签。

use ed25519_dalek::{Signer, SigningKey, Verifier, VerifyingKey, SIGNATURE_LENGTH as ED_SIG_LEN};
use rand_core::OsRng;
use thiserror::Error;

pub use ed25519_dalek::Signature;

/// Ed25519 私钥（32 字节）。SigningKey 在 zeroize 特性启用时 drop 自动清零。
///
/// 注意：`Debug` 显式脱敏（不打印私钥字节），避免日志/panic 路径泄露秘密
/// （修复评审 SEC-04）。如需克隆请用 `Clone`。
#[derive(Clone)]
pub struct SecretKey(pub(crate) SigningKey);

impl std::fmt::Debug for SecretKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretKey")
            .field("secret", &"[REDACTED]")
            .finish()
    }
}

/// Ed25519 公钥（32 字节）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PublicKey(pub(crate) VerifyingKey);

/// 密钥对。
pub struct Keypair {
    pub secret: SecretKey,
    pub public: PublicKey,
}

#[derive(Debug, Error)]
pub enum SignError {
    #[error("invalid secret key bytes (expected 32)")]
    InvalidSecretKey,
}

#[derive(Debug, Error)]
pub enum VerifyError {
    #[error("invalid public key bytes (expected 32)")]
    InvalidPublicKey,
    #[error("invalid signature bytes (expected 64)")]
    InvalidSignature,
    #[error("signature verification failed")]
    InvalidSignatureValue,
}

impl Keypair {
    /// 生成新的密钥对，使用 CSPRNG。
    pub fn generate() -> Self {
        let signing = SigningKey::generate(&mut OsRng);
        let verifying = signing.verifying_key();
        Self {
            secret: SecretKey(signing),
            public: PublicKey(verifying),
        }
    }
}

impl SecretKey {
    /// 从 32 字节恢复私钥。
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SignError> {
        if bytes.len() != 32 {
            return Err(SignError::InvalidSecretKey);
        }
        let mut arr = [0u8; 32];
        arr.copy_from_slice(bytes);
        Ok(Self(SigningKey::from_bytes(&arr)))
    }

    /// 导出 32 字节私钥。
    pub fn to_bytes(&self) -> [u8; 32] {
        self.0.to_bytes()
    }

    /// 派生对应的公钥。
    pub fn public(&self) -> PublicKey {
        PublicKey(self.0.verifying_key())
    }
}

impl PublicKey {
    /// 从 32 字节恢复公钥。
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, VerifyError> {
        if bytes.len() != 32 {
            return Err(VerifyError::InvalidPublicKey);
        }
        let mut arr = [0u8; 32];
        arr.copy_from_slice(bytes);
        VerifyingKey::from_bytes(&arr)
            .map(PublicKey)
            .map_err(|_| VerifyError::InvalidPublicKey)
    }

    /// 导出 32 字节公钥。
    pub fn to_bytes(&self) -> [u8; 32] {
        self.0.to_bytes()
    }
}

/// 对 `message` 用 `secret` 签名，返回 64 字节签名。
pub fn sign(secret: &SecretKey, message: &[u8]) -> Signature {
    secret.0.sign(message)
}

/// 验证 `signature` 是否由对应公钥对 `message` 的合法签名。
pub fn verify(
    public: &PublicKey,
    message: &[u8],
    signature: &Signature,
) -> Result<(), VerifyError> {
    public
        .0
        .verify(message, signature)
        .map_err(|_| VerifyError::InvalidSignatureValue)
}

/// 将签名编码为 Base64 字符串（标准字母表，含填充）。
pub fn signature_to_base64(sig: &Signature) -> String {
    use base64::{engine::general_purpose::STANDARD, Engine};
    STANDARD.encode(sig.to_bytes())
}

/// 从 Base64 字符串解码签名。
pub fn signature_from_base64(s: &str) -> Result<Signature, VerifyError> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let bytes = STANDARD
        .decode(s)
        .map_err(|_| VerifyError::InvalidSignature)?;
    if bytes.len() != ED_SIG_LEN {
        return Err(VerifyError::InvalidSignature);
    }
    let mut arr = [0u8; 64];
    arr.copy_from_slice(&bytes);
    Ok(Signature::from_bytes(&arr))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_verify_roundtrip() {
        let kp = Keypair::generate();
        let msg = b"hello license";
        let sig = sign(&kp.secret, msg);
        assert!(verify(&kp.public, msg, &sig).is_ok());
        assert!(verify(&kp.public, b"tampered", &sig).is_err());
    }

    #[test]
    fn key_recovery_from_bytes() {
        let kp = Keypair::generate();
        let secret_bytes = kp.secret.to_bytes();
        let restored = SecretKey::from_bytes(&secret_bytes).unwrap();
        assert_eq!(restored.public().to_bytes(), kp.public.to_bytes());
    }

    #[test]
    fn debug_redacts_secret_material() {
        // SEC-04 回归：Debug 输出不得包含私钥字节，且明确标记脱敏
        use base64::{engine::general_purpose::STANDARD, Engine};
        let kp = Keypair::generate();
        let dbg = format!("{:?}", kp.secret);
        assert!(dbg.contains("REDACTED"), "Debug 应标记脱敏: {dbg}");
        let b64 = STANDARD.encode(kp.secret.to_bytes());
        assert!(!dbg.contains(&b64), "Debug 不得泄露私钥字节: {dbg}");
    }
}
