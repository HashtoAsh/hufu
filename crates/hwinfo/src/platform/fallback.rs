//! 非 Windows 平台占位实现（Linux/macOS 后续扩展）。

use crate::platform::build_hardware_code;
use crate::HwError;

pub fn collect() -> Result<crate::RawHardwareCode, HwError> {
    // Linux/macOS 实现待扩展（dmidecode / IOKit）。
    // 当前返回全 None，调用方应回退到 machine-id。
    build_hardware_code(None, None)
}
