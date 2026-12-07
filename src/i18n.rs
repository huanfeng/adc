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
    InfoVersion,
    Ambiguous,
    AmbiguousHint,
    MultiNonTty,
    UsingDevice,
    ExecFail,
    PickHeader,
    PickHeaderClear,
    ClearEntry,
    UseHelp,
    UseSet,
    UseCleared,
    UseShowSet,
    UseShowUnset,
    UseNeedShell,
    NonTtyUse,
    UseNoDevices,
    UseCancelled,
    UseOutOfRange,
    UseBadSerial,
    UseNotInList,
    InitUsage,
    InitInstalled,
    InitRemoved,
    InitNoPwsh,
    InitFail,
    UpdNeedTool,
    UpdNoRelease,
    UpdScoop,
    UpdUnsupported,
    UpdChecking,
    UpdLatest,
    UpdAvailable,
    UpdDownloading,
    UpdReplaceFail,
    UpdDone,
    UpdFail,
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
        Msg::InfoVersion => "adc {}",
        Msg::Ambiguous => "adc: command '{}' is ambiguous, candidates: {}",
        Msg::AmbiguousHint => "disambiguate it under [aliases] in the config file",
        Msg::MultiNonTty => "adc: multiple devices found but this is not an interactive terminal; use -s or ANDROID_SERIAL:",
        Msg::UsingDevice => "adc: using device {}",
        Msg::ExecFail => "adc: cannot run {}: {}",
        Msg::PickHeader => "Multiple devices found, pick one (Up/Down move, digits select, Enter confirm, Esc cancel)",
        Msg::PickHeaderClear => "Pick a device (Up/Down move, digits select, 0/c clear, Enter confirm, Esc cancel)",
        Msg::ClearEntry => "[Clear]",
        Msg::UseHelp => "adc use / setadb - set ANDROID_SERIAL for the current shell\n\nUsage:\n  setadb              pick a device from a menu\n  setadb <index>      pick by menu index\n  setadb <serial>     set the serial directly\n  setadb 0 | clear    clear ANDROID_SERIAL\n  setadb list | -l    list devices\n  setadb -s           show the current value\n\nSet up once with: adc init <bash|zsh|powershell|cmd> --install",
        Msg::UseSet => "[setadb] ANDROID_SERIAL = {}",
        Msg::UseCleared => "[setadb] ANDROID_SERIAL cleared.",
        Msg::UseShowSet => "[setadb] ANDROID_SERIAL = {}",
        Msg::UseShowUnset => "[setadb] ANDROID_SERIAL is not set.",
        Msg::UseNeedShell => "adc: a child process cannot change your shell's environment; use the `setadb` function instead.\nSet it up once with: adc init <bash|zsh|powershell|cmd> --install",
        Msg::NonTtyUse => "adc: not an interactive terminal; pass an index or serial, e.g. `setadb 1`",
        Msg::UseNoDevices => "[setadb] no devices found.",
        Msg::UseCancelled => "[setadb] cancelled, nothing changed.",
        Msg::UseOutOfRange => "[setadb] index out of range: {} (valid: 0-{})",
        Msg::UseBadSerial => "[setadb] invalid serial: {}",
        Msg::UseNotInList => "[setadb] warning: '{}' is not in the device list, setting it anyway.",
        Msg::InitUsage => "usage: adc init <bash|zsh|powershell|cmd> [--install | --uninstall]  (got: '{}')",
        Msg::InitInstalled => "installed: {} (restart your shell)",
        Msg::InitRemoved => "removed: {}",
        Msg::InitNoPwsh => "adc: PowerShell not found, cannot locate $PROFILE",
        Msg::InitFail => "adc: failed: {}",
        Msg::UpdNeedTool => "required tool not found: {}",
        Msg::UpdNoRelease => "could not determine the latest release",
        Msg::UpdScoop => "adc {} was installed by Scoop; run `scoop update adc` instead.",
        Msg::UpdUnsupported => "self-update is not supported on this platform",
        Msg::UpdChecking => "current version {}, checking for updates...",
        Msg::UpdLatest => "already up to date ({})",
        Msg::UpdAvailable => "new version available: {} -> {}",
        Msg::UpdDownloading => "downloading {}",
        Msg::UpdReplaceFail => "cannot replace the executable (permission? try sudo / run as administrator): {}",
        Msg::UpdDone => "updated to {}",
        Msg::UpdFail => "adc: update failed: {}",
    }
}

