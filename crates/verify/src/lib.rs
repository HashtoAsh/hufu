//! 验证引擎：验签 + 硬件码模糊匹配 + 时间校验 + 重放/回滚防护。

mod error;
mod public_keys;
mod replay;
mod state;
mod state_key;

use lic_hwinfo::{fuzzy_match, HardwareCode, HardwareMatch, RawHardwareCode, DEFAULT_THRESHOLD};
use lic_license::{decode, SignedLicense};
use std::time::{SystemTime, UNIX_EPOCH};

pub use error::{VerifyError, VerifyResult};
pub use public_keys::PublicKeyRegistry;
pub use replay::ReplayGuard;
pub use state::StateManager;
pub use state_key::{legacy_state_key, state_key};

/// 验证器，组合各防护组件。
pub struct Verifier {
    keys: PublicKeyRegistry,
    replay: ReplayGuard,
    state: StateManager,
    threshold: f64,
}

impl Verifier {
    /// 创建验证器。`state_dir` 为状态文件目录（防回滚计数器 + nonce 池）。
    pub fn new(
        state_dir: impl AsRef<std::path::Path>,
        keys: PublicKeyRegistry,
    ) -> Result<Self, VerifyError> {
        Ok(Self {
            keys,
            replay: ReplayGuard::open(state_dir.as_ref())?,
            state: StateManager::open(state_dir.as_ref())?,
            threshold: DEFAULT_THRESHOLD,
        })
    }

    /// 设置模糊匹配阈值。
    pub fn with_threshold(mut self, threshold: f64) -> Self {
        self.threshold = threshold;
        self
    }

    /// 验证激活码。
    ///
    /// `machine_code` 为 None 时，库内部重新采集当前机器硬件码。
    pub fn verify(
        &mut self,
        license_key: &str,
        machine_code: Option<&HardwareCode>,
    ) -> VerifyResult {
        // 1. 解码激活码
        let signed: SignedLicense =
            decode(license_key).map_err(|e| VerifyError::BadLicense(e.to_string()))?;

        // 2. 按 kid 选择公钥验签
        let public = self
            .keys
            .get(&signed.license.kid)
            .ok_or(VerifyError::UnknownKid)?;
        signed
            .verify_signature(public)
            .map_err(|_| VerifyError::BadSignature)?;

        // 3. 时间校验
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .map_err(|_| VerifyError::StateCorrupt("system time".into()))?;
        if signed.license.iat > now + 300 {
            return Err(VerifyError::NotYetValid);
        }
        if signed.license.exp != 0 && signed.license.exp < now {
            return Err(VerifyError::Expired);
        }

        // 4. 防回滚：当前时间不能早于状态文件中的最近验证时间（容差 7 天）
        self.state.check_rollback(now)?;

        // 5. 硬件码匹配
        let expected = signed
            .hardware_code()
            .map_err(|_| VerifyError::BadHardwareCode)?;
        let current = match machine_code {
            Some(fp) => fp.clone(),
            None => {
                let raw = RawHardwareCode::collect()
                    .map_err(|e| VerifyError::CollectFailed(e.to_string()))?;
                HardwareCode::from_raw(&raw)
            }
        };
        if fuzzy_match(&current, &expected, self.threshold) == HardwareMatch::Mismatch {
            return Err(VerifyError::MachineMismatch);
        }

        // 6. 重放防护：nonce 不能重复
        self.replay.check_and_record(&signed.license.nonce)?;

        // 7. 更新状态文件（计数器 + 时间戳）
        self.state.advance(now)?;

        Ok(signed)
    }
}

/// 生成当前机器的机器码字符串（用户提交给管理员）。
pub fn generate_machine_code() -> Result<String, VerifyError> {
    let raw = RawHardwareCode::collect().map_err(|e| VerifyError::CollectFailed(e.to_string()))?;
    Ok(raw.machine_code())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lic_crypto::Keypair;
    use lic_hwinfo::HardwareCode;
    use lic_license::{encode, LicenseBuilder};
    use std::path::PathBuf;

    fn temp_dir() -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("lic_test_{}", rand::random::<u32>()));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn make_license(kp: &Keypair, hw: &HardwareCode, exp: u64) -> String {
        let signed = LicenseBuilder::new("key_001", "software_a", hw)
            .exp(exp)
            .sign(&kp.secret);
        encode(&signed).unwrap()
    }

    fn hw(board: &str, disk: &str) -> HardwareCode {
        HardwareCode {
            board: Some(board.into()),
            disk: Some(disk.into()),
        }
    }

    #[test]
    fn valid_license_passes() {
        let dir = temp_dir();
        let kp = Keypair::generate();
        let mut keys = PublicKeyRegistry::new();
        keys.add("key_001", kp.public.clone());

        let code = hw("b", "d");
        let key = make_license(&kp, &code, 0);

        let mut v = Verifier::new(&dir, keys).unwrap();
        let result = v.verify(&key, Some(&code));
        assert!(result.is_ok(), "{:?}", result.err());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn disk_upgrade_still_matches() {
        // 磁盘变更（升级）应仍通过：主板不变
        let dir = temp_dir();
        let kp = Keypair::generate();
        let mut keys = PublicKeyRegistry::new();
        keys.add("key_001", kp.public.clone());

        let expected = hw("b", "d");
        let key = make_license(&kp, &expected, 0);

        let current = hw("b", "d2"); // 磁盘变更
        let mut v = Verifier::new(&dir, keys).unwrap();
        let result = v.verify(&key, Some(&current));
        assert!(result.is_ok(), "{:?}", result.err());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn wrong_machine_fails() {
        // 主板变更应失败
        let dir = temp_dir();
        let kp = Keypair::generate();
        let mut keys = PublicKeyRegistry::new();
        keys.add("key_001", kp.public.clone());

        let expected = hw("b", "d");
        let key = make_license(&kp, &expected, 0);

        let current = hw("Y", "d"); // 主板变更

        let mut v = Verifier::new(&dir, keys).unwrap();
        let result = v.verify(&key, Some(&current));
        assert_eq!(result.unwrap_err(), VerifyError::MachineMismatch);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn replay_detected() {
        let dir = temp_dir();
        let kp = Keypair::generate();
        let mut keys = PublicKeyRegistry::new();
        keys.add("key_001", kp.public.clone());

        let code = hw("b", "d");
        let key = make_license(&kp, &code, 0);

        let mut v = Verifier::new(&dir, keys).unwrap();
        assert!(v.verify(&key, Some(&code)).is_ok());
        // 同一 nonce 二次验证应被拒绝
        let result = v.verify(&key, Some(&code));
        assert_eq!(result.unwrap_err(), VerifyError::ReplayDetected);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn expired_fails() {
        let dir = temp_dir();
        let kp = Keypair::generate();
        let mut keys = PublicKeyRegistry::new();
        keys.add("key_001", kp.public.clone());

        let code = hw("b", "d");
        let key = make_license(&kp, &code, 1); // 1970 过期

        let mut v = Verifier::new(&dir, keys).unwrap();
        let result = v.verify(&key, Some(&code));
        assert_eq!(result.unwrap_err(), VerifyError::Expired);
        std::fs::remove_dir_all(&dir).ok();
    }
}
