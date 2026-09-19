# 配置管理分析与改进建议

## 当前配置方式

### 环境变量使用情况

| 环境变量 | 用途 | 默认值 | 位置 |
|---------|------|--------|------|
| `LIC_VERIFY_KEYS` | 公钥注册表（格式：`kid=hex64;kid2=hex64`） | 空 | `crates/ffi/src/globals.rs:35` |
| `LIC_EMBED_PUBLIC_KEYS` | 编译期内嵌公钥（同格式） | 空 | `crates/ffi/src/globals.rs:37` |
| `LIC_VERIFY_STATE_DIR` | 状态文件目录 | 平台默认目录 | `crates/ffi/src/globals.rs:60` |
| `LIC_VERIFY_IAT_SKEW_SECS` | 签发时间容差（秒） | 300 | `crates/verify/src/lib.rs:158` |
| `LIC_VERIFY_ROLLBACK_TOLERANCE_SECS` | 回拨容差（秒） | `CLOCK_TOLERANCE_SECS` | `crates/verify/src/state.rs:17` |
| `PROGRAMDATA` | Windows 程序数据目录 | `C:\ProgramData` | `crates/ffi/src/globals.rs:69` |
| `HOME` | 用户主目录 | `/var/lib/license_verify` | `crates/ffi/src/globals.rs:76` |
| `COMPUTERNAME`/`HOSTNAME`/`USERNAME` | 机器标识 | 系统值 | `crates/verify/src/state_key.rs:101-103` |

### 当前配置流程

```
首次调用 verifier()
  ↓
读取环境变量（进程内只读一次）
  ↓
构建 Verifier 单例
  ↓
后续调用复用
```

## 问题分析

### 1. 配置分散
- 配置分散在多个模块中，没有统一的配置结构
- 每个配置项都需要单独读取和解析
- 缺少配置验证和文档

### 2. 类型不安全
- 环境变量都是字符串，需要手动解析为具体类型
- 解析错误被静默忽略，回退到默认值
- 缺少配置项之间的依赖关系验证

### 3. 可测试性差
- 测试时需要设置环境变量，可能影响其他测试
- 缺少配置注入机制，难以模拟不同配置场景

### 4. 文档不足
- 配置项分散在代码中，缺少统一的配置文档
- 格式要求不明确（如 `LIC_VERIFY_KEYS` 的格式）

## 改进方案

### 方案一：配置文件 + 环境变量覆盖

#### 配置文件结构
```toml
# license_verify.toml
[public_keys]
# 格式：kid = "hex64"
"key-id-1" = "aabbccdd..."
"key-id-2" = "11223344..."

[state]
dir = "/var/lib/license_verify"  # 或使用平台默认

[security]
iat_skew_secs = 300
rollback_tolerance_secs = 60

[logging]
level = "info"  # 可选：debug, info, warn, error
```

#### 配置加载优先级
1. 环境变量（最高优先级）
2. 配置文件
3. 编译期内嵌值
4. 默认值

#### 代码实现示例
```rust
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    #[serde(default)]
    pub public_keys: HashMap<String, String>,
    
    #[serde(default)]
    pub state: StateConfig,
    
    #[serde(default)]
    pub security: SecurityConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct StateConfig {
    #[serde(default = "default_state_dir")]
    pub dir: PathBuf,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SecurityConfig {
    #[serde(default = "default_iat_skew")]
    pub iat_skew_secs: u64,
    
    #[serde(default = "default_rollback_tolerance")]
    pub rollback_tolerance_secs: u64,
}

impl Config {
    pub fn load() -> Result<Self, ConfigError> {
        // 1. 尝试加载配置文件
        let mut config = Self::from_file("license_verify.toml")
            .unwrap_or_default();
        
        // 2. 环境变量覆盖
        config.apply_env_overrides();
        
        // 3. 验证配置
        config.validate()?;
        
        Ok(config)
    }
    
    fn apply_env_overrides(&mut self) {
        if let Ok(keys) = std::env::var("LIC_VERIFY_KEYS") {
            self.public_keys = Self::parse_keys(&keys);
        }
        
        if let Ok(dir) = std::env::var("LIC_VERIFY_STATE_DIR") {
            self.state.dir = PathBuf::from(dir);
        }
        
        // ... 其他环境变量覆盖
    }
}
```

### 方案二：结构化配置（无配置文件）

