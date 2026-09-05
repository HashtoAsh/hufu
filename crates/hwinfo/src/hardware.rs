//! 加权硬件码模糊匹配（fail-closed）。
//!
//! 权重：主板 0.7 + 磁盘 0.3
//! 阈值 ≥ 0.7（主板匹配即通过，允许磁盘升级；主板更换触发新机器判定）。
//!
//! 安全规则（fail-closed，修复评审 SEC-01）：
//! - 主板是主维度：任一方缺失（采集失败/占位符）直接判不匹配，
//!   与阈值无关，绝不因「两边都缺失」而放行；
//! - 磁盘双方都缺失计 0 分（不再按命中处理），磁盘缺失不阻断主板匹配。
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

/// 加权比对 `current` 与 `expected`（fail-closed）。
///
/// 主板维度双方必须都存在且相等，否则直接判不匹配（与阈值无关）；
/// 磁盘维度命中得分，双方都缺失计 0 分。总分 ≥ `threshold` 视为匹配。
pub fn fuzzy_match(
    current: &HardwareCode,
    expected: &HardwareCode,
    threshold: f64,
) -> HardwareMatch {
    // fail-closed 主规则：主板缺失或不等 → 立即不匹配，防止采集失败被放行
    match (&current.board, &expected.board) {
        (Some(c), Some(e)) if c == e => {}
        _ => return HardwareMatch::Mismatch,
    }

    let mut score = W_BOARD;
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
    fn missing_board_fails_closed() {
        // SEC-01 回归：主板维度缺失（采集失败）绝不按「两边都缺失即匹配」放行
        let expected = hw("b", "d");
        let current = HardwareCode {
            board: None,
            disk: Some("d".into()),
        };
        assert_eq!(
            fuzzy_match(&current, &expected, DEFAULT_THRESHOLD),
            HardwareMatch::Mismatch
        );

        // 两边主板都缺失同样拒绝，且与阈值无关
        let both_none = HardwareCode {
            board: None,
            disk: None,
        };
        assert_eq!(
            fuzzy_match(&both_none, &both_none, DEFAULT_THRESHOLD),
            HardwareMatch::Mismatch
        );
        assert_eq!(
            fuzzy_match(&both_none, &both_none, 0.0),
            HardwareMatch::Mismatch,
            "fail-closed 与阈值无关"
        );

        // 期望侧主板缺失（签发时未采集到）同样拒绝
        let expected_none_board = HardwareCode {
            board: None,
            disk: Some("d".into()),
        };
        let current = hw("b", "d");
        assert_eq!(
            fuzzy_match(&current, &expected_none_board, DEFAULT_THRESHOLD),
            HardwareMatch::Mismatch
        );
    }

    #[test]
    fn missing_disk_still_matches_with_board() {
        // 磁盘双方都缺失计 0 分，主板命中即达阈值
        let expected = HardwareCode {
            board: Some("b".into()),
            disk: None,
        };
        let current = HardwareCode {
            board: Some("b".into()),
            disk: None,
        };
        assert_eq!(
            fuzzy_match(&current, &expected, DEFAULT_THRESHOLD),
            HardwareMatch::Match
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
