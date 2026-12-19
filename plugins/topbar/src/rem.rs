//! Reminders of the calendar flyout: added for a day with "HH:MM text", kept in `%APPDATA%\topbar-reminders.txt`
//! (one `yyyy-mm-dd hh:mm|text` per line), shown in a message box when they fall due.

use std::sync::{LazyLock, Mutex};

#[derive(Clone, Debug, PartialEq)]
pub struct Rem {
    pub at: (i32, i32, i32, i32, i32), // y, m, d, hh, mm
    pub text: String,
}

static LIST: LazyLock<Mutex<Vec<Rem>>> = LazyLock::new(|| Mutex::new(load()));

fn file() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("topbar-reminders.txt")
}

fn load() -> Vec<Rem> {
    let mut v: Vec<Rem> = std::fs::read_to_string(file()).unwrap_or_default().lines().filter_map(line).collect();
    v.sort_by_key(|r| r.at);
    v
}

fn line(l: &str) -> Option<Rem> {
    let (when, text) = l.split_once('|')?;
    let (date, time) = when.split_once(' ')?;
    let mut d = date.split('-').map(|x| x.parse::<i32>());
    let mut t = time.split(':').map(|x| x.parse::<i32>());
    let at = (d.next()?.ok()?, d.next()?.ok()?, d.next()?.ok()?, t.next()?.ok()?, t.next()?.ok()?);
    Some(Rem { at, text: text.to_string() })
}

fn save(v: &[Rem]) {
    let s: String = v.iter().map(|r| format!("{:04}-{:02}-{:02} {:02}:{:02}|{}\n", r.at.0, r.at.1, r.at.2, r.at.3, r.at.4, r.text)).collect();
    let _ = std::fs::write(file(), s);
}

fn ascii_digit(c: char) -> Option<u32> {
    match c {
        '0'..='9' => Some(c as u32 - '0' as u32),
        '０'..='９' => Some(c as u32 - '０' as u32),
        _ => None,
    }
}

fn parse_digits(s: &str, max: usize) -> Option<(i32, usize, &str)> {
    let mut val = 0i32;
    let mut count = 0usize;
    let mut idx = 0usize;
    for (byte_i, ch) in s.char_indices() {
        if count == max {
            break;
        }
        let Some(d) = ascii_digit(ch) else {
            break;
        };
        val = val * 10 + d as i32;
        count += 1;
        idx = byte_i + ch.len_utf8();
    }
    (count > 0).then_some((val, count, &s[idx..]))
}

/// Parses a leading time expression (`15:30`, `15：30`, `15:30打电话`, `17点`, `17点半`, `17点05分`)
/// with support for fullwidth digits, fullwidth colon, and fullwidth spaces.
fn parse_leading_time(s: &str) -> Option<((i32, i32), &str)> {
    let (h, _, after_h) = parse_digits(s, 2)?;
    let mut chars = after_h.chars();
    let sep = chars.next()?;
    let after_sep = chars.as_str();
    let (m, rest) = match sep {
        ':' | '：' => {
            let (m, m_digits, rest) = parse_digits(after_sep, 2)?;
            if rest.chars().next().is_some_and(|c| ascii_digit(c).is_some()) {
                return None; // reject 3+ minute digits such as "12:345"
            }
            if m_digits == 1 && rest.chars().next().is_some_and(|c| !c.is_whitespace()) {
                return None; // avoid misreading tokens like "1:2abc"
            }
            (m, rest)
        }
        '点' | '點' | '时' | '時' => {
            if let Some(rest) = after_sep.strip_prefix('半') {
                (30, rest)
            } else if let Some(rest) = after_sep.strip_prefix('整') {
                (0, rest)
            } else if let Some((m, _, rest)) = parse_digits(after_sep, 2) {
                if rest.chars().next().is_some_and(|c| ascii_digit(c).is_some()) {
                    return None;
                }
                let rest = rest.strip_prefix('分').unwrap_or(rest);
                (m, rest)
            } else {
                (0, after_sep)
            }
        }
        _ => return None,
    };
    if (0..24).contains(&h) && (0..60).contains(&m) {
        Some(((h, m), rest.trim()))
    } else {
        None
    }
}

/// "15:30 call mum" → 15:30 on `day`; without a time: 09:00, or an hour from now when the day is today.
pub fn parse(input: &str, day: (i32, i32, i32), now: (i32, i32, i32, i32, i32)) -> Option<Rem> {
    let s: String = input.chars().map(|c| if c == '|' || c.is_control() { ' ' } else { c }).collect();
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let default_text = t!("Напоминание", "Reminder", ja: "リマインダー", pt: "Lembrete", zh: "提醒", tw: "提醒");
    let ((h, m), text) = match parse_leading_time(s) {
        Some((hm, rest)) => (hm, if rest.is_empty() { default_text } else { rest }),
        None => {
            let later = (now.3 * 60 + now.4 + 60).min(23 * 60 + 59);
            (if day == (now.0, now.1, now.2) { (later / 60, later % 60) } else { (9, 0) }, s)
        }
    };
    Some(Rem { at: (day.0, day.1, day.2, h, m), text: text.to_string() })
}

