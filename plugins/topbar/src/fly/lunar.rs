//! Chinese lunar calendar (1901..=2100), 24 solar terms, and major festivals.
//! The 200-entry `LUNAR_INFO` table matches Windows `.NET ChineseLunisolarCalendar`.

/// Per-year bitmask for lunar years 1901..=2100:
/// - bits 0..4: leap month number (1..=12, 0 = no leap month)
/// - bits 4..16: month 1..=12 length (`1` = 30 days, `0` = 29 days), bit `16 - m` for month `m`
/// - bit 16: leap month length (`1` = 30 days, `0` = 29 days)
const LUNAR_INFO: [u32; 200] = [
    0x04AE0, 0x0A570, 0x054D5, 0x0D260, 0x0D950, 0x16554, 0x056A0, 0x09AD0, 0x055D2, 0x04AE0,
    0x0A5B6, 0x0A4D0, 0x0D250, 0x1D255, 0x0B540, 0x0D6A0, 0x0ADA2, 0x095B0, 0x14977, 0x04970,
    0x0A4B0, 0x0B4B5, 0x06A50, 0x06D40, 0x1AB54, 0x02B60, 0x09570, 0x052F2, 0x04970, 0x06566,
    0x0D4A0, 0x0EA50, 0x16A95, 0x05AD0, 0x02B60, 0x186E3, 0x092E0, 0x1C8D7, 0x0C950, 0x0D4A0,
    0x1D8A6, 0x0B550, 0x056A0, 0x1A5B4, 0x025D0, 0x092D0, 0x0D2B2, 0x0A950, 0x0B557, 0x06CA0,
    0x0B550, 0x15355, 0x04DA0, 0x0A5B0, 0x14573, 0x052B0, 0x0A9A8, 0x0E950, 0x06AA0, 0x0AEA6,
    0x0AB50, 0x04B60, 0x0AAE4, 0x0A570, 0x05260, 0x0F263, 0x0D950, 0x05B57, 0x056A0, 0x096D0,
    0x04DD5, 0x04AD0, 0x0A4D0, 0x0D4D4, 0x0D250, 0x0D558, 0x0B540, 0x0B6A0, 0x195A6, 0x095B0,
    0x049B0, 0x0A974, 0x0A4B0, 0x0B27A, 0x06A50, 0x06D40, 0x0AF46, 0x0AB60, 0x09570, 0x04AF5,
    0x04970, 0x064B0, 0x074A3, 0x0EA50, 0x06B58, 0x05AC0, 0x0AB60, 0x096D5, 0x092E0, 0x0C960,
    0x0D954, 0x0D4A0, 0x0DA50, 0x07552, 0x056A0, 0x0ABB7, 0x025D0, 0x092D0, 0x0CAB5, 0x0A950,
    0x0B4A0, 0x0BAA4, 0x0AD50, 0x055D9, 0x04BA0, 0x0A5B0, 0x15176, 0x052B0, 0x0A930, 0x07954,
    0x06AA0, 0x0AD50, 0x05B52, 0x04B60, 0x0A6E6, 0x0A4E0, 0x0D260, 0x0EA65, 0x0D530, 0x05AA0,
    0x076A3, 0x096D0, 0x04AFB, 0x04AD0, 0x0A4D0, 0x1D0B6, 0x0D250, 0x0D520, 0x0DD45, 0x0B5A0,
    0x056D0, 0x055B2, 0x049B0, 0x0A577, 0x0A4B0, 0x0AA50, 0x1B255, 0x06D20, 0x0ADA0, 0x14B63,
    0x09370, 0x049F8, 0x04970, 0x064B0, 0x168A6, 0x0EA50, 0x06B20, 0x1A6C4, 0x0AAE0, 0x092E0,
    0x0D2E3, 0x0C960, 0x0D557, 0x0D4A0, 0x0DA50, 0x05D55, 0x056A0, 0x0A6D0, 0x055D4, 0x052D0,
    0x0A9B8, 0x0A950, 0x0B4A0, 0x0B6A6, 0x0AD50, 0x055A0, 0x0ABA4, 0x0A5B0, 0x052B0, 0x0B273,
    0x06930, 0x07337, 0x06AA0, 0x0AD50, 0x14B55, 0x04B60, 0x0A570, 0x054E4, 0x0D260, 0x0E968,
    0x0D520, 0x0DAA0, 0x16AA6, 0x056D0, 0x04AE0, 0x0A9D4, 0x0A4D0, 0x0D150, 0x0F252, 0x0D520,
];

