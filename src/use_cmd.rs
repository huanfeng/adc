//! `adc use`：选择设备并输出“设置 ANDROID_SERIAL”的语句，由 `setadb` 函数 eval 到当前 shell。
//! 子进程无法修改父 shell 的环境变量，所以必须借助 shell 集成（见 init.rs）。
//! stdout 只输出可执行语句；所有给人看的信息都走 stderr。
use crate::i18n::{Msg, t};
use crate::picker::{self, Pick};
use std::io::IsTerminal;
use std::path::PathBuf;

#[derive(Clone, Copy)]
enum Sh {
    Posix,
    Pwsh,
    Cmd,
}

/// 序列号会被 eval，必须严格限制字符集，杜绝注入。
fn valid_serial(s: &str) -> bool {
    !s.is_empty() && s.len() <= 128 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._:-@".contains(&b))
}

/// 输出可被 eval 的语句。序列号在此统一校验（含 adb 返回的设备序列号），不合法则拒绝输出。
fn emit(sh: Sh, serial: Option<&str>) -> i32 {
    if let Some(s) = serial {
        if !valid_serial(s) {
            eprintln!("{}", t(Msg::UseBadSerial, &[&s]));
            return 1;
        }
    }
    let stmt = match (sh, serial) {
        (Sh::Posix, Some(s)) => format!("export ANDROID_SERIAL='{s}'"),
        (Sh::Posix, None) => "unset ANDROID_SERIAL".to_string(),
        (Sh::Pwsh, Some(s)) => format!("$env:ANDROID_SERIAL='{s}'"),
        (Sh::Pwsh, None) => "Remove-Item Env:ANDROID_SERIAL -ErrorAction SilentlyContinue".to_string(),
        (Sh::Cmd, Some(s)) => format!("set \"ANDROID_SERIAL={s}\""),
        (Sh::Cmd, None) => "set \"ANDROID_SERIAL=\"".to_string(),
    };
    println!("{stmt}");
    match serial {
        Some(s) => eprintln!("{}", t(Msg::UseSet, &[&s])),
        None => eprintln!("{}", t(Msg::UseCleared, &[])),
    }
    0
}

fn print_list(devs: &[picker::Device], current: Option<&str>) {
    eprintln!("ADB devices\n-------------------");
    eprintln!("   0. {}", t(Msg::ClearEntry, &[]));
    for (i, d) in devs.iter().enumerate() {
        let mark = if current == Some(d.serial.as_str()) { '*' } else { ' ' };
        eprintln!("{mark}{:>2}. [{}] {}", i + 1, d.serial, d.desc);
    }
    eprintln!("-------------------");
}

pub fn run(args: &[String], adb: &PathBuf) -> i32 {
    let mut sh = None;
    let mut rest: Vec<&str> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--shell" {
            sh = match it.next().map(String::as_str) {
                Some("sh") => Some(Sh::Posix),
                Some("pwsh") => Some(Sh::Pwsh),
                Some("cmd") => Some(Sh::Cmd),
                _ => None,
            };
        } else {
            rest.push(a);
        }
    }
    let current = std::env::var("ANDROID_SERIAL").ok().filter(|s| !s.is_empty());
    let target = rest.first().copied().unwrap_or("");

    match target {
        "-h" | "--help" | "help" => {
            eprintln!("{}", t(Msg::UseHelp, &[]));
            return 0;
        }
        "-s" | "--show" => {
            match &current {
                Some(s) => eprintln!("{}", t(Msg::UseShowSet, &[s])),
                None => eprintln!("{}", t(Msg::UseShowUnset, &[])),
            }
            return 0;
        }
        _ => {}
    }

    let is_list = matches!(target, "-l" | "--list" | "list");
    let is_clear = matches!(target, "-c" | "--clear" | "clear" | "0");
    // 修改环境变量的操作必须有 shell 集成；list 只读，可直接用。
    let Some(sh) = sh else {
        if !is_list {
            eprintln!("{}", t(Msg::UseNeedShell, &[]));
            return 2;
        }
        let devs = crate::list_devices(adb);
        print_list(&devs, current.as_deref());
        return 0;
    };

    if is_clear {
        return emit(sh, None);
    }
    let devs = crate::list_devices(adb);
    if is_list {
        print_list(&devs, current.as_deref());
        return 0;
    }

    if target.is_empty() {
        if !(std::io::stdin().is_terminal() && std::io::stderr().is_terminal()) {
            eprintln!("{}", t(Msg::NonTtyUse, &[]));
            return 1;
        }
        if devs.is_empty() {
            eprintln!("{}", t(Msg::UseNoDevices, &[]));
            return 1;
        }
        return match picker::pick(&devs, current.as_deref(), true) {
            Pick::Item(i) => {
                emit(sh, Some(&devs[i].serial))
            }
            Pick::Clear => {
                emit(sh, None)
            }
            Pick::Cancel => {
                eprintln!("{}", t(Msg::UseCancelled, &[]));
                0
            }
        };
    }

    if target.bytes().all(|b| b.is_ascii_digit()) {
        let idx: usize = target.parse().unwrap_or(usize::MAX);
        return match idx.checked_sub(1).and_then(|i| devs.get(i)) {
            Some(d) => {
                emit(sh, Some(&d.serial))
            }
            None => {
                eprintln!("{}", t(Msg::UseOutOfRange, &[&target, &devs.len()]));
                1
            }
        };
    }

    if !valid_serial(target) {
        eprintln!("{}", t(Msg::UseBadSerial, &[&target]));
        return 1;
    }
    if !devs.iter().any(|d| d.serial == target) {
        eprintln!("{}", t(Msg::UseNotInList, &[&target]));
    }
    emit(sh, Some(target))
}
