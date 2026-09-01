//! 激活码编解码：紧凑 JSON <-> Base64 单行字符串。

use crate::SignedLicense;
use base64::{engine::general_purpose::URL_SAFE, Engine};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EncodeError {
    #[error("json serialization failed: {0}")]
    Json(String),
}

#[derive(Debug, Error)]
pub enum DecodeError {
    #[error("base64 decoding failed: {0}")]
    Base64(String),
    #[error("json parsing failed: {0}")]
    Json(String),
    #[error("payload incomplete: missing required field")]
    Incomplete,
}

/// 将签名后的载荷编码为单行 Base64 字符串（URL 安全无填充）。
pub fn encode(signed: &SignedLicense) -> Result<String, EncodeError> {
    // serde_json 默认即紧凑序列化（无空白）。
    let bytes = serde_json::to_vec(signed).map_err(|e| EncodeError::Json(e.to_string()))?;
    Ok(URL_SAFE.encode(&bytes).replace('=', ""))
}

/// 从单行 Base64 字符串解码为签名载荷。
pub fn decode(s: &str) -> Result<SignedLicense, DecodeError> {
    let s = s.trim();
    let mut padded = s.to_string();
    match padded.len() % 4 {
        2 => padded.push_str("=="),
        3 => padded.push('='),
        _ => {}
    }
    let bytes = URL_SAFE
        .decode(&padded)
        .or_else(|_| base64::engine::general_purpose::STANDARD.decode(s))
        .map_err(|e| DecodeError::Base64(e.to_string()))?;
    let lic: SignedLicense =
        serde_json::from_slice(&bytes).map_err(|e| DecodeError::Json(e.to_string()))?;
    Ok(lic)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LicenseBuilder, SignedLicense};
    use lic_crypto::Keypair;
    use lic_hwinfo::HardwareCode;

    fn sample() -> SignedLicense {
        let kp = Keypair::generate();
        let hw = HardwareCode {
            board: Some("b".into()),
            disk: Some("d".into()),
        };
        LicenseBuilder::new("key_001", "software_a", &hw)
            .exp(2000000000)
            .sign(&kp.secret)
    }

    #[test]
    fn encode_decode_roundtrip() {
        let s = sample();
        let encoded = encode(&s).unwrap();
        let decoded = decode(&encoded).unwrap();
        assert_eq!(s, decoded);
    }

    #[test]
    fn encoded_is_single_line() {
        let encoded = encode(&sample()).unwrap();
        assert!(!encoded.contains('\n'));
        assert!(!encoded.contains('\r'));
    }
}
