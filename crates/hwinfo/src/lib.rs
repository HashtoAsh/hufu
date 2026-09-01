//! 硬件码采集与归一化。
//!
//! 采集两个维度：主板、磁盘，各自 SHA-256 取前 16 字节，
//! 拼接后整体 SHA-256 得到机器码 `mid`。
//!
//! 设计依据：主板与 CPU 物理绑定（换主板即换 CPU），作为主维度；
//! 磁盘作为辅助维度（允许存储升级）；网卡在离线验证场景下无意义，故不采集。

use sha2::{Digest, Sha256};
use thiserror::Error;

mod hardware;
mod platform;

pub use hardware::{fuzzy_match, HardwareCode, HardwareMatch, DEFAULT_THRESHOLD};

#[derive(Debug, Error)]
pub enum HwError {
    #[error("hardware code collection failed: {0}")]
    Collect(String),
    #[error("hash computation failed")]
    Hash,
}

/// 单维度硬件哈希（SHA-256 前 16 字节，hex 32 字符）。
pub type FieldHash = String;

/// 各维度原始硬件哈希集合（主板、磁盘）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RawHardwareCode {
    pub board: Option<FieldHash>,
    pub disk: Option<FieldHash>,
}

impl RawHardwareCode {
    /// 采集当前机器硬件码。
    pub fn collect() -> Result<Self, HwError> {
        platform::collect()
    }

    /// 将原始值归一化为 16 字节 hex（取 SHA-256 前 16 字节）。
    pub fn normalize_field(raw: &str) -> FieldHash {
        let mut hasher = Sha256::new();
        hasher.update(raw.trim().to_uppercase().as_bytes());
        let digest = hasher.finalize();
        hex::encode(&digest[..16])
    }

    /// 机器码 = SHA-256(board || disk) 的 hex 全文（64 字符）。
    pub fn machine_code(&self) -> String {
        let mut hasher = Sha256::new();
        match &self.board {
            Some(h) => hasher.update(h.as_bytes()),
            None => hasher.update(b"\x00"),
        }
        hasher.update(b"|");
        match &self.disk {
            Some(h) => hasher.update(h.as_bytes()),
            None => hasher.update(b"\x00"),
        }
        hasher.update(b"|");
        let digest = hasher.finalize();
        hex::encode(digest)
    }
}
