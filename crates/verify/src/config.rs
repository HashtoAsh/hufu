//! 配置管理：集中化所有配置项，支持环境变量加载和验证。

use std::collections::HashMap;
use std::path::PathBuf;

/// 配置错误类型
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("invalid key format for '{0}': must be 64 hex characters")]
    InvalidKeyFormat(String),

    #[error("invalid key length for '{0}': expected 32 bytes, got {1}")]
    InvalidKeyLength(String, usize),

    #[error("invalid value for '{0}': {1}")]
    InvalidValue(String, String),

    #[error("state directory not accessible: {0}")]
    StateDirNotAccessible(PathBuf),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// 运维时钟容差上限（30 天），防止通过异常大环境变量（如 u64::MAX）实质关闭防回滚或 NotYetValid 校验。
const MAX_CLOCK_TOLERANCE_SECS: u64 = 30 * 24 * 3600;

/// 许可证验证配置
#[derive(Debug, Clone)]
pub struct LicenseConfig {
    /// 公钥注册表：kid -> hex64
    pub public_keys: HashMap<String, String>,
    /// 状态文件目录
    pub state_dir: PathBuf,
    /// 签发时间容差（秒）
    pub iat_skew_secs: u64,
    /// 回拨容差（秒）
    pub rollback_tolerance_secs: u64,
    /// 期望的产品标识（None = 不校验 app 字段）
    pub app_id: Option<String>,
}

impl Default for LicenseConfig {
    fn default() -> Self {
        Self {
            public_keys: HashMap::new(),
            state_dir: default_state_dir(),
            iat_skew_secs: 300,
            rollback_tolerance_secs: 7 * 24 * 3600,
            app_id: None,
        }
    }
}

impl LicenseConfig {
    /// 安全配置：**生产 / FFI 的唯一推荐入口**。
    ///
    /// 安全边界（可信公钥、期望产品标识）**只**来自编译期内嵌：
    /// - `LIC_EMBED_PUBLIC_KEYS`（`kid=hex64;kid2=hex64`）
    /// - `LIC_EMBED_APP_ID`（产品标识）
    ///
    /// 运行时环境变量 `LIC_VERIFY_KEYS` / `LIC_VERIFY_APP_ID` 在此入口**一律忽略**。
    /// 原因：它们可被本机任意用户注入；一旦生效，攻击者用同名 kid 注入自己的公钥
    /// 即可自签激活码，编译期内嵌的信任根会被完全架空。
    ///
    /// 运维项（状态目录、时间容差）不构成安全边界，仍从环境变量读取。
    pub fn from_embedded_only() -> Result<Self, ConfigError> {
        let mut config = Self::default();
        Self::load_embedded(&mut config)?;
        Self::load_operational(&mut config);
        Self::ensure_usable(config)
    }

    /// 开发便利入口：与 [`Self::from_embedded_only`] 等价，**仅 debug 构建**额外允许
    /// 运行时环境变量覆盖公钥与产品标识。release 下两者行为完全一致。
    pub fn from_env() -> Result<Self, ConfigError> {
        let mut config = Self::default();
        Self::load_embedded(&mut config)?;

        // 仅 debug：运行时覆盖（开发便利）。release 下此段被编译剔除。
        #[cfg(debug_assertions)]
        {
            if let Ok(raw) = std::env::var("LIC_VERIFY_KEYS") {
                config.public_keys = Self::parse_keys(&raw)?;
            }
            if let Ok(app) = std::env::var("LIC_VERIFY_APP_ID") {
                let app = app.trim().to_string();
                if !app.is_empty() {
                    config.app_id = Some(app);
                }
            }
        }

        Self::load_operational(&mut config);
        Self::ensure_usable(config)
    }

    /// 编译期内嵌来源（安全边界）。release 下这是可信根的唯一来源。
    fn load_embedded(config: &mut Self) -> Result<(), ConfigError> {
        if let Some(embed) = option_env!("LIC_EMBED_PUBLIC_KEYS") {
            for (kid, hex) in Self::parse_keys(embed)? {
                config.public_keys.entry(kid).or_insert(hex);
            }
        }
        if let Some(app) = option_env!("LIC_EMBED_APP_ID") {
            let app = app.trim().to_string();
            if !app.is_empty() {
                config.app_id = Some(app);
            }
        }
        Ok(())
    }

