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
    /// 从环境变量加载配置
    pub fn from_env() -> Result<Self, ConfigError> {
        let mut config = Self::default();

        // 公钥来源优先级（高 → 低）：
        //   1. LIC_VERIFY_KEYS 环境变量（开发便利，release 下不应依赖）
        //   2. LIC_EMBED_PUBLIC_KEYS 编译期内嵌（release 的唯一可信根）
        // 同名 kid 以先出现的为准（entry().or_insert 不覆盖已有键）。

        // 1. LIC_VERIFY_KEYS（格式：kid=hex64;kid2=hex64）
        if let Ok(raw) = std::env::var("LIC_VERIFY_KEYS") {
            config.public_keys = Self::parse_keys(&raw)?;
        }

        // 2. 编译期内嵌公钥（同格式）——仅补空缺，不覆盖 env 已设置的 kid
        if let Some(embed) = option_env!("LIC_EMBED_PUBLIC_KEYS") {
            let embed_keys = Self::parse_keys(embed)?;
            for (kid, hex) in embed_keys {
                config.public_keys.entry(kid).or_insert(hex);
            }
        }

        // 状态目录：LIC_VERIFY_STATE_DIR
        if let Ok(dir) = std::env::var("LIC_VERIFY_STATE_DIR") {
            config.state_dir = PathBuf::from(dir);
        }

        // 签发时间容差：LIC_VERIFY_IAT_SKEW_SECS
        if let Ok(val) = std::env::var("LIC_VERIFY_IAT_SKEW_SECS") {
            if let Ok(secs) = val.trim().parse::<u64>() {
                config.iat_skew_secs = secs;
            }
        }

        // 回拨容差：LIC_VERIFY_ROLLBACK_TOLERANCE_SECS
        if let Ok(val) = std::env::var("LIC_VERIFY_ROLLBACK_TOLERANCE_SECS") {
            if let Ok(secs) = val.trim().parse::<u64>() {
                if secs > 0 {
                    config.rollback_tolerance_secs = secs;
                }
            }
        }

        Ok(config)
    }

    /// 仅使用编译期内嵌公钥构造配置（不读取 env）。
    ///
    /// 适用于 release 构建：集成方应将此作为唯一可信根，
    /// 避免运行时来源被篡改。公钥为空时返回错误。
    pub fn from_embedded_only() -> Result<Self, ConfigError> {
        let mut config = Self::default();
        if let Some(embed) = option_env!("LIC_EMBED_PUBLIC_KEYS") {
            let embed_keys = Self::parse_keys(embed)?;
            for (kid, hex) in embed_keys {
                config.public_keys.entry(kid).or_insert(hex);
            }
        }
        if config.public_keys.is_empty() {
            return Err(ConfigError::InvalidValue(
                "LIC_EMBED_PUBLIC_KEYS".into(),
                "from_embedded_only requires at least one embedded key".into(),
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
            let bytes = hex::decode(hex)
                .map_err(|_| ConfigError::InvalidKeyFormat(kid.clone()))?;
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
            let (kid, hex) = pair
                .split_once('=')
                .ok_or_else(|| ConfigError::InvalidValue(
                    "LIC_VERIFY_KEYS".to_string(),
                    format!("invalid key pair: {pair}"),
                ))?;
            let kid = kid.trim().to_string();
            let hex = hex.trim().to_string();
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
    }
}
