//! 防回滚状态：单调计数器 + 最近验证时间高水位线，AES-256-GCM 加密。

use crate::error::VerifyError;
use crate::state_key::{atomic_write, decrypt_state_blob, state_key};
use lic_crypto::encrypt;
use std::fs;
use std::path::Path;

const STATE_FILE: &str = "state.bin";
const MAGIC: &[u8; 8] = b"LICSTV01";
/// 默认回拨容差 7 天
const CLOCK_TOLERANCE_SECS: u64 = 7 * 24 * 3600;

#[derive(Debug, Clone)]
struct StateData {
    counter: u64,
    last_verified: u64,
}

pub struct StateManager {
    data: StateData,
    dir: std::path::PathBuf,
    rollback_tolerance_secs: u64,
}

impl StateManager {
    pub fn open(dir: &Path) -> Result<Self, VerifyError> {
        Self::open_with_tolerance(dir, CLOCK_TOLERANCE_SECS)
    }

    pub fn open_with_tolerance(
        dir: &Path,
        rollback_tolerance_secs: u64,
    ) -> Result<Self, VerifyError> {
        fs::create_dir_all(dir)?;
        let data = Self::read_disk_state(dir)?.unwrap_or(StateData {
            counter: 0,
            last_verified: 0,
        });
        Ok(Self {
            data,
            dir: dir.to_path_buf(),
            rollback_tolerance_secs,
        })
    }

    fn read_disk_state(dir: &Path) -> Result<Option<StateData>, VerifyError> {
        let path = dir.join(STATE_FILE);
        if !path.exists() {
            return Ok(None);
        }
        let blob = fs::read(&path)?;
        let pt = decrypt_state_blob(&blob)
            .map_err(|_| VerifyError::StateCorrupt("state decrypt failed".into()))?;
        Ok(Some(parse_state(&pt)?))
    }

    /// 检查系统时间是否被回拨，并校验磁盘状态文件未被回滚到更小计数器版本。
    pub fn check_rollback(&self, now: u64) -> Result<(), VerifyError> {
        let mut effective_last = self.data.last_verified;
        if let Some(disk) = Self::read_disk_state(&self.dir)? {
            if disk.counter < self.data.counter {
                return Err(VerifyError::StateCorrupt(
                    "state counter rolled back".into(),
                ));
            }
            effective_last = effective_last.max(disk.last_verified);
        }
        if effective_last > now.saturating_add(self.rollback_tolerance_secs) {
            return Err(VerifyError::ClockRolledBack);
        }
        Ok(())
    }

    /// 推进单调计数器并更新最近验证时间高水位线（`max(last_verified, now)`），
    /// 防止攻击者以每次小于容差的步长逐步回拨系统时间绕过过期校验。
    pub fn advance(&mut self, now: u64) -> Result<(), VerifyError> {
        if let Some(disk) = Self::read_disk_state(&self.dir)? {
            if disk.counter < self.data.counter {
                return Err(VerifyError::StateCorrupt(
                    "state counter rolled back".into(),
                ));
            }
            self.data.counter = self.data.counter.max(disk.counter);
            self.data.last_verified = self.data.last_verified.max(disk.last_verified);
        }
        self.data.counter = self.data.counter.saturating_add(1);
        self.data.last_verified = self.data.last_verified.max(now);
        self.persist()
    }

    fn persist(&self) -> Result<(), VerifyError> {
        let mut buf = Vec::with_capacity(24);
        buf.extend_from_slice(MAGIC);
        buf.extend_from_slice(&self.data.counter.to_le_bytes());
        buf.extend_from_slice(&self.data.last_verified.to_le_bytes());
        let blob = encrypt(&state_key(), &buf)
            .map_err(|_| VerifyError::StateCorrupt("state encrypt".into()))?;
        atomic_write(&self.dir, STATE_FILE, &blob)?;
        Ok(())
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
    use crate::state_key::legacy_state_key;
    use lic_crypto::decrypt;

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
    fn stepwise_clock_rollback_blocked() {
        // 安全回归：禁止攻击者每次回拨 < 7 天（如每次回拨 4 天）逐步把高水位线拉回过去
        let mut dir = std::env::temp_dir();
        dir.push(format!("lic_state_step_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let mut sm = StateManager::open(&dir).unwrap();

        let t0 = 1_800_000_000u64;
        sm.advance(t0).unwrap();

        // 第一次小步回拨 4 天（在 7 天容差内，允许通过，但高水位线仍保持 t0）
        let t1 = t0 - 4 * 86_400;
        assert!(sm.check_rollback(t1).is_ok());
        sm.advance(t1).unwrap();

        // 第二次再回拨 4 天（累计较 t0 回拨 8 天 > 7 天容差，必须拦截！）
        let t2 = t0 - 8 * 86_400;
        assert_eq!(
            sm.check_rollback(t2).unwrap_err(),
            VerifyError::ClockRolledBack
        );

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn state_file_counter_rollback_detected() {
        // 安全回归：运行期将磁盘 state.bin 替换为旧快照（更小 counter）必须报 StateCorrupt
        let mut dir = std::env::temp_dir();
        dir.push(format!("lic_state_cnt_{}", rand::random::<u32>()));
        fs::create_dir_all(&dir).unwrap();
        let mut sm = StateManager::open(&dir).unwrap();

        sm.advance(1_800_000_000).unwrap();
        let old_snapshot = fs::read(dir.join(STATE_FILE)).unwrap();

        sm.advance(1_800_000_100).unwrap();
        // 攻击者用旧 state.bin 覆盖当前文件
        fs::write(dir.join(STATE_FILE), &old_snapshot).unwrap();

        assert!(matches!(
            sm.check_rollback(1_800_000_200),
            Err(VerifyError::StateCorrupt(_))
        ));
        assert!(matches!(
            sm.advance(1_800_000_200),
            Err(VerifyError::StateCorrupt(_))
        ));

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
