//! 母端集中式签发 CLI。
//!
//! 口令一律经环境变量 `MASTER_KEY_PASS` 提供（不在命令行明文传入，防进程列表/历史泄露）。
//!
//! 用法示例：
//!   license-master init  --kid key_001 --dir ./keys
//!   license-master issue --app software_a --mid board:disk --never
//!   license-master issue --app software_a --mid board:disk --days 365 --force   # 重发
//!   license-master verify --license <code> --mid board:disk
//!   license-master audit

use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};
use license_master::{MasterConfig, MasterError, MasterService};
use zeroize::Zeroizing;

const DEFAULT_DIR: &str = "./keys";
const DEFAULT_KID: &str = "key_001";
const PASS_ENV: &str = "MASTER_KEY_PASS";

#[derive(Parser)]
#[command(name = "license-master", version, about = "激活码集中签发母端")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// 初始化密钥对并加密保存（一次性）
    Init {
        /// 密钥标识
        #[arg(long, default_value = DEFAULT_KID)]
        kid: String,
        /// 私钥目录
        #[arg(long, default_value = DEFAULT_DIR)]
        dir: PathBuf,
    },
    /// 签发激活码
    Issue {
        /// 应用标识
        #[arg(long)]
        app: String,
        /// 客户端机器码（紧凑格式 board_hash:disk_hash）
        #[arg(long)]
        mid: String,
        /// 过期时间（Unix 秒）
        #[arg(long)]
        exp: Option<u64>,
        /// 永不过期
        #[arg(long)]
        never: bool,
        /// 自今天起 N 天后过期
        #[arg(long)]
        days: Option<u64>,
        /// 跳过「同 kid+app+机器码」重复签发拦截（重发场景，需人工确认）
        #[arg(long)]
        force: bool,
        /// 密钥标识
        #[arg(long, default_value = DEFAULT_KID)]
        kid: String,
        /// 私钥目录
        #[arg(long, default_value = DEFAULT_DIR)]
        dir: PathBuf,
    },
    /// 本地自检验证激活码
    Verify {
        /// 激活码
        #[arg(long)]
        license: String,
        /// 对应的机器码（紧凑格式）
        #[arg(long)]
        mid: String,
        /// 密钥标识
        #[arg(long, default_value = DEFAULT_KID)]
        kid: String,
        /// 私钥目录
        #[arg(long, default_value = DEFAULT_DIR)]
        dir: PathBuf,
    },
    /// 查看签发审计记录
    Audit {
        /// 私钥目录（审计日志位于其中 audit.jsonl）
        #[arg(long, default_value = DEFAULT_DIR)]
        dir: PathBuf,
        /// 密钥标识（用于定位审计文件）
        #[arg(long, default_value = DEFAULT_KID)]
        kid: String,
    },
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("错误: {e}");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<(), MasterError> {
    match cli.cmd {
        Cmd::Init { kid, dir } => {
            let cfg = make_config(&dir, &kid);
            let svc = MasterService::new(cfg);
            let pass = resolve_password()?;
            let pub_hex = svc.init_keys(&pass)?;
            println!(
                "密钥已生成并加密保存: {}",
                dir.join(format!("{kid}.lickey")).display()
            );
            println!("公钥 hex（配置到客户端）: {pub_hex}");
            println!("请立即离线备份私钥文件与口令。");
            Ok(())
        }
        Cmd::Issue {
            app,
            mid,
            exp,
            never,
            days,
            force,
            kid,
            dir,
        } => {
            let exp = resolve_exp(exp, never, days)?;
            let cfg = make_config(&dir, &kid);
            let svc = MasterService::new(cfg);
            let pass = resolve_password()?;
            svc.unlock(&pass)?;
            let issued = svc.issue(&app, &mid, exp, force)?;
            if force {
                println!("[force] 已跳过重复签发拦截（重发确认）。");
            }
            println!(
                "签发成功 (kid={}, app={}, exp={})",
                issued.kid,
                app,
                exp_display(exp)
            );
            println!("激活码: {}", issued.license);
            Ok(())
        }
        Cmd::Verify {
            license,
            mid,
            kid,
            dir,
        } => {
            let cfg = make_config(&dir, &kid);
            let svc = MasterService::new(cfg);
            let pass = resolve_password()?;
            svc.unlock(&pass)?;
            let verified = svc.verify(&license, &mid)?;
            println!("验证通过 ✓ (app={})", verified.license.app);
            Ok(())
        }
        Cmd::Audit { dir, kid } => {
            let cfg = make_config(&dir, &kid);
            let svc = MasterService::new(cfg);
            let recs = svc.audit_records()?;
            if recs.is_empty() {
                println!("暂无签发记录。");
                return Ok(());
            }
            println!("共 {} 条签发记录:", recs.len());
            for r in &recs {
                // 新记录展示激活码指纹；旧记录（v1.1 前）展示遗留全文
                let code = match (&r.license_hash, &r.license) {
                    (Some(h), _) => format!("license_hash={h}"),
                    (None, Some(legacy)) => format!("license={legacy}"),
                    (None, None) => "license=(无)".to_string(),
                };
                println!(
                    "  {} | kid={} | app={} | exp={} | mid={} | {code}",
                    r.ts, r.kid, r.app, r.exp, r.mid_hash
                );
            }
            Ok(())
        }
    }
}