    /// 运维项：不构成安全边界，允许运行时设置（容差封顶至 30 天）。
    fn load_operational(config: &mut Self) {
        if let Ok(dir) = std::env::var("LIC_VERIFY_STATE_DIR") {
            config.state_dir = PathBuf::from(dir);
        }
        if let Ok(val) = std::env::var("LIC_VERIFY_IAT_SKEW_SECS") {
            if let Ok(secs) = val.trim().parse::<u64>() {
                config.iat_skew_secs = secs.min(MAX_CLOCK_TOLERANCE_SECS);
            }
        }
        if let Ok(val) = std::env::var("LIC_VERIFY_ROLLBACK_TOLERANCE_SECS") {
            if let Ok(secs) = val.trim().parse::<u64>() {
                if secs > 0 {
                    config.rollback_tolerance_secs = secs.min(MAX_CLOCK_TOLERANCE_SECS);
                }
            }
        }
    }

    /// 至少需要一个公钥，否则明确报错（而非延迟到验签时才 `UnknownKid`）。
    fn ensure_usable(config: Self) -> Result<Self, ConfigError> {
        if config.public_keys.is_empty() {
            return Err(ConfigError::InvalidValue(
                "LIC_EMBED_PUBLIC_KEYS".into(),
                "未配置验签公钥：构建时必须设置 LIC_EMBED_PUBLIC_KEYS（格式 kid=hex64）".into(),
            ));
        }
        config.validate()?;
        Ok(config)
    }

    /// 验证配置有效性
    pub fn validate(&self) -> Result<(), ConfigError> {
        // 验证公钥格式（64 hex chars = 32 bytes）
        for (kid, hex) in &self.public_keys {
            if hex.len() != 64 {
                return Err(ConfigError::InvalidKeyFormat(kid.clone()));
            }
            let bytes = hex::decode(hex).map_err(|_| ConfigError::InvalidKeyFormat(kid.clone()))?;
            if bytes.len() != 32 {
                return Err(ConfigError::InvalidKeyLength(kid.clone(), bytes.len()));
            }
        }

        // 验证目录可访问（尝试创建）
        if !self.state_dir.exists() {
            std::fs::create_dir_all(&self.state_dir)?;
        }

        Ok(())
    }

    /// 解析公钥字符串（格式：kid=hex64;kid2=hex64）
    fn parse_keys(raw: &str) -> Result<HashMap<String, String>, ConfigError> {
        let mut keys = HashMap::new();
        for pair in raw.split(';') {
            let pair = pair.trim();
            if pair.is_empty() {
                continue;
            }
            let (kid, hex) = pair.split_once('=').ok_or_else(|| {
                ConfigError::InvalidValue(
                    "LIC_VERIFY_KEYS".to_string(),
                    format!("invalid key pair: {pair}"),
                )
            })?;
            let kid = kid.trim().to_string();
            let hex = hex.trim().to_string();
            if kid.is_empty() {
                return Err(ConfigError::InvalidValue(
                    "LIC_VERIFY_KEYS".to_string(),
                    format!("empty kid in key pair: {pair}"),
                ));
            }
            keys.insert(kid, hex);
        }
        Ok(keys)
    }
}

