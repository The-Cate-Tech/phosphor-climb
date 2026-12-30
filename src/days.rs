// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Dates as whole days since 1970-01-01, so nothing here depends on a clock or a time zone.
pub type Day = i64;

pub fn from_ymd(y: i64, m: i64, d: i64) -> Day {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

pub fn to_ymd(day: Day) -> (i64, i64, i64) {
    let z = day + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, doy - (153 * mp + 2) / 5 + 1)
}

/// 2026-12-30, as Phosphor Date's bus wants it.
pub fn iso(day: Day) -> String {
    let (y, m, d) = to_ymd(day);
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn parse_iso(s: &str) -> Option<Day> {
    let p: Vec<i64> = s.split('-').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let [y, m, d] = p[..] else { return None };
    let day = from_ymd(y, m, d);
    ((1..=12).contains(&m) && to_ymd(day) == (y, m, d)).then_some(day)
}

/// 12/30/2026, as people read it here.
pub fn us(day: Day) -> String {
    let (y, m, d) = to_ymd(day);
    format!("{m:02}/{d:02}/{y}")
}

/// Weeks run Monday to Sunday.
pub fn week(day: Day) -> i64 {
    (day + 3).div_euclid(7)
}

pub fn week_start(week: i64) -> Day {
    week * 7 - 3
}

/// Three years on; 29 February becomes 1 March.
pub fn three_years(day: Day) -> Day {
    let (y, m, d) = to_ymd(day);
    from_ymd(y + 3, m, d)
}

/// "today", "in 5 days", "3 days ago"
pub fn away(day: Day, today: Day) -> String {
    match day - today {
        0 => "today".into(),
        1 => "tomorrow".into(),
        -1 => "yesterday".into(),
        n if n > 0 => format!("in {n} days"),
        n => format!("{} days ago", -n),
    }
}
