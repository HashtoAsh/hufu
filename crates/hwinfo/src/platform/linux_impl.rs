//! Linux 平台硬件码采集（零外部依赖，fail-closed）。
//!
//! - 主板维度：优先 `/sys/class/dmi/id/board_serial` → `/sys/class/dmi/id/product_uuid`
//!   → `dmidecode -s baseboard-serial-number` / `system-uuid` → `/etc/machine-id`；
//!   若全部不可用或为 OEM 占位串，则按 fail-closed 返回错误拒绝激活。
//! - 磁盘维度：扫描 `/sys/block/` 下固定物理块设备的 `device/serial` / `serial`，
//!   回退 `lsblk -dn -o TYPE,RM,SERIAL`。

use crate::platform::{build_hardware_code, clean};
use crate::{HwError, RawHardwareCode};
use std::fs;
use std::path::Path;
use std::process::Command;

/// 采集 Linux 机器硬件码（fail-closed）。
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn collect() -> Result<RawHardwareCode, HwError> {
    let board = collect_board().ok_or_else(|| {
        HwError::Collect(
            "unable to determine Linux board/system identity; activation refused (fail-closed)"
                .into(),
        )
    })?;
    let disk = collect_disk();
    build_hardware_code(Some(board), disk)
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn collect_board() -> Option<String> {
    for path in [
        "/sys/class/dmi/id/board_serial",
        "/sys/class/dmi/id/product_uuid",
    ] {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Some(v) = clean(&raw) {
                return Some(v);
            }
        }
    }

    for arg in ["baseboard-serial-number", "system-uuid"] {
        if let Some(out) = run_cmd("dmidecode", &["-s", arg]) {
            if let Some(v) = clean(&out) {
                return Some(v);
            }
        }
    }

    for path in ["/etc/machine-id", "/var/lib/dbus/machine-id"] {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Some(v) = clean(&raw) {
                return Some(v);
            }
        }
    }

    None
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn collect_disk() -> Option<String> {
    if let Some(serial) = collect_disk_from_sys_block(Path::new("/sys/block")) {
        return Some(serial);
    }
    if let Some(out) = run_cmd("lsblk", &["-dn", "-o", "TYPE,RM,SERIAL"]) {
        if let Some(serial) = parse_lsblk_output(&out) {
            return Some(serial);
        }
    }
    None
}

/// 扫描 `/sys/block` 目录（按设备名排序，跳过虚拟设备与可移动介质）。
pub(crate) fn collect_disk_from_sys_block(sys_block: &Path) -> Option<String> {
    let entries = fs::read_dir(sys_block).ok()?;
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| !is_virtual_block_device(name))
        .collect();
    names.sort();

    for name in names {
        let dev_dir = sys_block.join(&name);
        if let Ok(rem) = fs::read_to_string(dev_dir.join("removable")) {
            if rem.trim() == "1" {
                continue;
            }
        }
        for rel in ["device/serial", "serial"] {
            if let Ok(raw) = fs::read_to_string(dev_dir.join(rel)) {
                if let Some(v) = clean(&raw) {
                    return Some(v);
                }
            }
        }
    }
    None
}

fn is_virtual_block_device(name: &str) -> bool {
    const PREFIXES: &[&str] = &["loop", "ram", "zram", "dm-", "sr", "md", "fd"];
    PREFIXES.iter().any(|p| name.starts_with(p))
}

/// 解析 `lsblk -dn -o TYPE,RM,SERIAL` 输出，提取首块非可移动物理磁盘序列号。
pub(crate) fn parse_lsblk_output(output: &str) -> Option<String> {
    let mut fallback = None;
    for line in output.lines() {
        let mut parts = line.split_whitespace();
        let Some(dev_type) = parts.next() else {
            continue;
        };
        if !dev_type.eq_ignore_ascii_case("disk") {
            continue;
        }
        let Some(rm) = parts.next() else {
            continue;
        };
        let rest: String = parts.collect::<Vec<_>>().join(" ");
        let Some(serial) = clean(&rest) else {
            continue;
        };
        if rm == "0" {
            return Some(serial);
        }
        if fallback.is_none() {
            fallback = Some(serial);
        }
    }
    fallback
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn run_cmd(bin: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(bin).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_lsblk_prefers_non_removable_disk() {
        let sample = "\
rom  1
disk 1 USB_THUMB_9999
disk 0 S4EVNX0N123456A
part 0
";
        assert_eq!(
            parse_lsblk_output(sample).as_deref(),
            Some("S4EVNX0N123456A")
        );
    }

    #[test]
    fn sys_block_skips_virtual_and_removable() {
        let mut tmp = std::env::temp_dir();
        tmp.push(format!("lic_sys_block_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);

        // loop0 (虚拟设备，应跳过)
        fs::create_dir_all(tmp.join("loop0")).unwrap();
        fs::write(tmp.join("loop0/serial"), "LOOP_SERIAL").unwrap();

        // sda (removable=1，应跳过)
        fs::create_dir_all(tmp.join("sda/device")).unwrap();
        fs::write(tmp.join("sda/removable"), "1\n").unwrap();
        fs::write(tmp.join("sda/device/serial"), "USB_SERIAL").unwrap();

        // nvme0n1 (固定盘，应选中)
        fs::create_dir_all(tmp.join("nvme0n1/device")).unwrap();
        fs::write(tmp.join("nvme0n1/removable"), "0\n").unwrap();
        fs::write(tmp.join("nvme0n1/device/serial"), "  nvme-sn-001 \n").unwrap();

        let disk = collect_disk_from_sys_block(&tmp);
        assert_eq!(disk.as_deref(), Some("NVME-SN-001"));

        let _ = fs::remove_dir_all(&tmp);
    }
}
