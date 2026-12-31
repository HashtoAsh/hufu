//! Argon2id 口令派生（OWASP 2024 推荐参数：m=64MiB, t=3, p=4）。

use argon2::{Algorithm, Argon2, Params, Version};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DeriveError {
    #[error("argon2 derivation failed: {0}")]
    Derive(String),
    #[error("invalid salt length (expected 16)")]
    Salt,
}

/// OWASP 2024 推荐参数：m=64MiB, t=3, p=4，输出 32 字节。
fn owasp_params() -> Result<Params, DeriveError> {
    Params::new(64 * 1024, 3, 4, Some(32)).map_err(|e| DeriveError::Derive(e.to_string()))
}

/// 由 `password` 与 16 字节 `salt` 派生 32 字节密钥。
pub fn derive_key(password: &[u8], salt: &[u8]) -> Result<[u8; 32], DeriveError> {
    if salt.len() != 16 {
        return Err(DeriveError::Salt);
    }
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, owasp_params()?);
    let mut out = [0u8; 32];
    if let Err(e) = argon.hash_password_into(password, salt, &mut out) {
        use zeroize::Zeroize;
        out.zeroize();
        return Err(DeriveError::Derive(e.to_string()));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_derivation() {
        let salt = [1u8; 16];
        let k1 = derive_key(b"password", &salt).unwrap();
        let k2 = derive_key(b"password", &salt).unwrap();
        assert_eq!(k1, k2);
        let k3 = derive_key(b"password2", &salt).unwrap();
        assert_ne!(k1, k3);
    }
}
