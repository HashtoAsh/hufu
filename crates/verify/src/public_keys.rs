//! 公钥注册表：编译期内嵌 + 运行时多 kid 共存（密钥轮换）。

use crate::config::{ConfigError, LicenseConfig};
use lic_crypto::PublicKey;
use std::collections::HashMap;

/// 公钥注册表，按 kid 查找。
#[derive(Debug, Default, Clone)]
pub struct PublicKeyRegistry {
    keys: HashMap<String, PublicKey>,
}

impl PublicKeyRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// 从配置加载公钥（推荐方式）。
    pub fn from_config(config: &LicenseConfig) -> Result<Self, ConfigError> {
        let mut reg = Self::new();
        for (kid, hex) in &config.public_keys {
            let bytes = hex::decode(hex)
                .map_err(|_| ConfigError::InvalidKeyFormat(kid.clone()))?;
            if bytes.len() != 32 {
                return Err(ConfigError::InvalidKeyLength(kid.clone(), bytes.len()));
            }
            reg.add_bytes(kid, &bytes)
                .map_err(|e| ConfigError::InvalidKeyFormat(format!("{kid}: {e}")))?;
        }
        Ok(reg)
    }

    /// 注册一个公钥。
    pub fn add(&mut self, kid: impl Into<String>, key: PublicKey) {
        self.keys.insert(kid.into(), key);
    }

    /// 按 kid 查找公钥。
    pub fn get(&self, kid: &str) -> Option<&PublicKey> {
        self.keys.get(kid)
    }

    /// 从 32 字节公钥注册。
    pub fn add_bytes(&mut self, kid: impl Into<String>, bytes: &[u8]) -> Result<(), String> {
        let key = PublicKey::from_bytes(bytes).map_err(|e| e.to_string())?;
        self.add(kid, key);
        Ok(())
    }

    /// 是否无公钥。
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// 所有已注册 kid。
    pub fn kids(&self) -> Vec<&str> {
        self.keys.keys().map(|s| s.as_str()).collect()
    }
}
