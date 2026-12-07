use crate::config::Config;

/// adb 的子命令，用于唯一前缀匹配。
pub const COMMANDS: &[&str] = &[
    "devices", "connect", "disconnect", "pair", "shell", "exec-out", "install",
    "install-multiple", "install-multi-package", "uninstall", "push", "pull", "sync",
    "logcat", "bugreport", "jdwp", "forward", "reverse", "reboot", "remount", "root",
    "unroot", "usb", "tcpip", "emu", "sideload", "kill-server", "start-server",
    "version", "help", "mdns", "keygen", "get-state", "get-serialno", "get-devpath",
    "wait-for-device", "disable-verity", "enable-verity", "attach", "detach", "track-devices",
];

/// 需要指定目标设备的命令（多设备时需要选择）。
pub fn needs_device(cmd: &str) -> bool {
    cmd.starts_with("wait-for-")
        || matches!(
            cmd,
            "shell" | "exec-out" | "install" | "install-multiple" | "install-multi-package"
                | "uninstall" | "push" | "pull" | "sync" | "logcat" | "bugreport" | "jdwp"
                | "forward" | "reverse" | "reboot" | "remount" | "root" | "unroot" | "usb"
                | "tcpip" | "emu" | "sideload" | "get-state" | "get-serialno" | "get-devpath"
                | "disable-verity" | "enable-verity"
        )
}

pub struct Parsed {
    /// 子命令在 args 中的下标；None 表示没有子命令。
    pub cmd_idx: Option<usize>,
    /// 子命令前是否已经指定了目标 (-s/-t/-d/-e)。
    pub has_target: bool,
}

/// 解析全局选项，定位子命令。
pub fn parse(args: &[String]) -> Parsed {
    let mut i = 0;
    let mut has_target = false;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "-s" | "-t" => {
                has_target = true;
                i += 2;
            }
            "-H" | "-P" | "-L" => i += 2,
            "-d" | "-e" => {
                has_target = true;
                i += 1;
            }
            _ if a.starts_with('-') => i += 1,
            _ => return Parsed { cmd_idx: Some(i), has_target },
        }
    }
    Parsed { cmd_idx: None, has_target }
}

pub enum Resolved {
    Cmd(String),
    Ambiguous(Vec<&'static str>),
}

/// 解析简写：精确命令 > 配置别名 > 唯一前缀；都不是则原样透传。
pub fn resolve(word: &str, cfg: &Config) -> Resolved {
    if COMMANDS.contains(&word) {
        return Resolved::Cmd(word.to_string());
    }
    if let Some(full) = cfg.aliases.get(word) {
        return Resolved::Cmd(full.clone());
    }
    let hits: Vec<&'static str> = COMMANDS.iter().copied().filter(|c| c.starts_with(word)).collect();
    match hits.len() {
        0 => Resolved::Cmd(word.to_string()),
        1 => Resolved::Cmd(hits[0].to_string()),
        _ => Resolved::Ambiguous(hits),
    }
}
