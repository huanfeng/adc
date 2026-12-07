use console::{Key, Term};
use crate::i18n::{Msg, t};
use std::io::Write;

pub struct Device {
    pub serial: String,
    pub desc: String,
}

/// 在 stderr 上显示菜单（不污染 stdout）。方向键/j/k 移动，数字直选，回车确认，Esc/q 取消。
pub fn pick(devices: &[Device]) -> Option<usize> {
    let mut term = Term::stderr();
    let mut cur = 0usize;
    let mut digits = String::new();
    let n = devices.len();
    let _ = term.hide_cursor();
    let mut first = true;
    let result = loop {
        if !first {
            let _ = term.clear_last_lines(n + 1);
        }
        first = false;
        let _ = writeln!(term, "{}{}", t(Msg::PickHeader, &[]), if digits.is_empty() { String::new() } else { format!(" > {digits}") });
        for (i, d) in devices.iter().enumerate() {
            let line = format!("{:>2}. {}  {}", i + 1, d.serial, d.desc);
            if i == cur {
                let _ = writeln!(term, "\x1b[7m> {line}\x1b[0m");
            } else {
                let _ = writeln!(term, "  {line}");
            }
        }
        match term.read_key() {
            Ok(Key::ArrowUp) | Ok(Key::Char('k')) => cur = (cur + n - 1) % n,
            Ok(Key::ArrowDown) | Ok(Key::Char('j')) => cur = (cur + 1) % n,
            Ok(Key::Enter) => {
                if let Ok(v) = digits.parse::<usize>() {
                    if (1..=n).contains(&v) {
                        cur = v - 1;
                    }
                }
                break Some(cur);
            }
            Ok(Key::Char(c)) if c.is_ascii_digit() => {
                digits.push(c);
                match digits.parse::<usize>() {
                    // 位数已到上限，或再补一位必定越界：立即选中
                    Ok(v) if (1..=n).contains(&v) && v * 10 > n => break Some(v - 1),
                    Ok(v) if (1..=n).contains(&v) => cur = v - 1,
                    _ => digits.clear(),
                }
            }
            Ok(Key::Backspace) => {
                digits.pop();
            }
            Ok(Key::Escape) | Ok(Key::Char('q')) | Ok(Key::CtrlC) | Err(_) => break None,
            _ => {}
        }
    };
    let _ = term.clear_last_lines(n + 1);
    let _ = term.show_cursor();
    result
}
