//! The IV start date and time editor. It edits a website-format value "YYYY-MM-DDTHH:MM".

use icudrip_core::ivtime::{self, DateTime};

use crate::UiDateTime;

pub struct Editor {
    pub field: String,
    t: DateTime,
}

impl Editor {
    /// Starts from the field value, or from the current local time when the field is empty.
    pub fn open(field: &str, value: &str, now: DateTime) -> Editor {
        Editor {
            field: field.to_string(),
            t: ivtime::parse_start(value).unwrap_or(now),
        }
    }

    pub fn set_now(&mut self, now: DateTime) {
        self.t = now;
    }

    /// Changes one part by `delta`. Day, month, hour, and minute wrap inside their range.
    pub fn step(&mut self, part: &str, delta: i32) {
        let wrap = |v: u32, lo: u32, hi: u32| -> u32 {
            let span = (hi - lo + 1) as i64;
            (((v as i64 - lo as i64 + delta as i64) % span + span) % span) as u32 + lo
        };
        let t = &mut self.t;
        match part {
            "year" => t.year = (t.year + delta as i64).clamp(2000, 2100),
            "month" => t.month = wrap(t.month, 1, 12),
            "day" => t.day = wrap(t.day, 1, ivtime::days_in_month(t.year, t.month)),
            "hour" => t.hour = wrap(t.hour, 0, 23),
            "minute" => t.minute = wrap(t.minute, 0, 59),
            _ => {}
        }
        t.day = t.day.min(ivtime::days_in_month(t.year, t.month));
    }

    pub fn value(&self) -> String {
        let t = &self.t;
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}",
            t.year, t.month, t.day, t.hour, t.minute
        )
    }

    pub fn ui(&self) -> UiDateTime {
        let t = &self.t;
        UiDateTime {
            year: t.year as i32,
            month: t.month as i32,
            day: t.day as i32,
            hour: t.hour as i32,
            minute: t.minute as i32,
            text: ivtime::format_start(t).into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(v: &str) -> Editor {
        Editor::open(
            "ivStart",
            v,
            ivtime::parse_start("2026-01-01T00:00").unwrap(),
        )
    }

    #[test]
    fn steps_wrap_and_keep_a_valid_date() {
        let mut e = at("2024-01-31T23:59");
        e.step("month", 1);
        assert_eq!(e.value(), "2024-02-29T23:59");
        e.step("minute", 1);
        assert_eq!(e.value(), "2024-02-29T23:00");
        e.step("hour", 1);
        assert_eq!(e.value(), "2024-02-29T00:00");
        e.step("year", 1);
        assert_eq!(e.value(), "2025-02-28T00:00");
        e.step("day", 1);
        assert_eq!(e.value(), "2025-02-01T00:00");
        e.step("day", -1);
        assert_eq!(e.value(), "2025-02-28T00:00");
    }

    #[test]
    fn empty_value_starts_at_now() {
        assert_eq!(at("").value(), "2026-01-01T00:00");
        assert_eq!(
            at("2026-10-12T10:17").ui().text.as_str(),
            "Mon 12 Oct 2026, 10:17 AM"
        );
    }
}
