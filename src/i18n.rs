//! 轻量多语言：每种语言一份目录（match 穷尽检查保证不漏翻）。
//! 新增语言：加一个 Lang 变体、一个 `xx()` 目录函数，并在 `parse` 中登记即可。
use std::fmt::Display;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Lang {
    En = 0,
    Zh = 1,
}

#[derive(Clone, Copy)]
pub enum Msg {
    ConfigParseFail,
    AdbNotFound,
    InfoConfig,
    InfoAliases,
    Ambiguous,
    AmbiguousHint,
    MultiNonTty,
    UsingDevice,
    ExecFail,
    PickHeader,
}

static LANG: AtomicU8 = AtomicU8::new(0);

/// 解析 "zh"、"zh-CN"、"zh_CN.UTF-8"、"en-US" 等；不认识返回 None。
pub fn parse(s: &str) -> Option<Lang> {
    let s = s.trim().to_ascii_lowercase();
    if s.starts_with("zh") {
        Some(Lang::Zh)
    } else if s.starts_with("en") {
        Some(Lang::En)
    } else {
        None
    }
}

/// 优先级：ADC_LANG > 配置 > 系统语言 > 英文。
pub fn init(config_lang: Option<&str>) {
    let lang = std::env::var("ADC_LANG")
        .ok()
        .and_then(|s| parse(&s))
        .or_else(|| config_lang.and_then(parse))
        .or_else(|| sys_locale::get_locale().and_then(|s| parse(&s)))
        .unwrap_or(Lang::En);
    LANG.store(lang as u8, Ordering::Relaxed);
}

fn current() -> Lang {
    if LANG.load(Ordering::Relaxed) == Lang::Zh as u8 { Lang::Zh } else { Lang::En }
}

fn en(m: Msg) -> &'static str {
    match m {
        Msg::ConfigParseFail => "adc: failed to parse config file, ignored: {}",
        Msg::AdbNotFound => "adc: adb not found; add it to PATH, or set ADC_ADB / `adb_path` in the config",
        Msg::InfoConfig => "config file: {}",
        Msg::InfoAliases => "aliases: {}",
        Msg::Ambiguous => "adc: command '{}' is ambiguous, candidates: {}",
        Msg::AmbiguousHint => "disambiguate it under [aliases] in the config file",
        Msg::MultiNonTty => "adc: multiple devices found but this is not an interactive terminal; use -s or ANDROID_SERIAL:",
        Msg::UsingDevice => "adc: using device {}",
        Msg::ExecFail => "adc: cannot run {}: {}",
        Msg::PickHeader => "Multiple devices found, pick one (Up/Down move, digits select, Enter confirm, Esc cancel)",
    }
}

fn zh(m: Msg) -> &'static str {
    match m {
        Msg::ConfigParseFail => "adc: 配置文件解析失败，已忽略: {}",
        Msg::AdbNotFound => "adc: 找不到 adb，请加入 PATH，或设置 ADC_ADB / 配置文件 adb_path",
        Msg::InfoConfig => "配置文件: {}",
        Msg::InfoAliases => "别名: {}",
        Msg::Ambiguous => "adc: 命令 '{}' 有歧义，可选: {}",
        Msg::AmbiguousHint => "可在配置文件 [aliases] 中指定",
        Msg::MultiNonTty => "adc: 检测到多个设备但当前不是交互式终端，请用 -s 或 ANDROID_SERIAL 指定:",
        Msg::UsingDevice => "adc: 使用设备 {}",
        Msg::ExecFail => "adc: 无法执行 {}: {}",
        Msg::PickHeader => "检测到多个设备，请选择 (↑↓ 移动, 数字直选, 回车确认, Esc 取消)",
    }
}

/// 取文案并依次替换 `{}` 占位符。
pub fn t(m: Msg, args: &[&dyn Display]) -> String {
    let tpl = match current() {
        Lang::En => en(m),
        Lang::Zh => zh(m),
    };
    let mut out = String::with_capacity(tpl.len() + 16);
    let mut it = args.iter();
    let mut rest = tpl;
    while let Some(p) = rest.find("{}") {
        out.push_str(&rest[..p]);
        if let Some(a) = it.next() {
            out.push_str(&a.to_string());
        }
        rest = &rest[p + 2..];
    }
    out.push_str(rest);
    out
}
