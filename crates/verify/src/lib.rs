//! 验证引擎：验签 + 硬件码模糊匹配（fail-closed）+ 时间校验 + 防回滚。
//!
//! # 安全模型（重要）
//!
//! **凡是安全边界，一律编译期内嵌；运行时环境变量绝不参与信任判定。**
//!
//! | 类别 | 变量 | 来源 | 说明 |
//! |---|---|---|---|
//! | 安全边界 | `LIC_EMBED_PUBLIC_KEYS` | **编译期**（`option_env!`） | 可信公钥 |
//! | 安全边界 | `LIC_EMBED_APP_ID` | **编译期**（`option_env!`） | 期望产品标识 |
//! | 安全边界 | `LIC_STATE_SEED` | **编译期**（`option_env!`） | 状态密钥派生种子 |
//! | 运维项 | `LIC_VERIFY_STATE_DIR` | 运行时 | 状态目录 |
//! | 运维项 | `LIC_VERIFY_IAT_SKEW_SECS` | 运行时 | 签发时间容差 |
//! | 运维项 | `LIC_VERIFY_ROLLBACK_TOLERANCE_SECS` | 运行时 | 回拨容差 |
//! | 仅 debug | `LIC_VERIFY_KEYS` / `LIC_VERIFY_APP_ID` | 运行时 | 开发便利，release 下被编译剔除 |
//!
//! 为什么必须这样：运行时环境变量可被本机任意用户注入。若公钥可从运行时读取，
//! 攻击者用**同名 kid** 注入自己的公钥，就能自签激活码并让全部校验通过——
//! 编译期内嵌的信任根会被完全架空（曾在实测中复现：内嵌厂商公钥的 DLL，
//! 设一个环境变量后即接受攻击者自签的激活码）。
//!
//! 生产/FFI 必须使用 [`LicenseConfig::from_embedded_only()`]。
//!
//! ## 1. 公钥配置
//!
//! 公钥格式为 `kid=hex64`（kid 为密钥标识，hex64 为 64 个 hex 字符 = 32 字节 Ed25519 公钥）。
//! 来源**只有**编译期内嵌 `LIC_EMBED_PUBLIC_KEYS`，通过 `build.rs` 设置：
//!
//! ```text
//! cargo:rustc-env=LIC_EMBED_PUBLIC_KEYS=key_001=<64位hex>
//! ```
//!
//! ## 2. Release 构建强制项
//!
//! | 环境变量 | 用途 | 缺失后果 |
//! |---|---|---|
//! | `LIC_EMBED_PUBLIC_KEYS` | 内嵌验签公钥 | `from_embedded_only()` 返回 `ConfigError`，激活不可用 |
//! | `LIC_EMBED_APP_ID` | 内嵌产品标识 | 不校验 `app` 字段（跨产品不设防） |
//! | `LIC_STATE_SEED` | 防回滚状态加密种子（64 位 hex） | **编译期 panic** |
//!
//! ## 3. 产品标识与「不可变更」规则
//!
//! `LIC_EMBED_APP_ID`（如 `yreg_warehouse`）内嵌后，验签通过时额外比对载荷的 `app` 字段，
//! 不一致返回 [`VerifyError::WrongApp`]，激活被拒。未设置则不校验。
//! 校验刻意排在验签之后，避免未验签即泄露期望值。
//!
//! > **`app` 标识一经发布，永久不得更改。**
//! > 它被签名覆盖，改了它等于作废该产品**所有已签发**的激活码。
//! > 它是产品显示名的**解耦**标识：产品改中文名/英文名/品牌名时，
//! > **不要**改动这个字符串。
//!
//! ## 4. 状态目录
//!
//! 默认 `%PROGRAMDATA%\license_verify`（Windows）或 `~/.local/share/license_verify`（Unix）。
//! 通过 `LIC_VERIFY_STATE_DIR` 覆盖。不要将其放在用户可写目录。
//!
//! ## 5. 校验语义
//!
//! - `verify`：**幂等校验**，可重复调用（「每次启动验证」场景），不消费 nonce；
//! - `activate`：**一次性激活**，校验通过后将 nonce 写入本地池，同一激活码重复激活返回 `ReplayDetected`。
//!
//! 离线场景下防复制已由机器绑定（mid）承担，nonce 消费仅保留给
//! 「激活一次后由宿主自行记录状态」的集成方式。
//!
//! ## 6. 异步宿主注意
//!
//! `verify` / `activate` 是同步阻塞 API（含文件 IO + 验签），异步宿主须自行
//! `tokio::task::spawn_blocking`。

mod config;
mod error;
mod public_keys;
mod replay;
mod state;
mod state_key;

