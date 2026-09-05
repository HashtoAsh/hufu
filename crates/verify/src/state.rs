//! 防回滚状态：单调计数器 + 最近验证时间戳，AES-256-GCM 加密。

use crate::error::VerifyError;
use crate::state_key::{legacy_state_key, state_key};
use lic_crypto::{decrypt, encrypt};
use std::fs;
use std::path::Path;

const STATE_FILE: &str = "state.bin";
const MAGIC: &[u8; 8] = b"LICSTV01";
/// 默认回拨容差 7 天；可经环境变量 `LIC_VERIFY_ROLLBACK_TOLERANCE_SECS` 覆盖
/// （修复评审 FUN-05：固定容差对时钟偏差大的机器不友好）。
const CLOCK_TOLERANCE_SECS: u64 = 7 * 24 * 3600;

/// 读取回拨容差（秒）：环境变量优先，非法/缺失回退默认。
fn rollback_tolerance() -> u64 {
    std::env::var("LIC_VERIFY_ROLLBACK_TOLERANCE_SECS")
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .filter(|t| *t > 0)
        .unwrap_or(CLOCK_TOLERANCE_SECS)
}

#[derive(Debug, Clone)]
struct StateData {
    counter: u64,
    last_verified: u64,
}

pub struct StateManager {
    data: StateData,
    dir: std::path::PathBuf,
}

impl StateManager {
    pub fn open(dir: &Path) -> Result<Self, VerifyError> {
        fs::create_dir_all(dir)?;
        let path = dir.join(STATE_FILE);
        let data = if path.exists() {
            let blob = fs::read(&path)?;
            let pt = decrypt_state(&blob)
                .map_err(|_| VerifyError::StateCorrupt("state decrypt failed".into()))?;
            parse_state(&pt)?
        } else {
            StateData {
                counter: 0,
                last_verified: 0,
            }
        };
        Ok(Self {
            data,
            dir: dir.to_path_buf(),
        })
    }

    /// 检查系统时间是否被回拨。
    pub fn check_rollback(&self, now: u64) -> Result<(), VerifyError> {
        let tolerance = rollback_tolerance();
        if self.data.last_verified > now.saturating_add(tolerance) {
            return Err(VerifyError::ClockRolledBack);
        }
        Ok(())
    }

    /// 推进计数器并记录验证时间。
    pub fn advance(&mut self, now: u64) -> Result<(), VerifyError> {
        self.data.counter = self.data.counter.saturating_add(1);
        self.data.last_verified = now;
        self.persist()
    }

    fn persist(&self) -> Result<(), VerifyError> {
        let mut buf = Vec::with_capacity(24);
        buf.extend_from_slice(MAGIC);
        buf.extend_from_slice(&self.data.counter.to_le_bytes());
        buf.extend_from_slice(&self.data.last_verified.to_le_bytes());
        let blob = encrypt(&state_key(), &buf)
            .map_err(|_| VerifyError::StateCorrupt("state encrypt".into()))?;
        fs::write(self.dir.join(STATE_FILE), blob)?;
        Ok(())
    }
}

/// 解密状态数据：优先新密钥，失败回退旧密钥（迁移）。
fn decrypt_state(blob: &[u8]) -> Result<Vec<u8>, lic_crypto::DecryptionError> {
    match decrypt(&state_key(), blob) {
        Ok(pt) => Ok(pt),
        Err(_) => decrypt(&legacy_state_key(), blob),
    }
}

fn parse_state(bytes: &[u8]) -> Result<StateData, VerifyError> {
    if bytes.len() < 24 || &bytes[..8] != MAGIC {
        return Err(VerifyError::StateCorrupt("state magic mismatch".into()));
    }
    let mut c = [0u8; 8];
    let mut l = [0u8; 8];
    c.copy_from_slice(&bytes[8..16]);
    l.copy_from_slice(&bytes[16..24]);
    Ok(StateData {
        counter: u64::from_le_bytes(c),
        last_verified: u64::from_le_bytes(l),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rollback_detected() {
        let mut dir = std::env::temp_dir();
        dir.push(format!("lic_state_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let mut sm = StateManager::open(&dir).unwrap();
        // 模拟已验证时间远大于当前时间（系统时钟被回拨）
        let verified_at = 1_000_000_000u64;
        sm.advance(verified_at).unwrap();
        assert!(sm.check_rollback(verified_at).is_ok());
        assert!(sm
            .check_rollback(verified_at - CLOCK_TOLERANCE_SECS - 1)
            .is_err());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn legacy_key_state_migrates() {
        let mut dir = std::env::temp_dir();
        dir.push(format!("lic_state_mig_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();

        // 用旧版固定密钥写入状态文件（模拟 v1.1 早期版本数据）
        let mut buf = Vec::with_capacity(24);
        buf.extend_from_slice(MAGIC);
        buf.extend_from_slice(&7u64.to_le_bytes());
        buf.extend_from_slice(&1_000_000_000u64.to_le_bytes());
        let blob = encrypt(&legacy_state_key(), &buf).unwrap();
        fs::write(dir.join(STATE_FILE), blob).unwrap();

        // 新代码应能通过旧密钥迁移读取
        let mut sm = StateManager::open(&dir).unwrap();
        assert!(sm.check_rollback(1_000_000_000).is_ok());

        // 重新持久化后应使用新密钥加密
        sm.advance(1_000_000_001).unwrap();
        let blob2 = fs::read(dir.join(STATE_FILE)).unwrap();
        let pt = decrypt(&state_key(), &blob2).unwrap();
        assert_eq!(&pt[..8], MAGIC);

        fs::remove_dir_all(&dir).ok();
    }
}
