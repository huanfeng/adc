mod cmd;
mod config;
mod ip;
mod picker;

use config::Config;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::{Command, exit};

fn find_adb(cfg: &Config) -> PathBuf {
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
            eprintln!("adc: 找不到 adb，请加入 PATH，或设置 ADC_ADB / 配置文件 adb_path");
            exit(127);
        })
}

fn list_devices(adb: &PathBuf) -> Vec<picker::Device> {
    let out = match Command::new(adb).args(["devices", "-l"]).output() {
        Ok(o) => o,
        Err(_) => return vec![],
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .skip(1)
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
    let cfg = Config::load();
    let mut args: Vec<String> = std::env::args().skip(1).collect();

    if args.first().map(String::as_str) == Some("--adc-info") {
        println!("配置文件: {:?}", config::config_path());
        println!("别名: {:?}", cfg.aliases);
        return;
    }

    let adb = find_adb(&cfg);
    let parsed = cmd::parse(&args);

    if let Some(idx) = parsed.cmd_idx {
        match cmd::resolve(&args[idx], &cfg) {
            cmd::Resolved::Cmd(c) => args[idx] = c,
            cmd::Resolved::Ambiguous(h) => {
                eprintln!("adc: 命令 '{}' 有歧义，可选: {}\n可在配置文件 [aliases] 中指定", args[idx], h.join(", "));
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
                    eprintln!("adc: 检测到多个设备但当前不是交互式终端，请用 -s 或 ANDROID_SERIAL 指定:");
                    for d in &devs {
                        eprintln!("  {}  {}", d.serial, d.desc);
                    }
                    exit(1);
                }
                match picker::pick(&devs) {
                    Some(i) => {
                        eprintln!("adc: 使用设备 {}", devs[i].serial);
                        args.splice(0..0, ["-s".to_string(), devs[i].serial.clone()]);
                    }
                    None => exit(130),
                }
            }
        }
    }

    match Command::new(&adb).args(&args).status() {
        Ok(s) => exit(s.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("adc: 无法执行 {}: {e}", adb.display());
            exit(127);
        }
    }
}
