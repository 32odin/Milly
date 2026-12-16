//! Pure civil-date/time conversion helpers shared by sync providers and core.

const NANOS_PER_SECOND: i64 = 1_000_000_000;
const SECONDS_PER_DAY: i64 = 86_400;

pub fn parse_at(value: &str, offset: i64) -> Option<i64> {
    let mut parts = value.split(['T', ' ', 't']).filter(|part| !part.is_empty());
    let day = civil_day(parts.next()?)?;
    let seconds = parts.next().and_then(time_of_day).unwrap_or(0);
    Some((day * SECONDS_PER_DAY + seconds - offset) * NANOS_PER_SECOND)
}

fn civil_day(text: &str) -> Option<i64> {
    let separator = text.chars().find(|symbol| *symbol == '-' || *symbol == '.')?;
    let mut fields = text.split(separator);
    let first = fields.next()?;
    let second = number(fields.next()?)?;
    let third = fields.next()?;
    if fields.next().is_some() {
        return None;
    }
    let (year, month, day) = if first.len() == 4 {
        (number(first)?, second, number(third)?)
    } else if third.len() == 4 {
        (number(third)?, second, number(first)?)
    } else {
        return None;
    };
    if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return None;
    }
    Some(days_from_civil(year, month, day))
}

fn time_of_day(text: &str) -> Option<i64> {
    let mut fields = text.split(':');
    let hour = number(fields.next()?)?;
    let minute = number(fields.next()?)?;
    let second = fields.next().map(number).unwrap_or(Some(0))?;
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    Some(hour * 3600 + minute * 60 + second)
}

fn number(text: &str) -> Option<i64> {
    let digits = text.trim();
    if digits.is_empty() || !digits.bytes().all(|symbol| symbol.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

pub fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if leap(year) => 29,
        _ => 28,
    }
}

fn leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn to_civil_at(nanos: i64, offset: i64) -> (i64, i64, i64, i64) {
    let seconds = nanos.div_euclid(NANOS_PER_SECOND) + offset;
    let day = seconds.div_euclid(SECONDS_PER_DAY);
    let inside = seconds.rem_euclid(SECONDS_PER_DAY);
    let (year, month, date) = civil_from_days(day);
    (year, month, date, inside)
}

pub fn from_civil_at(year: i64, month: i64, day: i64, seconds: i64, offset: i64) -> i64 {
    (days_from_civil(year, month, day) * SECONDS_PER_DAY + seconds - offset) * NANOS_PER_SECOND
}

pub fn civil_from_days(day: i64) -> (i64, i64, i64) {
    let shifted = day + 719_468;
    let era = if shifted >= 0 { shifted } else { shifted - 146_096 } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let date = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    (if month <= 2 { year + 1 } else { year }, month, date)
}

pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let shifted = if month <= 2 { year - 1 } else { year };
    let era = if shifted >= 0 { shifted } else { shifted - 399 } / 400;
    let year_of_era = shifted - era * 400;
    let month_index = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_civil_round_trip() {
        let nanos = parse_at("2026-09-20 22:35", 7 * 3600).unwrap();
        assert_eq!(to_civil_at(nanos, 7 * 3600), (2026, 9, 20, 22 * 3600 + 35 * 60));
        assert_eq!(parse_at("1970-01-01", 0), Some(0));
        assert!(parse_at("2024-02-29", 0).is_some());
        assert_eq!(parse_at("2023-02-29", 0), None);
        assert_eq!(from_civil_at(2026, 9, 20, 22 * 3600 + 35 * 60, 7 * 3600), nanos);
    }
}
