use crate::i18n::{Msg, t};
use console::{Key, Term};
use std::io::Write;

pub struct Device {
    pub serial: String,
    pub desc: String,
}

pub enum Pick {
    Item(usize),
    Clear,
    Cancel,
}

/// 在 stderr 上显示菜单（不污染 stdout）。方向键/j/k 移动，数字直选，回车确认，Esc/q 取消。
/// `allow_clear` 时多一个 0 号“清除”项；`current` 为当前生效的序列号，用 * 标记。
pub fn pick(devices: &[Device], current: Option<&str>, allow_clear: bool) -> Pick {
    let mut term = Term::stderr();
    let mut cur = 0usize;
    let mut digits = String::new();
    let n = devices.len();
    let lines = n + 1 + usize::from(allow_clear);
    let _ = term.hide_cursor();
    let mut first = true;
    let result = loop {
        if !first {
            let _ = term.clear_last_lines(lines);
        }
        first = false;
        let header = t(if allow_clear { Msg::PickHeaderClear } else { Msg::PickHeader }, &[]);
        let _ = writeln!(term, "{header}{}", if digits.is_empty() { String::new() } else { format!(" > {digits}") });
        if allow_clear {
            let _ = writeln!(term, "   0. {}", t(Msg::ClearEntry, &[]));
        }
        for (i, d) in devices.iter().enumerate() {
            let mark = if current == Some(d.serial.as_str()) { '*' } else { ' ' };
            let line = format!("{mark}{:>2}. {}  {}", i + 1, d.serial, d.desc);
            if i == cur {
                let _ = writeln!(term, "\x1b[7m>{line}\x1b[0m");
            } else {
                let _ = writeln!(term, " {line}");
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
                break Pick::Item(cur);
            }
            Ok(Key::Char('0')) if allow_clear && digits.is_empty() => break Pick::Clear,
            Ok(Key::Char('c')) if allow_clear => break Pick::Clear,
            Ok(Key::Char(c)) if c.is_ascii_digit() => {
                digits.push(c);
                match digits.parse::<usize>() {
                    // 再补一位必定越界：立即选中
                    Ok(v) if (1..=n).contains(&v) && v * 10 > n => break Pick::Item(v - 1),
                    Ok(v) if (1..=n).contains(&v) => cur = v - 1,
                    _ => digits.clear(),
                }
            }
            Ok(Key::Backspace) => {
                digits.pop();
            }
            Ok(Key::Escape) | Ok(Key::Char('q')) | Ok(Key::CtrlC) | Err(_) => break Pick::Cancel,
            _ => {}
        }
    };
    let _ = term.clear_last_lines(lines);
    let _ = term.show_cursor();
    result
}
