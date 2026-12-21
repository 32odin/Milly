use chrono::{DateTime, Datelike, Local, TimeZone, Timelike};

use crate::locale::Locale;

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

pub fn time(epoch_ms: u64, locale: &Locale) -> String {
    let Some(at) = local(epoch_ms) else {
        return String::new();
    };
    if locale.time_24h {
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

pub fn day(epoch_ms: u64, with_year: bool, locale: &Locale) -> String {
    let Some(at) = local(epoch_ms) else {
        return String::new();
    };
    let month = at.month0() as usize;
    let names = locale.names;
    let month_name = if locale.genitive_after_day {
        names.months_of[month]
    } else {
        names.months[month]
    };
    let date = if locale.day_first {
        format!("{} {month_name}", at.day())
    } else {
        format!("{month_name} {}", at.day())
    };
    if with_year {
        format!(
            "{date}{}{}{}",
            locale.year_separator,
            at.year(),
            locale.year_suffix
        )
    } else {
        date
    }
}

pub fn date_time(epoch_ms: u64, locale: &Locale) -> String {
    if local(epoch_ms).is_none() {
        return String::new();
    }
    format!(
        "{}{}{}",
        day(epoch_ms, false, locale),
        locale.date_connector,
        time(epoch_ms, locale)
    )
}

#[cfg(test)]
mod tests {
    use chrono::{Local, TimeZone};

    use super::*;
    use crate::calendar::Names;
    use crate::locale::{ENGLISH, Meridiem, Ordinal, RUSSIAN};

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
        assert_eq!(day(at, false, &RUSSIAN), "11 октября");
        assert_eq!(day(at, true, &RUSSIAN), "11 октября 2026 г.");
        assert_eq!(day(at, false, &ENGLISH), "October 11");
        assert_eq!(day(at, true, &ENGLISH), "October 11, 2026");
        assert_eq!(time(at, &RUSSIAN), "09:05");
        assert_eq!(time(at, &ENGLISH), "09:05 AM");
        assert_eq!(date_time(at, &RUSSIAN), "11 октября в 09:05");
        assert_eq!(date_time(at, &ENGLISH), "October 11 at 09:05 AM");
    }

    #[test]
    fn a_new_locale_is_only_data() {
        const NAMES: Names = Names {
            months: [
                "Januar",
                "Februar",
                "März",
                "April",
                "Mai",
                "Juni",
                "Juli",
                "August",
                "September",
                "Oktober",
                "November",
                "Dezember",
            ],
            months_of: [
                "Januar",
                "Februar",
                "März",
                "April",
                "Mai",
                "Juni",
                "Juli",
                "August",
                "September",
                "Oktober",
                "November",
                "Dezember",
            ],
            months_short: [
                "Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez",
            ],
            months_short_of: [
                "Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez",
            ],
            weekdays: [
                "Montag",
                "Dienstag",
                "Mittwoch",
                "Donnerstag",
                "Freitag",
                "Samstag",
                "Sonntag",
            ],
            weekdays_short: ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"],
            weekdays_min: ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"],
        };
        let german = Locale {
            names: &NAMES,
            time_24h: true,
            day_first: true,
            genitive_after_day: false,
            year_separator: " ",
            year_suffix: "",
            date_connector: " um ",
            ordinal: Ordinal::Dot,
            meridiem: Meridiem::English,
        };
        let at = local_ms();
        assert_eq!(day(at, false, &german), "11 Oktober");
        assert_eq!(day(at, true, &german), "11 Oktober 2026");
        assert_eq!(date_time(at, &german), "11 Oktober um 09:05");
    }
}
