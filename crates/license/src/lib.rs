//! 激活码载荷与编解码。
//!
//! 载荷字段：ver, kid, mid, app, iat, exp, nonce, sig
//! 签名输入（v1.2 起）：License 全部字段的**确定性 JSON 序列化**（紧凑、
//! 按结构体声明顺序输出，自定界无歧义，sig 不参与）——修复评审 SEC-02
//! （旧版「字典序无分隔符拼接」存在规范化碰撞风险且字段清单易漂移）。
//! 最终编码：紧凑 JSON -> Base64URL -> 单行字符串

mod codec;
mod payload;

pub use codec::{decode, encode, DecodeError, EncodeError};
pub use payload::{License, LicenseBuilder, SignedLicense};

pub use lic_hwinfo::HardwareCode;

/// 载荷版本号。
///
/// v1.2（2026-09）：签名输入改为确定性 JSON 序列化（SEC-02 修复）。
/// v1.1 及更早：字典序拼接签名方案，已废弃；旧码在验证侧按版本显式拒绝。
pub const PAYLOAD_VERSION: &str = "1.2";
