use std::cell::Cell;

use milly_sync::time::from_civil_at;
pub use milly_sync::time::{days_from_civil, days_in_month, parse_at, to_civil_at};

thread_local! {
    static LOCAL_OFFSET: Cell<i64> = const { Cell::new(0) };
    static NOW_USED: Cell<bool> = const { Cell::new(false) };
}

pub fn set_local_offset(seconds: i64) {
    LOCAL_OFFSET.with(|offset| offset.set(seconds));
}

fn local_offset() -> i64 {
    LOCAL_OFFSET.with(Cell::get)
}

pub fn parse(value: &str) -> Option<i64> {
    parse_at(value, local_offset())
}

pub fn to_civil(nanos: i64) -> (i64, i64, i64, i64) {
    to_civil_at(nanos, local_offset())
}

pub fn from_civil(year: i64, month: i64, day: i64, seconds: i64) -> i64 {
    from_civil_at(year, month, day, seconds, local_offset())
}

#[cfg(test)]
fn start_of_day_at(nanos: i64, offset: i64) -> i64 {
    let (year, month, day, _) = to_civil_at(nanos, offset);
    (days_from_civil(year, month, day) * 86_400 - offset) * 1_000_000_000
}

pub fn take_now_used() -> bool {
    NOW_USED.with(|used| used.replace(false))
}

pub fn now() -> i64 {
    NOW_USED.with(|used| used.set(true));
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as i64)
        .unwrap_or(0)
}

pub fn start_of_day(nanos: i64) -> i64 {
    let (year, month, day, _) = to_civil(nanos);
    from_civil(year, month, day, 0)
}

pub fn weekday(nanos: i64) -> i64 {
    let day = (nanos.div_euclid(1_000_000_000) + local_offset()).div_euclid(86_400);
    (day + 3).rem_euclid(7) + 1
}

pub fn format(nanos: i64) -> String {
    let (year, month, date, inside) = to_civil(nanos);
    let hour = inside / 3600;
    let minute = (inside % 3600) / 60;
    if hour == 0 && minute == 0 {
        format!("{year:04}-{month:02}-{date:02}")
    } else {
        format!("{year:04}-{month:02}-{date:02} {hour:02}:{minute:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::{format, parse};

    const DAY: i64 = 86_400 * 1_000_000_000;

    #[test]
    fn a_time_zone_shifts_the_civil_day_but_not_the_moment() {
        let offset = 7 * 3600;
        let midnight = super::parse_at("2026-09-20", offset).expect("date");
        let expected = (super::days_from_civil(2026, 9, 19) * 86_400 + 17 * 3600) * 1_000_000_000;
        assert_eq!(midnight, expected);

        let evening = super::parse_at("2026-09-20 22:35", offset).expect("datetime");
        let (year, month, day, inside) = super::to_civil_at(evening, offset);
        assert_eq!((year, month, day), (2026, 9, 20));
        assert_eq!(inside, 22 * 3600 + 35 * 60);
        assert_eq!(super::start_of_day_at(evening, offset), midnight);
    }

    #[test]
    fn the_epoch_itself_is_day_zero() {
        assert_eq!(parse("1970-01-01"), Some(0));
    }

    #[test]
    fn an_iso_date_counts_days_forward() {
        assert_eq!(parse("1970-01-02"), Some(DAY));
    }

    #[test]
    fn a_year_last_date_reads_the_day_first() {
        assert_eq!(parse("07-10-2024"), parse("2024-10-07"));
    }

    #[test]
    fn dots_separate_a_year_last_date_too() {
        assert_eq!(parse("07.10.2024"), parse("2024-10-07"));
    }

    #[test]
    fn a_time_adds_seconds_to_the_day() {
        let day = parse("2024-10-07").expect("date");
        assert_eq!(parse("2024-10-07 17:17"), Some(day + 17 * 3600 * 1_000_000_000 + 17 * 60 * 1_000_000_000));
        assert_eq!(parse("2024-10-07T17:17:05"), Some(day + (17 * 3600 + 17 * 60 + 5) * 1_000_000_000));
    }

    #[test]
    fn a_leap_day_is_a_real_day_and_a_missing_one_is_not() {
        assert!(parse("2024-02-29").is_some());
        assert!(parse("2023-02-29").is_none());
    }

    #[test]
    fn formatting_is_the_exact_inverse_of_parsing() {
        for text in ["1970-01-01", "2024-10-07", "2024-02-29", "1900-03-01"] {
            assert_eq!(format(parse(text).expect(text)), text);
        }
        assert_eq!(format(parse("2024-10-07 17:17").unwrap()), "2024-10-07 17:17");
    }

    #[test]
    fn an_ambiguous_or_broken_value_is_refused() {
        assert!(parse("10/07/2024").is_none());
        assert!(parse("2024-13-01").is_none());
        assert!(parse("07-10-24").is_none());
        assert!(parse("not a date").is_none());
        assert!(parse("").is_none());
    }

    #[test]
    fn a_broken_time_does_not_lose_the_date() {
        assert_eq!(parse("2024-10-07 99:99"), parse("2024-10-07"));
    }
}