fn zh(m: Msg) -> &'static str {
    match m {
        Msg::ConfigParseFail => "adc: 配置文件解析失败，已忽略: {}",
        Msg::AdbNotFound => "adc: 找不到 adb，请加入 PATH，或设置 ADC_ADB / 配置文件 adb_path",
        Msg::InfoConfig => "配置文件: {}",
        Msg::InfoAliases => "别名: {}",
        Msg::InfoVersion => "adc {}",
        Msg::Ambiguous => "adc: 命令 '{}' 有歧义，可选: {}",
        Msg::AmbiguousHint => "可在配置文件 [aliases] 中指定",
        Msg::MultiNonTty => "adc: 检测到多个设备但当前不是交互式终端，请用 -s 或 ANDROID_SERIAL 指定:",
        Msg::UsingDevice => "adc: 使用设备 {}",
        Msg::ExecFail => "adc: 无法执行 {}: {}",
        Msg::PickHeader => "检测到多个设备，请选择 (↑↓ 移动, 数字直选, 回车确认, Esc 取消)",
        Msg::PickHeaderClear => "请选择设备 (↑↓ 移动, 数字直选, 0/c 清除, 回车确认, Esc 取消)",
        Msg::ClearEntry => "[清除]",
        Msg::UseHelp => "adc use / setadb - 为当前 shell 设置 ANDROID_SERIAL\n\n用法:\n  setadb              菜单选择设备\n  setadb <序号>       按菜单序号选择\n  setadb <serial>     直接指定序列号\n  setadb 0 | clear    清除 ANDROID_SERIAL\n  setadb list | -l    列出设备\n  setadb -s           显示当前值\n\n首次使用请执行: adc init <bash|zsh|powershell|cmd> --install",
        Msg::UseSet => "[setadb] ANDROID_SERIAL = {}",
        Msg::UseCleared => "[setadb] 已清除 ANDROID_SERIAL。",
        Msg::UseShowSet => "[setadb] ANDROID_SERIAL = {}",
        Msg::UseShowUnset => "[setadb] 未设置 ANDROID_SERIAL。",
        Msg::UseNeedShell => "adc: 子进程无法修改当前 shell 的环境变量，请使用 `setadb` 函数。\n首次使用请执行: adc init <bash|zsh|powershell|cmd> --install",
        Msg::NonTtyUse => "adc: 当前不是交互式终端，请直接给出序号或序列号，例如 `setadb 1`",
        Msg::UseNoDevices => "[setadb] 没有检测到设备。",
        Msg::UseCancelled => "[setadb] 已取消，未做任何修改。",
        Msg::UseOutOfRange => "[setadb] 序号超出范围: {} (有效: 0-{})",
        Msg::UseBadSerial => "[setadb] 序列号不合法: {}",
        Msg::UseNotInList => "[setadb] 警告: '{}' 不在设备列表中，仍然设置。",
        Msg::InitUsage => "用法: adc init <bash|zsh|powershell|cmd> [--install | --uninstall]  (收到: '{}')",
        Msg::InitInstalled => "已安装: {} (请重启 shell)",
        Msg::InitRemoved => "已移除: {}",
        Msg::InitNoPwsh => "adc: 找不到 PowerShell，无法确定 $PROFILE 路径",
        Msg::InitFail => "adc: 失败: {}",
        Msg::UpdNeedTool => "缺少所需工具: {}",
        Msg::UpdNoRelease => "无法确定最新发布版本",
        Msg::UpdScoop => "adc {} 由 Scoop 安装，请改用 `scoop update adc`。",
        Msg::UpdUnsupported => "当前平台不支持自升级",
        Msg::UpdChecking => "当前版本 {}，正在检查更新...",
        Msg::UpdLatest => "已是最新版本 ({})",
        Msg::UpdAvailable => "发现新版本: {} -> {}",
        Msg::UpdDownloading => "下载 {}",
        Msg::UpdReplaceFail => "无法替换可执行文件 (权限不足？请尝试 sudo / 以管理员运行): {}",
        Msg::UpdDone => "已更新到 {}",
        Msg::UpdFail => "adc: 更新失败: {}",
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