const TERMS: [&str; 24] = [
    "春分", "清明", "谷雨", "立夏", "小满", "芒种",
    "夏至", "小暑", "大暑", "立秋", "处暑", "白露",
    "秋分", "寒露", "霜降", "立冬", "小雪", "大雪",
    "冬至", "小寒", "大寒", "立春", "雨水", "惊蛰",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct LunarDate {
    pub year: i32,
    pub month: i32,
    pub day: i32,
    pub is_leap: bool,
}

fn leap_month(year: i32) -> i32 {
    (LUNAR_INFO[(year - 1901) as usize] & 0xF) as i32
}

fn month_days(year: i32, month: i32) -> i32 {
    if LUNAR_INFO[(year - 1901) as usize] & (1 << (16 - month)) != 0 { 30 } else { 29 }
}

fn leap_days(year: i32) -> i32 {
    if leap_month(year) == 0 {
        0
    } else if LUNAR_INFO[(year - 1901) as usize] & 0x10000 != 0 {
        30
    } else {
        29
    }
}

fn year_days(year: i32) -> i32 {
    let mut sum = 0;
    for m in 1..=12 {
        sum += month_days(year, m);
    }
    sum + leap_days(year)
}

/// Days since 1970-01-01 using Howard Hinnant's civil calendar algorithm.
fn days_from_civil(y: i32, m: i32, d: i32) -> i64 {
    let y = i64::from(if m <= 2 { y - 1 } else { y });
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let mp = u64::try_from(if m > 2 { m - 3 } else { m + 9 }).unwrap_or(0);
    let doy = (153 * mp + 2) / 5 + u64::try_from(d).unwrap_or(1) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

/// Converts a Gregorian date to its Chinese lunar date (supported range: lunar years 1901..=2100).
pub(super) fn to_lunar(y: i32, m: i32, d: i32) -> Option<LunarDate> {
    let epoch = days_from_civil(1901, 2, 19);
    let mut offset = days_from_civil(y, m, d) - epoch;
    if offset < 0 {
        return None;
    }
    let mut ly = 1901;
    while ly <= 2100 {
        let yd = i64::from(year_days(ly));
        if offset < yd {
            break;
        }
        offset -= yd;
        ly += 1;
    }
    if ly > 2100 {
        return None;
    }
    let leap = leap_month(ly);
    let mut lm = 1;
    while lm <= 12 {
        let md = i64::from(month_days(ly, lm));
        if offset < md {
            return Some(LunarDate { year: ly, month: lm, day: offset as i32 + 1, is_leap: false });
        }
        offset -= md;
        if leap == lm {
            let ld = i64::from(leap_days(ly));
            if offset < ld {
                return Some(LunarDate { year: ly, month: lm, day: offset as i32 + 1, is_leap: true });
            }
            offset -= ld;
        }
        lm += 1;
    }
    None
}

pub(super) fn month_name(m: i32, is_leap: bool) -> String {
    const NAMES: [&str; 12] = [
        "正月", "二月", "三月", "四月", "五月", "六月",
        "七月", "八月", "九月", "十月", "十一月", "腊月",
    ];
    let base = NAMES[(m.clamp(1, 12) - 1) as usize];
    if is_leap { format!("闰{base}") } else { base.to_string() }
}

pub(super) fn day_name(d: i32) -> &'static str {
    const DAYS: [&str; 30] = [
        "初一", "初二", "初三", "初四", "初五", "初六", "初七", "初八", "初九", "初十",
        "十一", "十二", "十三", "十四", "十五", "十六", "十七", "十八", "十九", "二十",
        "廿一", "廿二", "廿三", "廿四", "廿五", "廿六", "廿七", "廿八", "廿九", "三十",
    ];
    DAYS[(d.clamp(1, 30) - 1) as usize]
}

/// Full lunar date without year prefix, e.g. `十一月十一` or `闰六月初一`.
pub(super) fn full_date(y: i32, m: i32, d: i32) -> String {
    match to_lunar(y, m, d) {
        Some(ld) => format!("{}{}", month_name(ld.month, ld.is_leap), day_name(ld.day)),
        None => String::new(),
    }
}

fn jd_from_ymd(mut y: i32, mut m: i32, d: i32) -> f64 {
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let a = y / 100;
    let b = 2 - a + a / 4;
    (365.25 * f64::from(y + 4716)).floor() + (30.6001 * f64::from(m + 1)).floor() + f64::from(d + b) - 1524.5
}

fn sun_apparent_lon(jd: f64) -> f64 {
    let t = (jd - 2_451_545.0) / 36_525.0;
    let l0 = 280.46646 + t * (36_000.76983 + t * 0.000_3032);
    let m = 357.52911 + t * (35_999.05029 - t * 0.000_1537);
    let mr = m.to_radians();
    let c = (1.914_602 - t * (0.004_817 + 0.000_014 * t)) * mr.sin()
        + (0.019_993 - 0.000_101 * t) * (2.0 * mr).sin()
        + 0.000_289 * (3.0 * mr).sin();
    let omega = (125.04 - 1934.136 * t).to_radians();
    (l0 + c - 0.005_69 - 0.004_78 * omega.sin()).rem_euclid(360.0)
}

/// Returns the solar term falling on the Beijing calendar date `(y, m, d)`, if any.
pub(super) fn solar_term(y: i32, m: i32, d: i32) -> Option<&'static str> {
    let jd0 = jd_from_ymd(y, m, d) - 8.0 / 24.0;
    let idx0 = (sun_apparent_lon(jd0) / 15.0).floor() as usize;
    let idx1 = (sun_apparent_lon(jd0 + 1.0) / 15.0).floor() as usize;
    (idx0 != idx1).then_some(TERMS[idx1 % 24])
}