pub fn now() -> (i32, i32, i32, i32, i32) {
    use windows_sys::Win32::{Foundation::SYSTEMTIME, System::SystemInformation::GetLocalTime};
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    (t.wYear as i32, t.wMonth as i32, t.wDay as i32, t.wHour as i32, t.wMinute as i32)
}

pub fn add(r: Rem) {
    let mut v = LIST.lock().unwrap();
    v.push(r);
    v.sort_by_key(|r| r.at);
    save(&v);
}

pub fn remove(r: &Rem) {
    let mut v = LIST.lock().unwrap();
    if let Some(i) = v.iter().position(|x| x == r) {
        v.remove(i);
        save(&v);
    }
}

/// The reminders of one day, in time order.
pub fn on_day(d: (i32, i32, i32)) -> Vec<Rem> {
    LIST.lock().unwrap().iter().filter(|r| (r.at.0, r.at.1, r.at.2) == d).cloned().collect()
}

/// Called every second: the ones that fell due are shown (one box for all) and dropped.
pub fn check() {
    let n = now();
    let due: Vec<Rem> = {
        let mut v = LIST.lock().unwrap();
        if !v.iter().any(|r| r.at <= n) {
            return;
        }
        let (due, keep): (Vec<_>, Vec<_>) = v.drain(..).partition(|r| r.at <= n);
        *v = keep;
        save(&v);
        due
    };
    for r in &due {
        crate::island::remind(&r.text); // the island shows it too, without taking the keyboard
    }
    std::thread::spawn(move || {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_SETFOREGROUND, MB_TOPMOST, MessageBoxW};
        let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
        let body: String = due.iter().map(|r| format!("{:02}:{:02}  {}", r.at.3, r.at.4, r.text)).collect::<Vec<_>>().join("\n");
        let title = t!("Напоминание", "Reminder", ja: "リマインダー", pt: "Lembrete", zh: "提醒", tw: "提醒");
        unsafe { MessageBoxW(std::ptr::null_mut(), wide(&body).as_ptr(), wide(title).as_ptr(), MB_TOPMOST | MB_SETFOREGROUND | MB_ICONINFORMATION) };
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: (i32, i32, i32, i32, i32) = (2026, 12, 9, 14, 30);

    #[test]
    fn timed_untimed_and_junk() {
        assert_eq!(parse("15:30 call mum", (2026, 12, 10), NOW).unwrap().at, (2026, 12, 10, 15, 30));
        assert_eq!(parse("buy milk", (2026, 12, 10), NOW).unwrap().at, (2026, 12, 10, 9, 0)); // other day: 09:00
        assert_eq!(parse("buy milk", (2026, 12, 9), NOW).unwrap().at, (2026, 12, 9, 15, 30)); // today: in an hour
        assert_eq!(parse("25:00 x", (2026, 12, 10), NOW).unwrap().text, "25:00 x"); // not a time: all text
        assert!(parse("   ", (2026, 12, 10), NOW).is_none());
        assert_eq!(parse("9:05 a|b", (2026, 12, 10), NOW).unwrap().text, "a b");
    }

    #[test]
    fn chinese_and_fullwidth_times() {
        let day = (2026, 12, 19);
        assert_eq!(parse("15：30 打电话", day, NOW).unwrap(), Rem { at: (2026, 12, 19, 15, 30), text: "打电话".into() });
        assert_eq!(parse("15:30打电话", day, NOW).unwrap(), Rem { at: (2026, 12, 19, 15, 30), text: "打电话".into() });
        assert_eq!(parse("15：30打电话", day, NOW).unwrap(), Rem { at: (2026, 12, 19, 15, 30), text: "打电话".into() });
        assert_eq!(parse("１５：３０　打电话", day, NOW).unwrap(), Rem { at: (2026, 12, 19, 15, 30), text: "打电话".into() });
        assert_eq!(parse("17点 开会", day, NOW).unwrap(), Rem { at: (2026, 12, 19, 17, 0), text: "开会".into() });
        assert_eq!(parse("17点半开会", day, NOW).unwrap(), Rem { at: (2026, 12, 19, 17, 30), text: "开会".into() });
        assert_eq!(parse("17点05分开会", day, NOW).unwrap(), Rem { at: (2026, 12, 19, 17, 5), text: "开会".into() });
        assert_eq!(parse("12:345 x", (2026, 12, 10), NOW).unwrap().text, "12:345 x");
        assert_eq!(parse("1:2abc", (2026, 12, 10), NOW).unwrap().text, "1:2abc");
        assert_eq!(parse("25点 开会", (2026, 12, 10), NOW).unwrap().text, "25点 开会");
        assert_eq!(parse("18:00", day, NOW).unwrap().at, (2026, 12, 19, 18, 0));
    }

    #[test]
    fn file_line_round_trip() {
        let r = Rem { at: (2026, 1, 2, 3, 4), text: "x y".into() };
        assert_eq!(line("2026-01-02 03:04|x y"), Some(r));
    }
}
