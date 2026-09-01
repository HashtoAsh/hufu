//! 加权硬件码模糊匹配。
//!
//! 权重：主板 0.7 + 磁盘 0.3
//! 阈值 ≥ 0.7（主板匹配即通过，允许磁盘升级；主板更换触发新机器判定）。
//!
//! 设计依据：主板与 CPU 物理绑定，换主板即换 CPU，作为主维度；
//! 磁盘可单独升级（存储扩容），作为辅助维度，其变更不影响匹配。

use crate::RawHardwareCode;

/// 各维度权重。
pub const W_BOARD: f64 = 0.7;
pub const W_DISK: f64 = 0.3;

/// 默认匹配阈值。
pub const DEFAULT_THRESHOLD: f64 = 0.7;

/// 硬件码（含各维度哈希），用于激活码中存储与比对。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HardwareCode {
    pub board: Option<String>,
    pub disk: Option<String>,
}

impl HardwareCode {
    /// 从原始硬件码构建。
    pub fn from_raw(raw: &RawHardwareCode) -> Self {
        Self {
            board: raw.board.clone(),
            disk: raw.disk.clone(),
        }
    }

    /// 序列化为紧凑字符串（用于嵌入激活码 mid 字段）。
    pub fn to_compact(&self) -> String {
        fn opt(o: &Option<String>) -> &str {
            o.as_deref().unwrap_or("")
        }
        format!("{}:{}", opt(&self.board), opt(&self.disk))
    }

    /// 从紧凑字符串解析。
    pub fn from_compact(s: &str) -> Option<Self> {
        let parts: Vec<&str> = s.splitn(2, ':').collect();
        if parts.len() != 2 {
            return None;
        }
        let conv = |p: &str| -> Option<String> {
            if p.is_empty() {
                None
            } else {
                Some(p.to_string())
            }
        };
        Some(Self {
            board: conv(parts[0]),
            disk: conv(parts[1]),
        })
    }
}

/// 模糊匹配结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardwareMatch {
    /// 匹配，达到阈值。
    Match,
    /// 不匹配，低于阈值。
    Mismatch,
}

/// 加权比对 `current` 与 `expected`。
///
/// 逐维度比对：命中（相等）得分；若两边都为 None（采集失败），按命中处理（兼容性）。
/// 总分 ≥ `threshold` 视为匹配。
pub fn fuzzy_match(
    current: &HardwareCode,
    expected: &HardwareCode,
    threshold: f64,
) -> HardwareMatch {
    let mut score = 0.0f64;
    score += match_field(&current.board, &expected.board, W_BOARD);
    score += match_field(&current.disk, &expected.disk, W_DISK);

    if score >= threshold {
        HardwareMatch::Match
    } else {
        HardwareMatch::Mismatch
    }
}

fn match_field(a: &Option<String>, b: &Option<String>, weight: f64) -> f64 {
    match (a, b) {
        (Some(x), Some(y)) if x == y => weight,
        (None, None) => weight,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hw(board: &str, disk: &str) -> HardwareCode {
        HardwareCode {
            board: some(board),
            disk: some(disk),
        }
    }

    fn some(s: &str) -> Option<String> {
        if s.is_empty() {
            None
        } else {
            Some(s.to_string())
        }
    }

    #[test]
    fn exact_match() {
        let a = hw("b", "d");
        assert_eq!(fuzzy_match(&a, &a, DEFAULT_THRESHOLD), HardwareMatch::Match);
    }

    #[test]
    fn replace_disk_still_matches() {
        // 磁盘升级：主板不变，匹配通过
        let expected = hw("b", "d");
        let current = hw("b", "d2");
        let score = W_BOARD;
        assert!(score >= DEFAULT_THRESHOLD);
        assert_eq!(
            fuzzy_match(&current, &expected, DEFAULT_THRESHOLD),
            HardwareMatch::Match
        );
    }

    #[test]
    fn replace_board_mismatches() {
        // 主板更换：触发新机器判定
        let expected = hw("b", "d");
        let current = hw("b2", "d");
        let score = W_DISK;
        assert!(score < DEFAULT_THRESHOLD);
        assert_eq!(
            fuzzy_match(&current, &expected, DEFAULT_THRESHOLD),
            HardwareMatch::Mismatch
        );
    }

    #[test]
    fn compact_roundtrip() {
        let h = hw("b", "d");
        let s = h.to_compact();
        let h2 = HardwareCode::from_compact(&s).unwrap();
        assert_eq!(h, h2);
    }
}