如果不想引入配置文件，可以使用更结构化的环境变量：

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub public_keys: Vec<PublicKey>,
    
    #[serde(default = "default_state_dir")]
    pub state_dir: PathBuf,
    
    #[serde(default = "default_iat_skew")]
    pub iat_skew_secs: u64,
    
    #[serde(default = "default_rollback_tolerance")]
    pub rollback_tolerance_secs: u64,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let json_str = std::env::var("LIC_VERIFY_CONFIG")
            .unwrap_or_default();
        
        if json_str.is_empty() {
            return Ok(Self::default());
        }
        
        serde_json::from_str(&json_str)
            .map_err(|e| ConfigError::InvalidJson(e))
    }
}
```

环境变量格式：
```bash
export LIC_VERIFY_CONFIG='{
  "public_keys": [
    {"id": "key1", "hex": "aabbccdd..."}
  ],
  "state_dir": "/var/lib/license_verify",
  "iat_skew_secs": 300,
  "rollback_tolerance_secs": 60
}'
```

## 推荐方案

### 短期改进（保持向后兼容）

1. **创建配置模块**：集中管理所有配置项
2. **添加配置验证**：确保配置值有效
3. **完善文档**：列出所有配置项和格式要求
4. **添加配置日志**：记录加载的配置（脱敏）

### 长期改进（可选）

1. **支持配置文件**：TOML/YAML 格式
2. **配置热重载**：监控配置文件变化
3. **配置加密**：敏感配置项加密存储
4. **配置中心**：支持远程配置管理

## 实现步骤

### 第一步：创建配置结构
```rust
// crates/verify/src/config.rs
pub mod config {
    use serde::Deserialize;
    use std::collections::HashMap;
    use std::path::PathBuf;
    
    #[derive(Debug, Deserialize, Clone)]
    pub struct LicenseConfig {
        pub public_keys: HashMap<String, String>,
        pub state_dir: PathBuf,
        pub iat_skew_secs: u64,
        pub rollback_tolerance_secs: u64,
    }
    
    impl Default for LicenseConfig {
        fn default() -> Self {
            Self {
                public_keys: HashMap::new(),
                state_dir: default_state_dir(),
                iat_skew_secs: 300,
                rollback_tolerance_secs: 60,
            }
        }
    }
}
```

### 第二步：更新配置加载逻辑
```rust
// crates/ffi/src/globals.rs
pub fn verifier() -> Result<MutexGuard<'static, Option<Verifier>>, String> {
    let mut guard = VERIFIER.lock().unwrap();
    if guard.is_none() {
        let config = LicenseConfig::load()?;
        let v = Verifier::new(&config.state_dir, config.public_keys)
            .map_err(|e| e.to_string())?;
        *guard = Some(v);
    }
    Ok(guard)
}
```

### 第三步：添加配置验证
```rust
impl LicenseConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        // 验证公钥格式
        for (kid, hex) in &self.public_keys {
            let bytes = hex::decode(hex)
                .map_err(|_| ConfigError::InvalidKeyFormat(kid.clone()))?;
            if bytes.len() != 32 {
                return Err(ConfigError::InvalidKeyLength(kid.clone(), bytes.len()));
            }
        }
        
        // 验证目录存在或可创建
        if !self.state_dir.exists() {
            std::fs::create_dir_all(&self.state_dir)
                .map_err(|_| ConfigError::StateDirNotAccessible(self.state_dir.clone()))?;
        }
        
        Ok(())
    }
}
```

## 配置示例

### 环境变量方式
```bash
# Windows
set LIC_VERIFY_KEYS=key1=aabbccdd11223344...
set LIC_VERIFY_STATE_DIR=C:\ProgramData\license_verify
set LIC_VERIFY_IAT_SKEW_SECS=600

# Linux/macOS
export LIC_VERIFY_KEYS=key1=aabbccdd11223344...
export LIC_VERIFY_STATE_DIR=/var/lib/license_verify
export LIC_VERIFY_IAT_SKEW_SECS=600
```

### 配置文件方式
```toml
# license_verify.toml
[public_keys]
key1 = "aabbccdd11223344..."

[state]
dir = "/var/lib/license_verify"

[security]
iat_skew_secs = 600
rollback_tolerance_secs = 120
```

## 总结

配置管理改进的核心目标：
1. **集中化**：所有配置项在一个地方定义和管理
2. **类型安全**：使用强类型配置结构，避免字符串解析错误
3. **可验证**：配置加载时进行验证，提前发现配置错误
4. **可测试**：支持配置注入，便于单元测试
5. **向后兼容**：保持环境变量支持，平滑迁移

推荐采用**方案一（配置文件 + 环境变量覆盖）**，因为它提供了最佳的用户体验和灵活性。