use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// 内置的默认简写；用户配置中的 [aliases] 会覆盖同名项。
const DEFAULT_ALIASES: &[(&str, &str)] = &[
    ("c", "connect"),
    ("d", "devices"),
    ("s", "shell"),
    ("i", "install"),
    ("u", "uninstall"),
    ("l", "logcat"),
    ("r", "reboot"),
    ("dc", "disconnect"),
    ("dis", "disconnect"),
    ("dev", "devices"),
];

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Config {
    /// 真实 adb 的路径；留空则在 PATH 中查找。
    pub adb_path: Option<String>,
    /// 简写别名：别名 -> 完整命令。
    pub aliases: BTreeMap<String, String>,
    /// 补全 IP 时偏好的网段前缀，按优先级排列，如 ["192.168.5.", "10."]。
    /// 为空则使用默认路由对应网卡的 IP。
    pub ip_prefer: Vec<String>,
    /// 界面语言："en" / "zh"；留空则跟随系统。
    pub lang: Option<String>,
}

pub fn config_path() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("ADC_CONFIG") {
        return Some(PathBuf::from(p));
    }
    dirs::config_dir().map(|d| d.join("adc").join("config.toml"))
}

impl Config {
    pub fn load() -> Config {
        let mut cfg = config_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| match toml::from_str::<Config>(&s) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("{}", crate::i18n::t(crate::i18n::Msg::ConfigParseFail, &[&e]));
                    Config::default()
                }
            })
            .unwrap_or_default();
        for (k, v) in DEFAULT_ALIASES {
            cfg.aliases.entry(k.to_string()).or_insert(v.to_string());
        }
        cfg
    }
}
