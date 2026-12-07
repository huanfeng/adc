mod cmd;
mod config;
mod i18n;
mod init;
mod ip;
mod picker;
mod update;
mod use_cmd;

use config::Config;
use i18n::{Msg, t};
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::{Command, exit};

pub fn find_adb(cfg: &Config) -> PathBuf {
    if let Ok(p) = std::env::var("ADC_ADB") {
        return p.into();
    }
    if let Some(p) = &cfg.adb_path {
        return p.into();
    }
    let name = if cfg!(windows) { "adb.exe" } else { "adb" };
    std::env::var_os("PATH")
        .into_iter()
        .flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .map(|d| d.join(name))
        .find(|p| p.is_file())
        .unwrap_or_else(|| {
            eprintln!("{}", t(Msg::AdbNotFound, &[]));
            exit(127);
        })
}

pub fn list_devices(adb: &PathBuf) -> Vec<picker::Device> {
    let out = match Command::new(adb).args(["devices", "-l"]).output() {
        Ok(o) => o,
        Err(_) => return vec![],
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.starts_with("List of") && !l.starts_with('*'))
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let serial = it.next()?.to_string();
            let rest: Vec<&str> = it.collect();
            if rest.is_empty() {
                return None;
            }
            Some(picker::Device { serial, desc: rest.join(" ") })
        })
        .collect()
}

fn main() {
    i18n::init(None);
    let cfg = Config::load();
    i18n::init(cfg.lang.as_deref());
    let mut args: Vec<String> = std::env::args().skip(1).collect();

    if args.first().map(String::as_str) == Some("--adc-info") {
        println!("{}", t(Msg::InfoConfig, &[&config::config_path().map(|p| p.display().to_string()).unwrap_or_default()]));
        println!("{}", t(Msg::InfoAliases, &[&format!("{:?}", cfg.aliases)]));
        println!("{}", t(Msg::InfoVersion, &[&env!("CARGO_PKG_VERSION")]));
        return;
    }

    #[cfg(windows)]
    update::cleanup_old();

    match args.first().map(String::as_str) {
        Some("update") => exit(update::run(&args[1..])),
        Some("init") => exit(init::run(&args[1..])),
        Some("use") => exit(use_cmd::run(&args[1..], &find_adb(&cfg))),
        _ => {}
    }

    let adb = find_adb(&cfg);
    let parsed = cmd::parse(&args);

    if let Some(idx) = parsed.cmd_idx {
        match cmd::resolve(&args[idx], &cfg) {
            cmd::Resolved::Cmd(c) => args[idx] = c,
            cmd::Resolved::Ambiguous(h) => {
                eprintln!("{}\n{}", t(Msg::Ambiguous, &[&args[idx], &h.join(", ")]), t(Msg::AmbiguousHint, &[]));
                exit(2);
            }
        }
        let c = args[idx].clone();

        if (c == "connect" || c == "disconnect") && idx + 1 < args.len() {
            if let Some(full) = ip::expand(&args[idx + 1], &cfg) {
                eprintln!("adc: {} -> {full}", args[idx + 1]);
                args[idx + 1] = full;
            }
        }

        if !parsed.has_target
            && std::env::var_os("ANDROID_SERIAL").is_none_or(|v| v.is_empty())
            && cmd::needs_device(&c)
        {
            let devs = list_devices(&adb);
            if devs.len() > 1 {
                if !(std::io::stdin().is_terminal() && std::io::stderr().is_terminal()) {
                    eprintln!("{}", t(Msg::MultiNonTty, &[]));
                    for d in &devs {
                        eprintln!("  {}  {}", d.serial, d.desc);
                    }
                    exit(1);
                }
                match picker::pick(&devs, None, false) {
                    picker::Pick::Item(i) => {
                        eprintln!("{}", t(Msg::UsingDevice, &[&devs[i].serial]));
                        args.splice(0..0, ["-s".to_string(), devs[i].serial.clone()]);
                    }
                    _ => exit(130),
                }
            }
        }
    }

    match Command::new(&adb).args(&args).status() {
        Ok(s) => exit(s.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("{}", t(Msg::ExecFail, &[&adb.display(), &e]));
            exit(127);
        }
    }
}
