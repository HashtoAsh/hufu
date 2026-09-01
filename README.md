# 单机软件激活码验证系统

一套**离线、零依赖、跨语言**的激活码验证系统，为本地单机软件提供「一机一码」授权，防止软件被随意复制。

- **验证库**：单一 `.dll/.so/.dylib`（C ABI），零外部依赖，供 C#/Python/Go/Node.js/Java/Delphi/Rust 等任意语言调用
- **生成器**：Tauri 桌面应用，管理员签发激活码（密钥管理 / 签发 / 验证测试）
- **母端 CLI**：集中式签发正式工具，支持口令保护、重复签发拦截、审计日志
- **安全**：Ed25519 签名 + AES-256-GCM + Argon2id（OWASP 参数），防伪造 / 防篡改 / 防重放 / 防回滚

## 目录结构

```
├── crates/            # 核心库（workspace 成员）
│   ├── crypto/        #   Ed25519 / AES-256-GCM / Argon2id
│   ├── hwinfo/        #   硬件码采集（主板+磁盘）
│   ├── license/       #   激活码载荷与编解码
│   ├── verify/        #   验证引擎（验签/防回滚/重放）
│   ├── ffi/           #   C ABI 导出（license_verify.dll）
│   ├── generator-core #   密钥存储与签发
│   └── e2e-tests/     #   端到端集成测试
├── apps/
│   ├── generator/     # Tauri 生成器桌面应用
│   └── master/        # 母端集中签发 CLI（license-master.exe）
├── examples/          # 多语言调用示例（C#/Python/Go/Node/Java/Delphi/Rust）
├── docs/              # 全部文档（需求/技术/API/集成/母端/审计/进度）
└── dist-release/      # 发布产物（二进制 + 文档 + 示例 + 校验和）
```

## 构建与测试

需要 Rust 工具链（stable，MSVC 目标）：

```bash
# 全部测试
cargo test -p lic-verify -p lic-e2e-tests -p license-master

# Release 产物
cargo build --release -p lic-ffi -p license-master -p license-generator
```

> **注意**：生产构建验证库时必须设置 `LIC_STATE_SEED`（64 位 hex 随机值，状态密钥派生种子），未设置则回退内置默认值。种子一旦确定需保持稳定。

## 使用入口

| 文档 | 用途 |
|------|------|
| [docs/使用说明.md](docs/使用说明.md) | 生成器 GUI 操作（管理员/最终用户） |
| [docs/母端使用说明.md](docs/母端使用说明.md) | 母端 CLI 操作（集中签发管理员） |
| [docs/母端调用规范.md](docs/母端调用规范.md) | 母端程序集成规范 |
| [docs/api.md](docs/api.md) | C ABI + Rust API 参考 |
| [docs/integration.md](docs/integration.md) | 分语言接入指南 |
| [docs/开发进度.md](docs/开发进度.md) | 项目进度与验证记录 |

## 安全说明

- 私钥仅存母端（Argon2id 加密 `.lickey` 文件），客户端只配置公钥
- 构建种子 `.cargo/lic-state-seed.txt` 与 `.lickey` 私钥文件已被 `.gitignore` 排除，**严禁入库**
- 状态文件密钥由「设备身份 + 构建种子」派生，每台机器不同

## License

MIT（见 [LICENSE](LICENSE)）