/// 默认状态目录（平台相关）
fn default_state_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(p) = std::env::var("PROGRAMDATA") {
            return PathBuf::from(p).join("license_verify");
        }
        PathBuf::from("C:\\ProgramData\\license_verify")
    }
    #[cfg(not(windows))]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".local/share/license_verify");
        }
        PathBuf::from("/var/lib/license_verify")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// 保护修改进程级环境变量的测试，避免并行执行互相干扰。
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    /// RAII 环境变量守卫：确保测试断言 panic 时仍清理测试环境变量。
    struct EnvGuard(&'static [&'static str]);

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            for k in self.0 {
                std::env::remove_var(k);
            }
        }
    }

    #[test]
    fn default_config_is_valid() {
        let config = LicenseConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn parse_keys_valid() {
        let raw = "key1=aabbccdd11223344aabbccdd11223344aabbccdd11223344aabbccdd11223344;key2=1122334455667788990011223344556677889900112233445566778899001122";
        let keys = LicenseConfig::parse_keys(raw).unwrap();
        assert_eq!(keys.len(), 2);
        assert!(keys.contains_key("key1"));
        assert!(keys.contains_key("key2"));
    }

    #[test]
    fn parse_keys_empty() {
        let keys = LicenseConfig::parse_keys("").unwrap();
        assert!(keys.is_empty());
    }

    #[test]
    fn parse_keys_invalid_format() {
        let raw = "invalid_key_no_equals";
        assert!(LicenseConfig::parse_keys(raw).is_err());
        let empty_kid = "=aabbccdd11223344aabbccdd11223344aabbccdd11223344aabbccdd11223344";
        assert!(LicenseConfig::parse_keys(empty_kid).is_err());
    }

    /// 安全回归（防 D-01/R-01 复发）：安全边界入口必须忽略运行时环境变量。
    ///
    /// 若将来有人把 `LIC_VERIFY_KEYS` / `LIC_VERIFY_APP_ID` 接回
    /// `from_embedded_only()`，攻击者就能用同名 kid 注入自己的公钥自签激活码，
    /// 本测试会失败。
    #[test]
    fn embedded_only_ignores_runtime_env() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _env = EnvGuard(&["LIC_VERIFY_KEYS", "LIC_VERIFY_APP_ID"]);
        let attacker_hex = "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";
        std::env::set_var(
            "LIC_VERIFY_KEYS",
            format!("key_001={attacker_hex};attacker_only_kid={attacker_hex}"),
        );
        std::env::set_var("LIC_VERIFY_APP_ID", "attacker_product");

        let result = LicenseConfig::from_embedded_only();
        match option_env!("LIC_EMBED_PUBLIC_KEYS") {
            None | Some("") => {
                assert!(
                    result.is_err(),
                    "未内嵌公钥时 from_embedded_only 必须拒绝运行时 LIC_VERIFY_KEYS"
                );
            }
            Some(_) => {
                let cfg = result.expect("编译期已内嵌有效公钥");
                assert!(
                    !cfg.public_keys.contains_key("attacker_only_kid"),
                    "from_embedded_only 不得合并运行时 LIC_VERIFY_KEYS"
                );
                assert_ne!(
                    cfg.public_keys.get("key_001").map(String::as_str),
                    Some(attacker_hex),
                    "from_embedded_only 不得被运行时同名 kid 覆盖"
                );
                assert_ne!(
                    cfg.app_id.as_deref(),
                    Some("attacker_product"),
                    "from_embedded_only 不得接受运行时 LIC_VERIFY_APP_ID"
                );
            }
        }
    }

    /// 安全回归：运维项（状态目录、容差）不受影响，仍可运行时配置，且超大容差被封顶。
    #[test]
    fn operational_env_still_honoured() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _env = EnvGuard(&[
            "LIC_VERIFY_STATE_DIR",
            "LIC_VERIFY_IAT_SKEW_SECS",
            "LIC_VERIFY_ROLLBACK_TOLERANCE_SECS",
        ]);
        let mut ops_dir = std::env::temp_dir();
        ops_dir.push("lic_ops_test");
        std::env::set_var("LIC_VERIFY_STATE_DIR", &ops_dir);
        std::env::set_var("LIC_VERIFY_IAT_SKEW_SECS", "600");
        std::env::set_var("LIC_VERIFY_ROLLBACK_TOLERANCE_SECS", "1200");
        let mut config = LicenseConfig::default();
        LicenseConfig::load_operational(&mut config);
        assert_eq!(config.state_dir, ops_dir);
        assert_eq!(config.iat_skew_secs, 600);
        assert_eq!(config.rollback_tolerance_secs, 1200);

        std::env::set_var("LIC_VERIFY_IAT_SKEW_SECS", u64::MAX.to_string());
        std::env::set_var("LIC_VERIFY_ROLLBACK_TOLERANCE_SECS", u64::MAX.to_string());
        let mut capped = LicenseConfig::default();
        LicenseConfig::load_operational(&mut capped);
        assert_eq!(capped.iat_skew_secs, MAX_CLOCK_TOLERANCE_SECS);
        assert_eq!(capped.rollback_tolerance_secs, MAX_CLOCK_TOLERANCE_SECS);
    }
}
