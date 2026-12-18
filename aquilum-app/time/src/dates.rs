use chrono::{DateTime, Datelike, Local, TimeZone, Timelike};

use crate::calendar::{EN, RU};

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or_default()
}

pub fn offset_seconds() -> i64 {
    i64::from(Local::now().offset().local_minus_utc())
}

pub fn local(epoch_ms: u64) -> Option<DateTime<Local>> {
    Local.timestamp_millis_opt(epoch_ms as i64).single()
}

pub fn time(epoch_ms: u64, russian: bool) -> String {
    let Some(at) = local(epoch_ms) else {
        return String::new();
    };
    if russian {
        format!("{:02}:{:02}", at.hour(), at.minute())
    } else {
        let (pm, hour) = at.hour12();
        format!(
            "{:02}:{:02} {}",
            hour,
            at.minute(),
            if pm { "PM" } else { "AM" }
        )
    }
}

pub fn clock(seconds: f64) -> String {
    let whole = seconds.max(0.0) as u64;
    let (hours, minutes, seconds) = (whole / 3600, whole / 60 % 60, whole % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

pub fn day(epoch_ms: u64, with_year: bool, russian: bool) -> String {
    let Some(at) = local(epoch_ms) else {
        return String::new();
    };
    let month = at.month0() as usize;
    match (russian, with_year) {
        (true, false) => format!("{} {}", at.day(), RU.months_of[month]),
        (true, true) => format!("{} {} {} г.", at.day(), RU.months_of[month], at.year()),
        (false, false) => format!("{} {}", EN.months[month], at.day()),
        (false, true) => format!("{} {}, {}", EN.months[month], at.day(), at.year()),
    }
}

pub fn date_time(epoch_ms: u64, russian: bool) -> String {
    if local(epoch_ms).is_none() {
        return String::new();
    }
    let joint = if russian { " в " } else { " at " };
    format!(
        "{}{joint}{}",
        day(epoch_ms, false, russian),
        time(epoch_ms, russian)
    )
}

#[cfg(test)]
mod tests {
    use chrono::{Local, TimeZone};

    use super::*;

    fn local_ms() -> u64 {
        Local
            .with_ymd_and_hms(2026, 10, 11, 9, 5, 7)
            .single()
            .expect("local time")
            .timestamp_millis() as u64
    }

    #[test]
    fn clock_formats_minutes_and_hours() {
        assert_eq!(clock(-5.0), "0:00");
        assert_eq!(clock(65.0), "1:05");
        assert_eq!(clock(3723.0), "1:02:03");
    }

    #[test]
    fn day_and_time_follow_the_requested_language() {
        let at = local_ms();
        assert_eq!(day(at, false, true), "11 октября");
        assert_eq!(day(at, true, true), "11 октября 2026 г.");
        assert_eq!(day(at, false, false), "October 11");
        assert_eq!(day(at, true, false), "October 11, 2026");
        assert_eq!(time(at, true), "09:05");
        assert_eq!(time(at, false), "09:05 AM");
        assert_eq!(date_time(at, true), "11 октября в 09:05");
        assert_eq!(date_time(at, false), "October 11 at 09:05 AM");
    }
}