use lic_hwinfo::{fuzzy_match, HardwareCode, HardwareMatch, RawHardwareCode, DEFAULT_THRESHOLD};
use lic_license::{decode, PAYLOAD_VERSION};
use std::time::{SystemTime, UNIX_EPOCH};

pub use config::{ConfigError, LicenseConfig};
pub use error::{VerifyError, VerifyResult};
pub use lic_license::SignedLicense;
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
    config: LicenseConfig,
}

impl Verifier {
    /// 从配置创建验证器（推荐方式）。
    ///
    /// 空注册表（无公钥）直接返回 ConfigError，而非延迟到验签时以 UnknownKid 出现。
    pub fn from_config(config: LicenseConfig) -> Result<Self, VerifyError> {
        let keys = PublicKeyRegistry::from_config(&config)?;
        if keys.is_empty() {
            return Err(VerifyError::Config("no public keys configured".into()));
        }
        Ok(Self {
            keys,
            replay: ReplayGuard::open(&config.state_dir)?,
            state: StateManager::open_with_tolerance(
                &config.state_dir,
                config.rollback_tolerance_secs,
            )?,
            threshold: DEFAULT_THRESHOLD,
            config,
        })
    }

    /// 创建验证器（向后兼容）。`state_dir` 为状态文件目录（防回滚计数器 + nonce 池）。
    pub fn new(
        state_dir: impl AsRef<std::path::Path>,
        keys: PublicKeyRegistry,
    ) -> Result<Self, VerifyError> {
        Ok(Self {
            keys,
            replay: ReplayGuard::open(state_dir.as_ref())?,
            state: StateManager::open(state_dir.as_ref())?,
            threshold: DEFAULT_THRESHOLD,
            config: LicenseConfig::default(),
        })
    }

    /// 设置模糊匹配阈值。
    pub fn with_threshold(mut self, threshold: f64) -> Self {
        self.threshold = threshold;
        self
    }

    /// 验证激活码（幂等）。
    ///
    /// 解码 → 版本校验 → 验签 → 时间校验 → 防回滚 → 硬件码匹配 → 推进状态。
    /// **不消费 nonce**：同一激活码可重复验证通过，适用于「每次启动验证」。
    ///
    /// `machine_code` 为 None 时，库内部重新采集当前机器硬件码。
    pub fn verify(
        &mut self,
        license_key: &str,
        machine_code: Option<&HardwareCode>,
    ) -> VerifyResult {
        let (signed, now) = self.validate(license_key, machine_code)?;
        self.state.advance(now)?;
        Ok(signed)
    }

    /// 一次性激活：与 `verify` 相同校验，但通过后将 nonce 写入本地池；
    /// 同一激活码重复激活返回 `ReplayDetected`。
    ///
    /// 适用于「激活一次后由宿主自行记录激活状态」的集成方式；
    /// 常规「每次启动验证」请使用 `verify`。
    pub fn activate(
        &mut self,
        license_key: &str,
        machine_code: Option<&HardwareCode>,
    ) -> VerifyResult {
        let (signed, now) = self.validate(license_key, machine_code)?;
        self.replay.check_and_record(&signed.license.nonce)?;
        self.state.advance(now)?;
        Ok(signed)
    }

