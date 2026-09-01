//! 激活码载荷与编解码。
//!
//! 载荷字段：ver, kid, mid, app, iat, exp, nonce, sig
//! 签名覆盖字段（字典序，排除 sig）：app + exp + iat + kid + mid + nonce + ver
//! 最终编码：紧凑 JSON -> Base64 -> 单行字符串

mod codec;
mod payload;

pub use codec::{decode, encode, DecodeError, EncodeError};
pub use payload::{License, LicenseBuilder, SignedLicense};

pub use lic_hwinfo::HardwareCode;

/// 载荷版本号。
pub const PAYLOAD_VERSION: &str = "1.1";
