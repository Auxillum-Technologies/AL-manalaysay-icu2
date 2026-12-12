//! The IV end time (website `iv-end-time.js`).
//!
//! The website assumes Philippine time (UTC+8), which has no daylight saving time. So the
//! end time is the start time plus the run time on the calendar, with no time zone rules.

use crate::js;

const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// The largest time that a JavaScript Date can hold: 8.64e15 ms from 1970.
const MAX_JS_MINUTES: i64 = 8_640_000_000_000_000 / 60_000;

/// A local date and time, to the minute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateTime {
    pub year: i64,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
}

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

/// Days in a month of the proleptic Gregorian calendar.
pub fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if is_leap(y) => 29,
        _ => 28,
    }
}

/// Days from 1970-01-01 to the date (proleptic Gregorian calendar).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = m as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The date of a day number from 1970-01-01.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

impl DateTime {
    fn minutes(&self) -> i64 {
        days_from_civil(self.year, self.month, self.day) * 1440
            + self.hour as i64 * 60
            + self.minute as i64
    }

    fn from_minutes(t: i64) -> DateTime {
        let (year, month, day) = civil_from_days(t.div_euclid(1440));
        let m = t.rem_euclid(1440);
        DateTime {
            year,
            month,
            day,
            hour: (m / 60) as u32,
            minute: (m % 60) as u32,
        }
    }

    /// The day of the week: 0 is Sunday. 1970-01-01 was a Thursday.
    pub fn weekday(&self) -> usize {
        (days_from_civil(self.year, self.month, self.day) + 4).rem_euclid(7) as usize
    }

    /// The input text "YYYY-MM-DDTHH:MM".
    pub fn to_input(&self) -> String {
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute
        )
    }
}

/// `parseStart(value)`: a "YYYY-MM-DDTHH:MM" text, or None when it is not a real date and time.
pub fn parse_start(value: &str) -> Option<DateTime> {
    let b = value.as_bytes();
    let digits = |r: std::ops::Range<usize>| -> Option<i64> {
        let s = value.get(r)?;
        if s.bytes().all(|c| c.is_ascii_digit()) {
            s.parse().ok()
        } else {
            None
        }
    };
    if b.len() != 16 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' {
        return None;
    }
    let (year, month, day) = (digits(0..4)?, digits(5..7)? as u32, digits(8..10)? as u32);
    let (hour, minute) = (digits(11..13)? as u32, digits(14..16)? as u32);
    // new Date(year, ...) reads a year below 100 as 1900 + year, so the website rejects it.
    if year < 100
        || !(1..=12).contains(&month)
        || day < 1
        || day > days_in_month(year, month)
        || hour > 23
        || minute > 59
    {
        return None;
    }
    Some(DateTime {
        year,
        month,
        day,
        hour,
        minute,
    })
}

/// `computeIvEndTime(startValue, runHours)`: None when an input is not valid.
pub fn compute_end(start: &str, run_hours: f64) -> Option<DateTime> {
    let start = parse_start(start)?;
    if !run_hours.is_finite() || run_hours < 0.0 {
        return None;
    }
    let run_minutes = js::round(run_hours * 60.0);
    // Outside the JavaScript Date range the website shows an invalid date. The app shows no end time.
    let start_minutes = start.minutes();
    let max_add = (MAX_JS_MINUTES - start_minutes) as f64;
    if run_minutes > max_add {
        return None;
    }
    Some(DateTime::from_minutes(start_minutes + run_minutes as i64))
}

/// `formatIvEndTime(date)`: for example "Mon 13 Oct, 2:30 PM".
/// The start time as the app shows it, for example "Mon 12 Oct 2026, 10:17 AM".
pub fn format_start(t: &DateTime) -> String {
    let h12 = if t.hour.is_multiple_of(12) {
        12
    } else {
        t.hour % 12
    };
    let period = if t.hour >= 12 { "PM" } else { "AM" };
    format!(
        "{} {} {} {}, {}:{:02} {}",
        DAYS[t.weekday()],
        t.day,
        MONTHS[(t.month - 1) as usize],
        t.year,
        h12,
        t.minute,
        period
    )
}

pub fn format_end(t: &DateTime) -> String {
    let h12 = if t.hour.is_multiple_of(12) {
        12
    } else {
        t.hour % 12
    };
    let period = if t.hour >= 12 { "PM" } else { "AM" };
    format!(
        "{} {} {}, {}:{:02} {}",
        DAYS[t.weekday()],
        t.day,
        MONTHS[(t.month - 1) as usize],
        h12,
        t.minute,
        period
    )
}

/// The end time text, or None when the start time or the run time is not valid.
pub fn end_text(start: &str, run_hours: f64) -> Option<String> {
    compute_end(start, run_hours).map(|t| format_end(&t))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected values from the website iv-end-time.js, run in node with TZ=Asia/Manila.
    #[test]
    fn end_time_examples() {
        assert_eq!(
            end_text("2026-10-12T10:17", 4.0).as_deref(),
            Some("Mon 12 Oct, 2:17 PM")
        );
        assert_eq!(
            end_text("2026-10-12T22:00", 3.5).as_deref(),
            Some("Tue 13 Oct, 1:30 AM")
        );
        assert_eq!(
            end_text("2024-02-28T23:30", 1.0).as_deref(),
            Some("Thu 29 Feb, 12:30 AM")
        );
        assert_eq!(
            end_text("2026-12-31T23:59", 0.02).as_deref(),
            Some("Fri 1 Jan, 12:00 AM")
        );
    }

    #[test]
    fn invalid_inputs_give_no_end_time() {
        assert!(end_text("", 4.0).is_none());
        assert!(end_text("2026-02-31T10:00", 4.0).is_none());
        assert!(end_text("2026-10-12T24:00", 4.0).is_none());
        assert!(end_text("0099-10-12T10:00", 4.0).is_none());
        assert!(end_text("2026-10-12T10:17", -1.0).is_none());
        assert!(end_text("2026-10-12T10:17", f64::INFINITY).is_none());
    }
}
