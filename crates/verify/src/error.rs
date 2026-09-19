//! 验证错误类型。

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum VerifyError {
    #[error("license decode failed: {0}")]
    BadLicense(String),
    #[error("unknown key id")]
    UnknownKid,
    #[error("signature invalid")]
    BadSignature,
    #[error("app mismatch: expected {0}")]
    WrongApp(String),
    #[error("license not yet valid")]
    NotYetValid,
    #[error("license expired")]
    Expired,
    #[error("replay detected")]
    ReplayDetected,
    #[error("machine mismatch")]
    MachineMismatch,
    #[error("hardware code malformed")]
    BadHardwareCode,
    #[error("hardware collection failed: {0}")]
    CollectFailed(String),
    #[error("state file corrupt: {0}")]
    StateCorrupt(String),
    #[error("system clock rolled back")]
    ClockRolledBack,
    #[error("state io error: {0}")]
    Io(String),
    #[error("config error: {0}")]
    Config(String),
}

pub type VerifyResult = Result<lic_license::SignedLicense, VerifyError>;

impl From<std::io::Error> for VerifyError {
    fn from(e: std::io::Error) -> Self {
        VerifyError::Io(e.to_string())
    }
}

impl From<crate::config::ConfigError> for VerifyError {
    fn from(e: crate::config::ConfigError) -> Self {
        VerifyError::Config(e.to_string())
    }
}
