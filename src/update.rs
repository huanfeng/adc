//! `adc update`：从 GitHub Release 自升级。借助系统自带的 curl / tar，不引入 HTTP 依赖。
use crate::i18n::{Msg, t};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const REPO: &str = "huanfeng/adc";

fn platform() -> Option<(&'static str, &'static str)> {
    Some(match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => ("x86_64-pc-windows-msvc", "zip"),
        ("linux", "x86_64") => ("x86_64-unknown-linux-gnu", "tar.gz"),
        ("linux", "aarch64") => ("aarch64-unknown-linux-gnu", "tar.gz"),
        ("macos", "x86_64") => ("x86_64-apple-darwin", "tar.gz"),
        ("macos", "aarch64") => ("aarch64-apple-darwin", "tar.gz"),
        _ => return None,
    })
}

fn is_scoop(exe: &Path) -> bool {
    exe.to_string_lossy().to_lowercase().replace('\\', "/").contains("/scoop/apps/")
}

fn ver_parts(v: &str) -> Vec<u64> {
    v.trim_start_matches('v').split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

fn run_ok(cmd: &mut Command, tool: &str) -> Result<std::process::Output, String> {
    match cmd.output() {
        Ok(o) if o.status.success() => Ok(o),
        Ok(o) => Err(String::from_utf8_lossy(&o.stderr).trim().to_string()),
        Err(_) => Err(t(Msg::UpdNeedTool, &[&tool])),
    }
}

fn latest_version() -> Result<String, String> {
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let url = format!("https://github.com/{REPO}/releases/latest");
    let o = run_ok(Command::new("curl").args(["-fsSIL", "-o", null, "-w", "%{url_effective}", &url]), "curl")?;
    let eff = String::from_utf8_lossy(&o.stdout).to_string();
    eff.rsplit_once("/tag/").map(|(_, v)| v.trim().trim_start_matches('v').to_string()).filter(|v| !v.is_empty()).ok_or_else(|| t(Msg::UpdNoRelease, &[]))
}

/// 用新文件替换正在运行的 exe。Windows 不能覆盖运行中的文件，但可以先改名。
fn replace_self(exe: &Path, new: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let mut old = exe.as_os_str().to_owned();
        old.push(".old");
        let old = PathBuf::from(old);
        let _ = fs::remove_file(&old);
        fs::rename(exe, &old)?;
        if let Err(e) = fs::copy(new, exe) {
            let _ = fs::rename(&old, exe);
            return Err(e);
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt;
        let tmp = exe.with_file_name("adc.new");
        fs::copy(new, &tmp)?;
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755))?;
        fs::rename(&tmp, exe).inspect_err(|_| {
            let _ = fs::remove_file(&tmp);
        })
    }
}

fn extract(archive: &Path, dir: &Path) -> Result<(), String> {
    // Windows 上 PATH 里可能是不支持 zip 的 GNU tar，固定用系统自带的 bsdtar
    let tar: PathBuf = if cfg!(windows) {
        PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into())).join("System32").join("tar.exe")
    } else {
        PathBuf::from("tar")
    };
    run_ok(Command::new(tar).arg("-xf").arg(archive).arg("-C").arg(dir), "tar").map(|_| ())
}

fn do_update(args: &[String]) -> Result<(), String> {
    let check = args.iter().any(|a| a == "--check");
    let force = args.iter().any(|a| a == "--force");
    let cur = env!("CARGO_PKG_VERSION");
    let exe = std::env::current_exe().and_then(|p| p.canonicalize()).map_err(|e| e.to_string())?;

    if is_scoop(&exe) {
        println!("{}", t(Msg::UpdScoop, &[&cur]));
        return Ok(());
    }
    let (triple, ext) = platform().ok_or_else(|| t(Msg::UpdUnsupported, &[]))?;
    println!("{}", t(Msg::UpdChecking, &[&cur]));
    let latest = latest_version()?;
    if ver_parts(&latest) <= ver_parts(cur) && !force {
        println!("{}", t(Msg::UpdLatest, &[&cur]));
        return Ok(());
    }
    println!("{}", t(Msg::UpdAvailable, &[&cur, &latest]));
    if check {
        return Ok(());
    }

    let tmp = make_private_dir().map_err(|e| e.to_string())?;
    let result = (|| -> Result<(), String> {
        let url = format!("https://github.com/{REPO}/releases/download/v{latest}/adc-{triple}.{ext}");
        println!("{}", t(Msg::UpdDownloading, &[&url]));
        let file = tmp.join(format!("adc.{ext}"));
        run_ok(Command::new("curl").args(["-fsSL", "-o"]).arg(&file).arg(&url), "curl")?;
        extract(&file, &tmp)?;
        let bin = tmp.join(if cfg!(windows) { "adc.exe" } else { "adc" });
        replace_self(&exe, &bin).map_err(|e| t(Msg::UpdReplaceFail, &[&e]))?;
        // 随包的 setadb.cmd 若已安装，一并更新（尽力而为）
        let cmd_new = tmp.join("setadb.cmd");
        let cmd_old = exe.with_file_name("setadb.cmd");
        if cmd_new.is_file() && cmd_old.is_file() {
            let _ = fs::copy(&cmd_new, &cmd_old);
        }
        Ok(())
    })();
    let _ = fs::remove_dir_all(&tmp);
    result?;
    println!("{}", t(Msg::UpdDone, &[&latest]));
    Ok(())
}

pub fn run(args: &[String]) -> i32 {
    match do_update(args) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{}", t(Msg::UpdFail, &[&e]));
            1
        }
    }
}

/// Windows 上上次更新留下的 adc.exe.old，尽力清理。
#[cfg(windows)]
pub fn cleanup_old() {
    if let Ok(exe) = std::env::current_exe() {
        let mut old = exe.into_os_string();
        old.push(".old");
        let _ = fs::remove_file(old);
    }
}

/// 创建不可预测名称、仅属主可访问(0700)的暂存目录；用 create（非 create_all），
/// 目录已存在则失败，避免复用他人预先放置的目录。
fn make_private_dir() -> std::io::Result<PathBuf> {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let mut seed = nanos ^ ((std::process::id() as u128) << 64);
    for _ in 0..16 {
        // xorshift 混合，避免名称只依赖时间
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let dir = std::env::temp_dir().join(format!("adc-update-{:x}", seed as u64 ^ (seed >> 64) as u64));
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut b = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            b.mode(0o700);
        }
        match b.create(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "cannot create staging dir"))
}