fn make_config(dir: &Path, kid: &str) -> MasterConfig {
    MasterConfig {
        keys_dir: dir.to_path_buf(),
        audit_path: dir.join("audit.jsonl"),
        kid: kid.to_string(),
    }
}

/// 口令来源：仅环境变量 `MASTER_KEY_PASS`（拒绝命令行明文，修复评审 SMELL-08）。
fn resolve_password() -> Result<Zeroizing<String>, MasterError> {
    match std::env::var(PASS_ENV) {
        Ok(p) if !p.is_empty() => Ok(Zeroizing::new(p)),
        _ => Err(MasterError::InvalidInput(
            "未提供口令：请设置环境变量 MASTER_KEY_PASS".into(),
        )),
    }
}

/// 过期策略：--exp / --days / --never 三选一（互斥）；
/// `--exp` 为过去时间或 `--days 0` 会被拒绝（修复评审 FUN-05）。
fn resolve_exp(exp: Option<u64>, never: bool, days: Option<u64>) -> Result<u64, MasterError> {
    let chosen = usize::from(exp.is_some()) + usize::from(days.is_some()) + usize::from(never);
    if chosen > 1 {
        return Err(MasterError::InvalidInput(
            "过期策略冲突：--exp / --days / --never 只能三选一".into(),
        ));
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|n| n.as_secs())
        .unwrap_or(0);
    match (exp, days, never) {
        (Some(e), None, false) => {
            if e != 0 && e < now {
                return Err(MasterError::InvalidInput(format!(
                    "--exp 为过去时间（{e} < 当前 {now}），无法签发已过期激活码"
                )));
            }
            Ok(e)
        }
        (None, Some(d), false) => {
            if d == 0 {
                return Err(MasterError::InvalidInput(
                    "--days 必须大于 0（若需永不过期请使用 --never）".into(),
                ));
            }
            // 溢出保护：天数过大时 checked_add 拒绝（release 下不静默回绕）
            d.checked_mul(86_400)
                .and_then(|secs| now.checked_add(secs))
                .ok_or_else(|| MasterError::InvalidInput("过期天数过大（溢出）".into()))
        }
        (None, None, true) => Ok(0),
        _ => Err(MasterError::InvalidInput(
            "请指定过期策略：--exp <unix秒> / --days <天数> / --never".into(),
        )),
    }
}

fn exp_display(exp: u64) -> String {
    if exp == 0 {
        "永不过期".to_string()
    } else {
        format!("{exp}")
    }
}