/// Returns `(label, highlight)` for one calendar cell: solar term, major festival, lunar month name, or lunar day.
pub(super) fn cell_label(y: i32, m: i32, d: i32) -> (String, bool) {
    if let Some(term) = solar_term(y, m, d) {
        return (term.to_string(), true);
    }
    if let Some(fest) = match (m, d) {
        (1, 1) => Some("元旦"),
        (5, 1) => Some("劳动节"),
        (10, 1) => Some("国庆节"),
        (12, 25) => Some("圣诞节"),
        _ => None,
    } {
        return (fest.to_string(), true);
    }
    let Some(ld) = to_lunar(y, m, d) else {
        return (String::new(), false);
    };
    if !ld.is_leap {
        let fest = match (ld.month, ld.day) {
            (1, 1) => Some("春节"),
            (1, 15) => Some("元宵"),
            (5, 5) => Some("端午"),
            (7, 7) => Some("七夕"),
            (8, 15) => Some("中秋"),
            (9, 9) => Some("重阳"),
            (12, day) if day == month_days(ld.year, 12) => Some("除夕"),
            _ => None,
        };
        if let Some(f) = fest {
            return (f.to_string(), true);
        }
    }
    if ld.day == 1 {
        (month_name(ld.month, ld.is_leap), false)
    } else {
        (day_name(ld.day).to_string(), false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn december_2026_matches_windows_calendar() {
        assert_eq!(cell_label(2026, 11, 30), ("廿二".into(), false));
        assert_eq!(cell_label(2026, 12, 1), ("廿三".into(), false));
        assert_eq!(cell_label(2026, 12, 7), ("大雪".into(), true));
        assert_eq!(cell_label(2026, 12, 8), ("三十".into(), false));
        assert_eq!(cell_label(2026, 12, 9), ("十一月".into(), false));
        assert_eq!(cell_label(2026, 12, 19), ("十一".into(), false));
        assert_eq!(full_date(2026, 12, 19), "十一月十一");
        assert_eq!(cell_label(2026, 12, 22), ("冬至".into(), true));
        assert_eq!(cell_label(2026, 12, 25), ("圣诞节".into(), true));
        assert_eq!(cell_label(2027, 1, 1), ("元旦".into(), true));
        assert_eq!(cell_label(2027, 1, 5), ("小寒".into(), true));
        assert_eq!(cell_label(2027, 1, 8), ("腊月".into(), false));
        assert_eq!(cell_label(2027, 2, 5), ("除夕".into(), true));
        assert_eq!(cell_label(2027, 2, 6), ("春节".into(), true));
    }

    #[test]
    fn leap_sixth_month_2025_is_accurate() {
        let ld = to_lunar(2025, 7, 25).unwrap();
        assert_eq!(ld, LunarDate { year: 2025, month: 6, day: 1, is_leap: true });
        assert_eq!(full_date(2025, 7, 25), "闰六月初一");
        assert_eq!(cell_label(2025, 7, 25), ("闰六月".into(), false));
    }
}