    /// 公共校验步骤：解码 → 版本 → 验签 → 时间 → 防回滚 → 硬件码匹配。
    fn validate(
        &self,
        license_key: &str,
        machine_code: Option<&HardwareCode>,
    ) -> Result<(SignedLicense, u64), VerifyError> {
        // 1. 解码激活码
        let signed: SignedLicense =
            decode(license_key).map_err(|e| VerifyError::BadLicense(e.to_string()))?;

        // 2. 载荷版本校验：不支持的版本（如 v1.1 旧签名方案）显式拒绝
        if signed.license.ver != PAYLOAD_VERSION {
            return Err(VerifyError::BadLicense(format!(
                "unsupported payload version {} (expected {PAYLOAD_VERSION})",
                signed.license.ver
            )));
        }

        // 3. 按 kid 选择公钥验签
        let public = self
            .keys
            .get(&signed.license.kid)
            .ok_or(VerifyError::UnknownKid)?;
        signed
            .verify_signature(public)
            .map_err(|_| VerifyError::BadSignature)?;

        // 3.5 产品标识校验（必须在验签之后，否则泄露期望值构成 oracle）
        if let Some(ref expected_app) = self.config.app_id {
            if signed.license.app != *expected_app {
                return Err(VerifyError::WrongApp(expected_app.clone()));
            }
        }

        // 4. 时间校验
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .map_err(|_| VerifyError::StateCorrupt("system time".into()))?;
        let iat_skew = self.config.iat_skew_secs;
        if signed.license.iat > now.saturating_add(iat_skew) {
            return Err(VerifyError::NotYetValid);
        }
        if signed.license.exp != 0 && signed.license.exp < now {
            return Err(VerifyError::Expired);
        }

        // 5. 防回滚：当前时间不能早于状态文件中的最近验证时间（容差 7 天）
        self.state.check_rollback(now)?;

        // 6. 硬件码匹配（fail-closed，主板维度必须命中）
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

        Ok((signed, now))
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
    use lic_license::{decode, encode, LicenseBuilder};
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
        keys.add("key_001", kp.public);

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
        keys.add("key_001", kp.public);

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
        keys.add("key_001", kp.public);

        let expected = hw("b", "d");
        let key = make_license(&kp, &expected, 0);

        let current = hw("Y", "d"); // 主板变更

        let mut v = Verifier::new(&dir, keys).unwrap();
        let result = v.verify(&key, Some(&current));
        assert_eq!(result.unwrap_err(), VerifyError::MachineMismatch);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn repeat_verification_is_idempotent() {
        // FUN-01 回归：verify 幂等，同一激活码可重复验证（每次启动验证场景）
        let dir = temp_dir();
        let kp = Keypair::generate();
        let mut keys = PublicKeyRegistry::new();
        keys.add("key_001", kp.public);

        let code = hw("b", "d");
        let key = make_license(&kp, &code, 0);

        let mut v = Verifier::new(&dir, keys).unwrap();
        assert!(v.verify(&key, Some(&code)).is_ok());
        let result = v.verify(&key, Some(&code));
        assert!(result.is_ok(), "重复验证应通过: {:?}", result.err());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn activate_consumes_nonce() {
        // activate 为一次性：二次激活返回 ReplayDetected；verify 仍幂等可用
        let dir = temp_dir();
        let kp = Keypair::generate();
        let mut keys = PublicKeyRegistry::new();
        keys.add("key_001", kp.public);

        let code = hw("b", "d");
        let key = make_license(&kp, &code, 0);

        let mut v = Verifier::new(&dir, keys).unwrap();
        assert!(v.activate(&key, Some(&code)).is_ok());
        let result = v.activate(&key, Some(&code));
        assert_eq!(result.unwrap_err(), VerifyError::ReplayDetected);
        assert!(v.verify(&key, Some(&code)).is_ok());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn unsupported_payload_version_rejected() {
        // SEC-02 回归：不支持的载荷版本在验签前被显式拒绝
        let dir = temp_dir();
        let kp = Keypair::generate();
        let mut keys = PublicKeyRegistry::new();
        keys.add("key_001", kp.public);

        let code = hw("b", "d");
        let key = make_license(&kp, &code, 0);
        let mut signed = decode(&key).unwrap();
        signed.license.ver = "0.9".to_string();
        let tampered = encode(&signed).unwrap();

        let mut v = Verifier::new(&dir, keys).unwrap();
        let err = v.verify(&tampered, Some(&code)).unwrap_err();
        assert!(
            matches!(err, VerifyError::BadLicense(_)),
            "旧版本应显式拒绝: {err:?}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn app_id_none_skips_check() {
        // 未配置 app_id 时不校验（向后兼容）；配置后才拦截
        let dir = temp_dir();
        let kp = Keypair::generate();
        let code = hw("b", "d");
        let key = make_license(&kp, &code, 0);

        let mut config = LicenseConfig::default();
        config
            .public_keys
            .insert("key_001".into(), hex::encode(kp.public.to_bytes()));
        config.state_dir = dir.clone();
        assert!(config.app_id.is_none());

        let mut v = Verifier::from_config(config).unwrap();
        assert!(v.verify(&key, Some(&code)).is_ok());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn wrong_app_rejected() {
        // D-03: app 不匹配应被拒（校验在验签之后）
        let dir = temp_dir();
        let kp = Keypair::generate();
        let code = hw("b", "d");
        let key = make_license(&kp, &code, 0);

        let mut config = LicenseConfig::default();
        config
            .public_keys
            .insert("key_001".into(), hex::encode(kp.public.to_bytes()));
        config.state_dir = dir.clone();
        config.app_id = Some("yreg_warehouse".into());

        let mut v = Verifier::from_config(config).unwrap();
        // license app="software_a" != "yreg_warehouse"
        let result = v.verify(&key, Some(&code));
        assert_eq!(
            result.unwrap_err(),
            VerifyError::WrongApp("yreg_warehouse".into())
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn expired_fails() {
        let dir = temp_dir();
        let kp = Keypair::generate();
        let mut keys = PublicKeyRegistry::new();
        keys.add("key_001", kp.public);

        let code = hw("b", "d");
        let key = make_license(&kp, &code, 1); // 1970 过期

        let mut v = Verifier::new(&dir, keys).unwrap();
        let result = v.verify(&key, Some(&code));
        assert_eq!(result.unwrap_err(), VerifyError::Expired);
        std::fs::remove_dir_all(&dir).ok();
    }
}
