//! Scalar types: `number` and `date` (`spec/02` 3.1, `spec/04` 2.3). One parser each.

use std::cmp::Ordering;

/// A finite decimal written in JSON number grammar (`1_000`, `0x10`, `NaN`, `Inf` are errors).
pub fn parse_number(s: &str) -> Option<f64> {
    let b = s.as_bytes();
    let mut i = 0;
    if b.first() == Some(&b'-') {
        i += 1;
    }
    let int_start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let int_len = i - int_start;
    if int_len == 0 || (int_len > 1 && b[int_start] == b'0') {
        return None;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        let f = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == f {
            return None;
        }
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let e = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == e {
            return None;
        }
    }
    if i != b.len() {
        return None;
    }
    s.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// The largest integer every JSON reader holds exactly (2^53, `D119`).
pub const MAX_EXACT_INTEGER: f64 = 9_007_199_254_740_992.0;

/// Whether a number literal is an integer too large to hold exactly (`D119`): `type-mismatch`.
pub fn integer_too_large(text: &str, v: f64) -> bool {
    !text.contains(['.', 'e', 'E']) && v.abs() > MAX_EXACT_INTEGER
}

/// A JSON number for a parsed `number` value: integers stay integers.
pub fn number_json(v: f64) -> serde_json::Value {
    if v.fract() == 0.0 && v.abs() <= MAX_EXACT_INTEGER {
        serde_json::Value::from(v as i64)
    } else {
        serde_json::Number::from_f64(v).map(serde_json::Value::Number).unwrap_or(serde_json::Value::Null)
    }
}

/// A `date` value: a date, a local date-time, or a date-time with an offset.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DateVal {
    Date(jiff::civil::Date),
    Local(jiff::civil::DateTime),
    /// Absolute instant plus the written local date (for date-only comparisons).
    Offset(jiff::Timestamp, jiff::civil::DateTime),
}

/// `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM[:SS[.fff]][Z|±HH:MM]` (`spec/02` 3.1).
pub fn parse_date(s: &str) -> Option<DateVal> {
    let b = s.as_bytes();
    let digits = |r: std::ops::Range<usize>| r.end <= b.len() && b[r].iter().all(u8::is_ascii_digit);
    if b.len() < 10 || !digits(0..4) || b[4] != b'-' || !digits(5..7) || b[7] != b'-' || !digits(8..10) {
        return None;
    }
    let num = |r: std::ops::Range<usize>| s[r].parse::<i32>().ok();
    let date = jiff::civil::Date::new(num(0..4)? as i16, num(5..7)? as i8, num(8..10)? as i8).ok()?;
    if b.len() == 10 {
        return Some(DateVal::Date(date));
    }
    if b[10] != b'T' || b.len() < 16 || !digits(11..13) || b[13] != b':' || !digits(14..16) {
        return None;
    }
    let (hh, mm) = (num(11..13)?, num(14..16)?);
    let mut i = 16;
    let mut ss = 0;
    let mut nanos = 0i32;
    if i < b.len() && b[i] == b':' {
        if !digits(i + 1..i + 3) {
            return None;
        }
        ss = num(i + 1..i + 3)?;
        i += 3;
        if i < b.len() && b[i] == b'.' {
            let f = i + 1;
            let mut j = f;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            if j == f || j - f > 9 {
                return None;
            }
            let frac = &s[f..j];
            nanos = format!("{frac:0<9}").parse().ok()?;
            i = j;
        }
    }
    let time = jiff::civil::Time::new(hh as i8, mm as i8, ss as i8, nanos).ok()?;
    let local = jiff::civil::DateTime::from_parts(date, time);
    if i == b.len() {
        return Some(DateVal::Local(local));
    }
    let offset_secs = if &s[i..] == "Z" {
        0
    } else {
        let sign = match b[i] {
            b'+' => 1,
            b'-' => -1,
            _ => return None,
        };
        if b.len() != i + 6 || !digits(i + 1..i + 3) || b[i + 3] != b':' || !digits(i + 4..i + 6) {
            return None;
        }
        let (oh, om) = (num(i + 1..i + 3)?, num(i + 4..i + 6)?);
        if oh > 23 || om > 59 {
            return None;
        }
        sign * (oh * 3600 + om * 60)
    };
    let offset = jiff::tz::Offset::from_seconds(offset_secs).ok()?;
    let ts = offset.to_timestamp(local).ok()?;
    Some(DateVal::Offset(ts, local))
}

/// Compare two dates (`spec/04` 2.3). `None` when they cannot be compared
/// (one has an offset and the other is a local date-time).
pub fn compare_dates(a: &DateVal, b: &DateVal) -> Option<Ordering> {
    use DateVal::*;
    let date_of = |d: &DateVal| match d {
        Date(d) => *d,
        Local(dt) | Offset(_, dt) => dt.date(),
    };
    match (a, b) {
        (Date(_), _) | (_, Date(_)) => Some(date_of(a).cmp(&date_of(b))),
        (Local(x), Local(y)) => Some(x.cmp(y)),
        (Offset(x, _), Offset(y, _)) => Some(x.cmp(y)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        for ok in ["0", "-1", "12.5", "1e3", "1.5E-2", "2000000"] {
            assert!(parse_number(ok).is_some(), "{ok}");
        }
        for bad in ["01", "1_000", "0x10", "NaN", "Inf", "+1", "1.", ".5", "", "1e"] {
            assert!(parse_number(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn dates() {
        for ok in ["2026-12-15", "2026-12-15T10:00", "2026-12-15T10:00:05", "2026-12-15T10:00:05.123Z", "2026-12-15T10:00+09:00"] {
            assert!(parse_date(ok).is_some(), "{ok}");
        }
        for bad in ["2026-12", "2026-12-15 10:00", "2026-13-01", "2026-02-30", "20261215", "2026-12-15T10"] {
            assert!(parse_date(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn date_comparison_rules() {
        let d = |s| parse_date(s).expect("date");
        assert_eq!(compare_dates(&d("2026-05-03T10:00"), &d("2026-05-03")), Some(Ordering::Equal));
        assert_eq!(compare_dates(&d("2026-05-03T10:00+09:00"), &d("2026-05-03T01:00Z")), Some(Ordering::Equal));
        assert_eq!(compare_dates(&d("2026-05-03T10:00+09:00"), &d("2026-05-03T10:00")), None);
    }
}
