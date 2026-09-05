//! 载荷结构定义与签名。

use lic_crypto::{sign, signature_from_base64, signature_to_base64, verify, SecretKey, Signature};
use lic_hwinfo::HardwareCode;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// 签发/验证错误。
#[derive(Debug, Error)]
#[allow(clippy::enum_variant_names)] // Bad* 前缀表达"错误"语义，命名清晰，保留
pub enum LicenseError {
    #[error("signature verification failed")]
    BadSignature,
    #[error("invalid signature encoding: {0}")]
    BadSigEncoding(String),
    #[error("hardware code decode failed")]
    BadHardwareCode,
}

/// 激活码载荷（不含签名），用于序列化与签名。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct License {
    pub ver: String,
    pub kid: String,
    pub mid: String,
    pub app: String,
    pub iat: u64,
    pub exp: u64,
    pub nonce: String,
}

/// 已签名的完整载荷（含 sig 字段）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SignedLicense {
    #[serde(flatten)]
    pub license: License,
    pub sig: String,
}

/// 构建器，生成器侧使用。
pub struct LicenseBuilder {
    ver: String,
    kid: String,
    mid: String,
    app: String,
    iat: u64,
    exp: u64,
    nonce: String,
}

impl LicenseBuilder {
    pub fn new(kid: impl Into<String>, app: impl Into<String>, hardware: &HardwareCode) -> Self {
        let mut nonce_bytes = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut nonce_bytes);
        Self {
            ver: super::PAYLOAD_VERSION.to_string(),
            kid: kid.into(),
            mid: hardware.to_compact(),
            app: app.into(),
            iat: now_unix(),
            exp: 0,
            nonce: hex::encode(nonce_bytes),
        }
    }

    /// 设置签发时间（Unix 秒）。
    pub fn iat(mut self, t: u64) -> Self {
        self.iat = t;
        self
    }

    /// 设置过期时间（Unix 秒），0 表示永不过期。
    pub fn exp(mut self, t: u64) -> Self {
        self.exp = t;
        self
    }

    /// 用私钥签名，生成 SignedLicense。
    pub fn sign(self, secret: &SecretKey) -> SignedLicense {
        let license = License {
            ver: self.ver,
            kid: self.kid,
            mid: self.mid,
            app: self.app,
            iat: self.iat,
            exp: self.exp,
            nonce: self.nonce,
        };
        let signing_input = signing_input(&license);
        let sig: Signature = sign(secret, &signing_input);
        SignedLicense {
            license,
            sig: signature_to_base64(&sig),
        }
    }
}

impl SignedLicense {
    /// 用公钥验证签名。
    pub fn verify_signature(&self, public: &lic_crypto::PublicKey) -> Result<(), LicenseError> {
        let sig = signature_from_base64(&self.sig)
            .map_err(|e| LicenseError::BadSigEncoding(e.to_string()))?;
        let signing_input = signing_input(&self.license);
        verify(public, &signing_input, &sig).map_err(|_| LicenseError::BadSignature)
    }

    /// 提取机器硬件码。
    pub fn hardware_code(&self) -> Result<HardwareCode, LicenseError> {
        HardwareCode::from_compact(&self.license.mid).ok_or(LicenseError::BadHardwareCode)
    }
}

/// 计算签名输入：License 全部字段的确定性 JSON 序列化（sig 除外）。
///
/// serde 按结构体声明顺序输出字段，JSON 自定界（长度/引号/类型明确），
/// 不存在「无分隔符拼接」的规范化碰撞（修复评审 SEC-02）。
/// 结构体字段与签名输入天然一一对应——新增字段自动被签名覆盖，
/// 不再依赖手工维护字段清单。
fn signing_input(lic: &License) -> Vec<u8> {
    // License 仅含 String/u64，序列化不可失败
    serde_json::to_vec(lic).expect("License 序列化不可失败")
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lic_crypto::Keypair;

    #[test]
    fn sign_verify_roundtrip() {
        let kp = Keypair::generate();
        let hw = HardwareCode {
            board: Some("b".into()),
            disk: Some("d".into()),
        };
        let signed = LicenseBuilder::new("key_001", "software_a", &hw)
            .exp(2000000000)
            .sign(&kp.secret);
        assert!(signed.verify_signature(&kp.public).is_ok());
    }

    #[test]
    fn tampered_signature_fails() {
        let kp = Keypair::generate();
        let hw = HardwareCode {
            board: Some("b".into()),
            disk: Some("d".into()),
        };
        let mut signed = LicenseBuilder::new("key_001", "software_a", &hw)
            .exp(2000000000)
            .sign(&kp.secret);
        signed.license.app = "software_b".to_string();
        assert!(signed.verify_signature(&kp.public).is_err());
    }

    #[test]
    fn signing_input_is_canonical_and_covers_all_fields() {
        // SEC-02 回归：签名输入是包含全部业务字段的确定性 JSON，
        // 且不含 sig；新增字段将被自动覆盖，不再手工维护。
        let kp = Keypair::generate();
        let hw = HardwareCode {
            board: Some("b".into()),
            disk: Some("d".into()),
        };
        let signed = LicenseBuilder::new("key_001", "software_a", &hw)
            .exp(2000000000)
            .sign(&kp.secret);

        let input = String::from_utf8(signing_input(&signed.license)).unwrap();
        for field in ["ver", "kid", "mid", "app", "iat", "exp", "nonce"] {
            assert!(
                input.contains(&format!("\"{field}\":")),
                "字段 {field} 必须被签名覆盖，实际输入: {input}"
            );
        }
        assert!(!input.contains("\"sig\""), "sig 不得出现在签名输入中");
    }

    #[test]
    fn field_value_changes_invalidate_signature() {
        // 任一业务字段被篡改都应导致验签失败（逐字段抽查）
        let kp = Keypair::generate();
        let hw = HardwareCode {
            board: Some("b".into()),
            disk: Some("d".into()),
        };
        for mutate in [
            Box::new(|l: &mut License| l.app = "other".into()) as Box<dyn Fn(&mut License)>,
            Box::new(|l: &mut License| l.exp = 1),
            Box::new(|l: &mut License| l.mid = "x:y".into()),
            Box::new(|l: &mut License| l.nonce = "deadbeef".into()),
        ] {
            let mut signed = LicenseBuilder::new("key_001", "software_a", &hw)
                .exp(2000000000)
                .sign(&kp.secret);
            mutate(&mut signed.license);
            assert!(signed.verify_signature(&kp.public).is_err());
        }
    }
}
