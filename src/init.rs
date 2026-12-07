//! `adc init <shell>`：生成 `setadb` 函数/脚本，并可写入 shell 配置。
use crate::i18n::{Msg, t};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const BEGIN: &str = "# >>> adc >>>";
const END: &str = "# <<< adc <<<";

#[derive(Clone, Copy, PartialEq)]
enum Shell {
    Bash,
    Zsh,
    Pwsh,
    Cmd,
}

fn snippet(sh: Shell) -> &'static str {
    match sh {
        Shell::Bash | Shell::Zsh => "setadb() { eval \"$(command adc use --shell sh \"$@\")\"; }\n",
        Shell::Pwsh => "function setadb {\n    $o = & adc use --shell pwsh @args\n    if ($LASTEXITCODE -eq 0 -and $o) { Invoke-Expression ($o -join \"`n\") }\n}\n",
        Shell::Cmd => "@echo off\r\nfor /f \"usebackq delims=\" %%i in (`adc use --shell cmd %*`) do %%i\r\n",
    }
}

/// 写入配置文件的那一行：每次 shell 启动时向 adc 取最新片段。
fn profile_line(sh: Shell) -> &'static str {
    match sh {
        Shell::Bash => "eval \"$(adc init bash)\"",
        Shell::Zsh => "eval \"$(adc init zsh)\"",
        _ => "adc init powershell | Out-String | Invoke-Expression",
    }
}

fn strip_block(text: &str) -> String {
    let mut out = Vec::new();
    let mut skipping = false;
    for l in text.lines() {
        if l.trim() == BEGIN {
            skipping = true;
        } else if l.trim() == END {
            skipping = false;
        } else if !skipping {
            out.push(l);
        }
    }
    let mut s = out.join("\n");
    if !s.is_empty() {
        s.push('\n');
    }
    s
}

fn edit_profile(path: &Path, sh: Shell, install: bool) -> std::io::Result<()> {
    if !install && !path.exists() {
        return Ok(());
    }
    let old = fs::read_to_string(path).unwrap_or_default();
    let mut text = strip_block(&old);
    if install {
        if !text.is_empty() && !text.ends_with("\n\n") {
            text.push('\n');
        }
        text.push_str(&format!("{BEGIN}\n{}\n{END}\n", profile_line(sh)));
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, text)?;
    eprintln!("{}", t(if install { Msg::InitInstalled } else { Msg::InitRemoved }, &[&path.display()]));
    Ok(())
}

fn pwsh_profiles() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    for exe in ["pwsh", "powershell"] {
        let Ok(o) = Command::new(exe).args(["-NoProfile", "-Command", "$PROFILE"]).output() else { continue };
        let p = PathBuf::from(String::from_utf8_lossy(&o.stdout).trim());
        if o.status.success() && !p.as_os_str().is_empty() && !v.contains(&p) {
            v.push(p);
        }
    }
    v
}

pub fn run(args: &[String]) -> i32 {
    let sh = match args.first().map(String::as_str) {
        Some("bash") | Some("sh") => Shell::Bash,
        Some("zsh") => Shell::Zsh,
        Some("powershell") | Some("pwsh") => Shell::Pwsh,
        Some("cmd") => Shell::Cmd,
        other => {
            eprintln!("{}", t(Msg::InitUsage, &[&other.unwrap_or("")]));
            return 2;
        }
    };
    let install = args.iter().any(|a| a == "--install");
    let uninstall = args.iter().any(|a| a == "--uninstall");
    if !install && !uninstall {
        print!("{}", snippet(sh));
        return 0;
    }

    let home = dirs::home_dir().unwrap_or_default();
    let result: std::io::Result<()> = match sh {
        Shell::Bash => edit_profile(&home.join(".bashrc"), sh, install),
        Shell::Zsh => {
            let dir = std::env::var_os("ZDOTDIR").map(PathBuf::from).unwrap_or(home);
            edit_profile(&dir.join(".zshrc"), sh, install)
        }
        Shell::Pwsh => {
            let profiles = pwsh_profiles();
            if profiles.is_empty() {
                eprintln!("{}", t(Msg::InitNoPwsh, &[]));
                return 1;
            }
            profiles.iter().try_for_each(|p| edit_profile(p, sh, install))
        }
        Shell::Cmd => {
            let path = std::env::current_exe().map(|p| p.with_file_name("setadb.cmd")).unwrap_or_default();
            let r = if install { fs::write(&path, snippet(sh)) } else { fs::remove_file(&path) };
            if r.is_ok() {
                eprintln!("{}", t(if install { Msg::InitInstalled } else { Msg::InitRemoved }, &[&path.display()]));
            }
            r
        }
    };
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{}", t(Msg::InitFail, &[&e]));
            1
        }
    }
}
