//! Gantt chart parser and date helpers for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{Direction, FamilyModel, Gantt, GanttMarker, GanttTask, Scene, SourceMap};

const WEEKDAYS: [&str; 7] = [
    "sunday",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
];

fn unquote(text: &str) -> String {
    let text = text.trim();
    if text.len() >= 2
        && ((text.starts_with('"') && text.ends_with('"'))
            || (text.starts_with('\'') && text.ends_with('\'')))
    {
        text[1..text.len() - 1].to_owned()
    } else {
        text.to_owned()
    }
}

pub(crate) fn gantt_weekday(day: f64) -> u8 {
    ((day.floor() as i64 + 4).rem_euclid(7)) as u8
}

pub(crate) fn is_excluded_day(
    day: f64,
    excluded_dates: &[f64],
    excluded_weekdays: &[u8],
    exclude_weekends: bool,
    weekend_friday: bool,
) -> bool {
    let floor = day.floor();
    if excluded_dates
        .iter()
        .any(|excluded| (excluded.floor() - floor).abs() < 0.5)
    {
        return true;
    }
    let weekday = gantt_weekday(floor);
    if excluded_weekdays.contains(&weekday) {
        return true;
    }
    if exclude_weekends {
        if weekend_friday {
            weekday == 5 || weekday == 6
        } else {
            weekday == 6 || weekday == 0
        }
    } else {
        false
    }
}

fn parse_digits(chars: &[char], at: &mut usize, min: usize, max: usize) -> Option<i32> {
    let start = *at;
    let mut end = start;
    while end < chars.len() && end - start < max && chars[end].is_ascii_digit() {
        end += 1;
    }
    if end - start < min {
        return None;
    }
    let text: String = chars[start..end].iter().collect();
    *at = end;
    text.parse::<i32>().ok()
}

fn starts_with(chars: &[char], at: usize, token: &str) -> bool {
    let token: Vec<char> = token.chars().collect();
    chars
        .get(at..at + token.len())
        .is_some_and(|slice| slice == token.as_slice())
}

/// Parses a datetime according to a Mermaid `dateFormat` pattern into days
/// since 1970-01-01 (fractional for time-of-day).
pub(crate) fn parse_gantt_datetime(text: &str, format: &str) -> Option<f64> {
    let format_chars: Vec<char> = format.chars().collect();
    let text_chars: Vec<char> = text.trim().chars().collect();
    let (mut fi, mut ti) = (0usize, 0usize);
    let (mut year, mut month, mut day) = (1970i32, 1i32, 1i32);
    let (mut hour, mut minute, mut second, mut millis) = (0i32, 0i32, 0i32, 0i32);
    let (mut has_date, mut has_time) = (false, false);
    let mut pm: Option<bool> = None;
    while fi < format_chars.len() {
        if starts_with(&format_chars, fi, "YYYY") {
            year = parse_digits(&text_chars, &mut ti, 4, 4)?;
            fi += 4;
            has_date = true;
        } else if starts_with(&format_chars, fi, "YY") {
            year = 2000 + parse_digits(&text_chars, &mut ti, 2, 2)?;
            fi += 2;
            has_date = true;
        } else if starts_with(&format_chars, fi, "MMMM") {
            let rest: String = text_chars[ti..].iter().collect();
            let lower = rest.to_ascii_lowercase();
            let names = [
                "january",
                "february",
                "march",
                "april",
                "may",
                "june",
                "july",
                "august",
                "september",
                "october",
                "november",
                "december",
            ];
            let index = names.iter().position(|name| lower.starts_with(name))?;
            month = index as i32 + 1;
            ti += names[index].len();
            fi += 4;
            has_date = true;
        } else if starts_with(&format_chars, fi, "MMM") {
            let rest: String = text_chars[ti..].iter().collect();
            let lower = rest.to_ascii_lowercase();
            let names = [
                "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
            ];
            let index = names.iter().position(|name| lower.starts_with(name))?;
            month = index as i32 + 1;
            ti += 3;
            fi += 3;
            has_date = true;
        } else if starts_with(&format_chars, fi, "MM") {
            month = parse_digits(&text_chars, &mut ti, 2, 2)?;
            fi += 2;
            has_date = true;
        } else if starts_with(&format_chars, fi, "M") {
            month = parse_digits(&text_chars, &mut ti, 1, 2)?;
            fi += 1;
            has_date = true;
        } else if starts_with(&format_chars, fi, "DD") {
            day = parse_digits(&text_chars, &mut ti, 2, 2)?;
            fi += 2;
            has_date = true;
        } else if starts_with(&format_chars, fi, "D") {
            day = parse_digits(&text_chars, &mut ti, 1, 2)?;
            fi += 1;
            has_date = true;
        } else if starts_with(&format_chars, fi, "HH") {
            hour = parse_digits(&text_chars, &mut ti, 2, 2)?;
            fi += 2;
            has_time = true;
        } else if starts_with(&format_chars, fi, "H") {
            hour = parse_digits(&text_chars, &mut ti, 1, 2)?;
            fi += 1;
            has_time = true;
        } else if starts_with(&format_chars, fi, "hh") {
            hour = parse_digits(&text_chars, &mut ti, 2, 2)?;
            fi += 2;
            has_time = true;
        } else if starts_with(&format_chars, fi, "h") {
            hour = parse_digits(&text_chars, &mut ti, 1, 2)?;
            fi += 1;
            has_time = true;
        } else if starts_with(&format_chars, fi, "mm") {
            minute = parse_digits(&text_chars, &mut ti, 2, 2)?;
            fi += 2;
            has_time = true;
        } else if starts_with(&format_chars, fi, "m") {
            minute = parse_digits(&text_chars, &mut ti, 1, 2)?;
            fi += 1;
            has_time = true;
        } else if starts_with(&format_chars, fi, "ss") {
            second = parse_digits(&text_chars, &mut ti, 2, 2)?;
            fi += 2;
            has_time = true;
        } else if starts_with(&format_chars, fi, "s") {
            second = parse_digits(&text_chars, &mut ti, 1, 2)?;
            fi += 1;
            has_time = true;
        } else if starts_with(&format_chars, fi, "SSS") {
            millis = parse_digits(&text_chars, &mut ti, 3, 3)?;
            fi += 3;
            has_time = true;
        } else if starts_with(&format_chars, fi, "SS") {
            millis = parse_digits(&text_chars, &mut ti, 2, 2)? * 10;
            fi += 2;
            has_time = true;
        } else if starts_with(&format_chars, fi, "S") {
            millis = parse_digits(&text_chars, &mut ti, 1, 1)? * 100;
            fi += 1;
            has_time = true;
        } else if starts_with(&format_chars, fi, "Q") {
            let quarter = parse_digits(&text_chars, &mut ti, 1, 1)?;
            month = (quarter - 1) * 3 + 1;
            fi += 1;
            has_date = true;
        } else if starts_with(&format_chars, fi, "A") || starts_with(&format_chars, fi, "a") {
            let rest: String = text_chars[ti..].iter().collect();
            let lower = rest.to_ascii_lowercase();
            if lower.starts_with("am") {
                pm = Some(false);
                ti += 2;
            } else if lower.starts_with("pm") {
                pm = Some(true);
                ti += 2;
            } else {
                return None;
            }
            fi += 1;
            has_time = true;
        } else {
            let literal = format_chars[fi];
            if literal == ' ' {
                while ti < text_chars.len() && text_chars[ti].is_whitespace() {
                    ti += 1;
                }
            } else if matches!(literal, '-' | '/' | '.') {
                if ti < text_chars.len() && matches!(text_chars[ti], '-' | '/' | '.') {
                    ti += 1;
                } else {
                    return None;
                }
            } else if ti < text_chars.len() && text_chars[ti] == literal {
                ti += 1;
            } else {
                return None;
            }
            fi += 1;
        }
    }
    if ti != text_chars.len() {
        return None;
    }
    let _ = has_time;
    if let Some(pm) = pm {
        if pm && hour < 12 {
            hour += 12;
        } else if !pm && hour == 12 {
            hour = 0;
        }
    }
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let date_days = if has_date {
        days_from_civil(year, month, day)
    } else {
        0.0
    };
    let fraction = hour as f64 / 24.0
        + minute as f64 / 1440.0
        + second as f64 / 86400.0
        + millis as f64 / 86_400_000.0;
    Some(date_days + fraction)
}

fn days_from_civil(year: i32, month: i32, day: i32) -> f64 {
    let y = year - i32::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    f64::from(era * 146_097 + doe - 719_468)
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let year = y + i64::from(m <= 2);
    (year as i32, m as u32, d as u32)
}

pub(crate) fn format_gantt_time(days: f64, format: &str) -> String {
    let floor = days.floor();
    let frac = (days - floor).max(0.0);
    let (year, month, day) = civil_from_days(floor as i64);
    let total_ms = (frac * 86_400_000.0).round() as i64;
    let hour = (total_ms / 3_600_000).clamp(0, 23);
    let minute = ((total_ms % 3_600_000) / 60_000).clamp(0, 59);
    let second = ((total_ms % 60_000) / 1000).clamp(0, 59);
    let millis = total_ms % 1000;
    let weekday = gantt_weekday(floor) as usize;
    let month_index = (month as usize).saturating_sub(1).min(11);
    let weekday_names = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let weekday_full = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    let month_names = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month_full = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let chars: Vec<char> = format.chars().collect();
    let mut out = String::new();
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index] != '%' || index + 1 >= chars.len() {
            out.push(chars[index]);
            index += 1;
            continue;
        }
        let spec = chars[index + 1];
        index += 2;
        match spec {
            'Y' => out.push_str(&format!("{year:04}")),
            'y' => out.push_str(&format!("{:02}", year.rem_euclid(100))),
            'm' => out.push_str(&format!("{month:02}")),
            'd' => out.push_str(&format!("{day:02}")),
            'e' => out.push_str(&format!("{day:2}")),
            'H' => out.push_str(&format!("{hour:02}")),
            'I' => {
                let hour12 = if hour % 12 == 0 { 12 } else { hour % 12 };
                out.push_str(&format!("{hour12:02}"));
            }
            'M' => out.push_str(&format!("{minute:02}")),
            'S' => out.push_str(&format!("{second:02}")),
            'L' => out.push_str(&format!("{millis:03}")),
            'p' => out.push_str(if hour < 12 { "AM" } else { "PM" }),
            'a' => out.push_str(weekday_names[weekday]),
            'A' => out.push_str(weekday_full[weekday]),
            'b' => out.push_str(month_names[month_index]),
            'B' => out.push_str(month_full[month_index]),
            'w' => out.push_str(&weekday.to_string()),
            'j' => {
                let start = days_from_civil(year, 1, 1);
                out.push_str(&format!("{:03}", (floor - start).round() as i64 + 1));
            }
            '%' => out.push('%'),
            other => {
                out.push('%');
                out.push(other);
            }
        }
    }
    out
}

pub(crate) fn gantt_step_days(count: f64, unit: &str) -> Option<f64> {
    let count = if count.is_finite() && count > 0.0 {
        count
    } else {
        1.0
    };
    let scale = match unit {
        "millisecond" | "milliseconds" | "ms" => 1.0 / 86_400_000.0,
        "second" | "seconds" | "s" => 1.0 / 86_400.0,
        "minute" | "minutes" | "m" => 1.0 / 1440.0,
        "hour" | "hours" | "h" => 1.0 / 24.0,
        "day" | "days" | "d" => 1.0,
        "week" | "weeks" | "w" => 7.0,
        "month" | "months" => 30.0,
        "year" | "years" | "y" => 365.0,
        _ => return None,
    };
    Some(count * scale)
}

fn parse_duration(text: &str) -> Option<f64> {
    let text = text.trim();
    let split = text
        .find(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == '+' || ch == '-'))
        .unwrap_or(text.len());
    if split == 0 || split >= text.len() {
        return None;
    }
    let number = text[..split].parse::<f64>().ok()?;
    if !number.is_finite() || number < 0.0 {
        return None;
    }
    let scale = match &text[split..] {
        "ms" => 1.0 / 86_400_000.0,
        "s" => 1.0 / 86_400.0,
        "m" => 1.0 / 1440.0,
        "h" => 1.0 / 24.0,
        "d" => 1.0,
        "w" => 7.0,
        "M" => 30.0,
        "y" => 365.0,
        _ => return None,
    };
    Some(number * scale)
}

struct RawTask {
    label: String,
    section: Option<usize>,
    items: Vec<String>,
    active: bool,
    done: bool,
    crit: bool,
    milestone: bool,
    marker: bool,
}

enum StartSpec {
    Date(f64),
    After(Vec<String>),
    Sequential,
}

enum EndSpec {
    Date(f64),
    Duration(f64),
    Until(Vec<String>),
}

fn parse_start_spec(text: &str, date_format: &str) -> StartSpec {
    let text = text.trim();
    if text.is_empty() {
        return StartSpec::Sequential;
    }
    if let Some(rest) = text
        .strip_prefix("after ")
        .or_else(|| text.strip_prefix("after\t"))
    {
        let refs: Vec<String> = rest.split_whitespace().map(str::to_owned).collect();
        return if refs.is_empty() {
            StartSpec::Sequential
        } else {
            StartSpec::After(refs)
        };
    }
    if let Some(date) = parse_gantt_datetime(text, date_format) {
        return StartSpec::Date(date);
    }
    StartSpec::Sequential
}

fn parse_end_spec(text: &str, date_format: &str) -> EndSpec {
    let text = text.trim();
    if let Some(rest) = text
        .strip_prefix("until ")
        .or_else(|| text.strip_prefix("until\t"))
    {
        let refs: Vec<String> = rest.split_whitespace().map(str::to_owned).collect();
        return if refs.is_empty() {
            EndSpec::Duration(0.0)
        } else {
            EndSpec::Until(refs)
        };
    }
    if let Some(date) = parse_gantt_datetime(text, date_format) {
        return EndSpec::Date(date);
    }
    EndSpec::Duration(parse_duration(text).unwrap_or(0.0))
}

fn working_day(
    day: f64,
    excluded_dates: &[f64],
    excluded_weekdays: &[u8],
    exclude_weekends: bool,
    weekend_friday: bool,
) -> f64 {
    if is_excluded_day(
        day,
        excluded_dates,
        excluded_weekdays,
        exclude_weekends,
        weekend_friday,
    ) {
        let floor = day.floor();
        let frac = day - floor;
        let mut next = floor + 1.0;
        while is_excluded_day(
            next,
            excluded_dates,
            excluded_weekdays,
            exclude_weekends,
            weekend_friday,
        ) {
            next += 1.0;
        }
        next + frac
    } else {
        day
    }
}

fn add_duration(
    start: f64,
    duration: f64,
    excluded_dates: &[f64],
    excluded_weekdays: &[u8],
    exclude_weekends: bool,
    weekend_friday: bool,
) -> f64 {
    if duration <= 0.0 {
        return start;
    }
    if !exclude_weekends && excluded_weekdays.is_empty() && excluded_dates.is_empty() {
        return start + duration;
    }
    let mut current = start;
    let mut remaining = duration;
    for _ in 0..200_000 {
        if remaining <= 1e-9 {
            break;
        }
        if remaining >= 1.0 {
            let mut next = current + 1.0;
            while is_excluded_day(
                next,
                excluded_dates,
                excluded_weekdays,
                exclude_weekends,
                weekend_friday,
            ) {
                next += 1.0;
            }
            current = next;
            remaining -= 1.0;
        } else {
            let next = current + remaining;
            if is_excluded_day(
                next,
                excluded_dates,
                excluded_weekdays,
                exclude_weekends,
                weekend_friday,
            ) {
                current = working_day(
                    next,
                    excluded_dates,
                    excluded_weekdays,
                    exclude_weekends,
                    weekend_friday,
                );
            } else {
                current = next;
            }
            remaining = 0.0;
        }
    }
    current
}

fn weekday_index(name: &str) -> Option<u8> {
    let name = name.trim().to_ascii_lowercase();
    WEEKDAYS
        .iter()
        .position(|day| *day == name)
        .map(|index| index as u8)
}

pub(crate) fn parse(source: &str) -> Option<Scene> {
    parse_map(source, &mut SourceMap::default())
}

pub(crate) fn parse_with_source(source: &str, map: &mut SourceMap) -> Option<Scene> {
    parse_map(source, map)
}

fn parse_map(source: &str, map: &mut SourceMap) -> Option<Scene> {
    let lines: Vec<&str> = source.lines().collect();
    let mut start = 0usize;
    let mut metadata = BTreeMap::new();
    let mut compact = false;
    let mut today_marker = true;
    if lines.first().map(|line| line.trim()) == Some("---")
        && let Some(end) = lines
            .iter()
            .skip(1)
            .position(|line| line.trim() == "---")
            .map(|at| at + 1)
    {
        for line in &lines[1..end] {
            if let Some((key, value)) = line.trim().split_once(':') {
                let key = key.trim();
                let value = unquote(value.trim());
                if key == "displayMode" {
                    compact = value.eq_ignore_ascii_case("compact");
                } else if key == "todayMarker" {
                    today_marker = !matches!(value.to_ascii_lowercase().as_str(), "off" | "false");
                } else if !key.is_empty() && !value.is_empty() && key != "config" {
                    metadata.insert(key.to_owned(), value);
                }
            }
        }
        start = end + 1;
    }
    let body = &lines[start..];
    let header_index = body.iter().position(|line| {
        let trimmed = line.trim();
        !trimmed.is_empty() && !trimmed.starts_with("%%")
    })?;
    if !body[header_index]
        .split_whitespace()
        .next()
        .is_some_and(|word| word.eq_ignore_ascii_case("gantt"))
    {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut date_format = "YYYY-MM-DD".to_owned();
    let mut axis_format: Option<String> = None;
    let mut tick_interval_raw: Option<String> = None;
    let mut weekday_raw: Option<String> = None;
    let mut raw_excludes: Vec<String> = Vec::new();
    let mut weekend_friday = false;
    let mut sections: Vec<String> = Vec::new();
    let mut current_section: Option<usize> = None;
    let mut raw_tasks: Vec<RawTask> = Vec::new();
    let mut in_accessibility_block = false;
    for (offset, line) in body[header_index + 1..].iter().enumerate() {
        let line_no = start + header_index + 1 + offset;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if in_accessibility_block {
            if trimmed.ends_with('}') {
                in_accessibility_block = false;
            }
            continue;
        }
        if trimmed.starts_with("%%{") {
            directives.push(trimmed.to_owned());
            continue;
        }
        if trimmed.starts_with("%%") {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("accTitle:") {
            metadata.insert("accTitle".to_owned(), unquote(rest.trim()));
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("accDescr:") {
            metadata.insert("accDescr".to_owned(), unquote(rest.trim()));
            continue;
        }
        if trimmed == "accDescr"
            || trimmed.starts_with("accDescr ")
            || trimmed.starts_with("accDescr{")
        {
            if trimmed.contains('{') && !trimmed.contains('}') {
                in_accessibility_block = true;
            }
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("title ")
            .or_else(|| trimmed.strip_prefix("title\t"))
        {
            title = Some(unquote(rest.trim()));
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("dateFormat ")
            .or_else(|| trimmed.strip_prefix("dateFormat\t"))
        {
            date_format = unquote(rest.trim());
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("axisFormat ")
            .or_else(|| trimmed.strip_prefix("axisFormat\t"))
        {
            axis_format = Some(unquote(rest.trim()));
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("tickInterval ")
            .or_else(|| trimmed.strip_prefix("tickInterval\t"))
        {
            tick_interval_raw = Some(rest.trim().to_owned());
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("weekday ")
            .or_else(|| trimmed.strip_prefix("weekday\t"))
        {
            weekday_raw = Some(rest.trim().to_owned());
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("weekend ")
            .or_else(|| trimmed.strip_prefix("weekend\t"))
        {
            weekend_friday = rest.trim().eq_ignore_ascii_case("friday");
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("excludes ")
            .or_else(|| trimmed.strip_prefix("excludes\t"))
        {
            raw_excludes.extend(rest.split_whitespace().map(str::to_owned));
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("section ")
            .or_else(|| trimmed.strip_prefix("section\t"))
        {
            sections.push(unquote(rest.trim()));
            map.sections.push(line_no);
            current_section = Some(sections.len() - 1);
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("todayMarker") {
            let value = rest.trim();
            if matches!(value.to_ascii_lowercase().as_str(), "off" | "false") {
                today_marker = false;
            }
            continue;
        }
        if trimmed.starts_with("click ") {
            continue;
        }
        let Some((label, meta)) = trimmed.split_once(':') else {
            continue;
        };
        let label = unquote(label.trim());
        if label.is_empty() {
            continue;
        }
        let mut items: Vec<String> = meta
            .split(',')
            .map(|item| item.trim().to_owned())
            .filter(|item| !item.is_empty())
            .collect();
        let mut active = false;
        let mut done = false;
        let mut crit = false;
        let mut milestone = false;
        let mut marker = false;
        while let Some(first) = items.first() {
            match first.to_ascii_lowercase().as_str() {
                "active" => {
                    active = true;
                    items.remove(0);
                }
                "done" => {
                    done = true;
                    items.remove(0);
                }
                "crit" => {
                    crit = true;
                    items.remove(0);
                }
                "milestone" => {
                    milestone = true;
                    items.remove(0);
                }
                "vert" => {
                    marker = true;
                    items.remove(0);
                }
                _ => break,
            }
        }
        raw_tasks.push(RawTask {
            label,
            section: current_section,
            items,
            active,
            done,
            crit,
            milestone,
            marker,
        });
        if marker {
            map.markers.push(line_no);
        } else {
            map.items.push(line_no);
        }
    }
    let mut excluded_dates: Vec<f64> = Vec::new();
    let mut excluded_weekdays: Vec<u8> = Vec::new();
    let mut exclude_weekends = false;
    for token in &raw_excludes {
        if token.eq_ignore_ascii_case("weekends") {
            exclude_weekends = true;
        } else if let Some(weekday) = weekday_index(token) {
            if !excluded_weekdays.contains(&weekday) {
                excluded_weekdays.push(weekday);
            }
        } else if let Some(date) = parse_gantt_datetime(token, &date_format) {
            excluded_dates.push(date.floor());
        }
    }
    let tick_interval = tick_interval_raw.and_then(|raw| {
        let raw = raw.trim();
        let split = raw
            .find(|ch: char| !(ch.is_ascii_digit() || ch == '.'))
            .unwrap_or(raw.len());
        if split == 0 || split >= raw.len() {
            return None;
        }
        let count = raw[..split].parse::<f64>().ok()?;
        let unit = raw[split..].to_owned();
        if gantt_step_days(count, &unit).is_some() {
            Some((count, unit))
        } else {
            None
        }
    });
    let weekday = weekday_raw.as_deref().and_then(weekday_index);
    let displays_date = date_format
        .chars()
        .any(|ch| matches!(ch, 'Y' | 'D' | 'Q' | 'M'));
    let displays_time = date_format
        .chars()
        .any(|ch| matches!(ch, 'H' | 'h' | 'm' | 's' | 'S'));
    let mut starts: Vec<Option<StartSpec>> = Vec::new();
    let mut ends: Vec<Option<EndSpec>> = Vec::new();
    let mut ids: Vec<Option<String>> = Vec::new();
    let mut seq_prev: Vec<Option<usize>> = Vec::new();
    let mut last_regular: Option<usize> = None;
    for raw in &raw_tasks {
        let (id, start_text, end_text) = match raw.items.len() {
            0 => (None, "", "1d"),
            1 => (None, "", raw.items[0].as_str()),
            2 => (None, raw.items[0].as_str(), raw.items[1].as_str()),
            _ => (
                {
                    let id = unquote(raw.items[0].trim());
                    (!id.is_empty()).then_some(id)
                },
                raw.items[1].as_str(),
                raw.items[2].as_str(),
            ),
        };
        ids.push(id);
        starts.push(Some(parse_start_spec(start_text, &date_format)));
        ends.push(Some(parse_end_spec(end_text, &date_format)));
        if raw.marker {
            seq_prev.push(last_regular);
        } else {
            seq_prev.push(last_regular);
            last_regular = Some(starts.len() - 1);
        }
    }
    let origin_date = starts
        .iter()
        .filter_map(|spec| match spec {
            Some(StartSpec::Date(value)) => Some(*value),
            _ => None,
        })
        .reduce(f64::min);
    let excludes_enabled = displays_date
        && (exclude_weekends || !excluded_weekdays.is_empty() || !excluded_dates.is_empty());
    let count = raw_tasks.len();
    let mut resolved_start: Vec<Option<f64>> = vec![None; count];
    let mut resolved_end: Vec<Option<f64>> = vec![None; count];
    for _ in 0..(count * 3 + 4) {
        let mut changed = false;
        for index in 0..count {
            if resolved_start[index].is_none() {
                let value = match starts[index].as_ref().unwrap() {
                    StartSpec::Date(value) => Some(*value),
                    StartSpec::After(refs) => {
                        let mut ends_found = Vec::new();
                        let mut pending = false;
                        for reference in refs {
                            if let Some(target) = ids
                                .iter()
                                .position(|id| id.as_deref() == Some(reference.as_str()))
                            {
                                match resolved_end[target] {
                                    Some(end) => ends_found.push(end),
                                    None => pending = true,
                                }
                            }
                        }
                        if pending || ends_found.is_empty() {
                            None
                        } else {
                            ends_found.into_iter().reduce(f64::max)
                        }
                    }
                    StartSpec::Sequential => match seq_prev[index] {
                        Some(previous) => resolved_end[previous],
                        None => Some(origin_date.unwrap_or(0.0)),
                    },
                };
                if let Some(value) = value {
                    let value = if excludes_enabled {
                        working_day(
                            value,
                            &excluded_dates,
                            &excluded_weekdays,
                            exclude_weekends,
                            weekend_friday,
                        )
                    } else {
                        value
                    };
                    resolved_start[index] = Some(value);
                    changed = true;
                }
            }
            if let Some(start) = resolved_start[index]
                && resolved_end[index].is_none()
            {
                let value = match ends[index].as_ref().unwrap() {
                    EndSpec::Date(value) => Some((*value).max(start)),
                    EndSpec::Duration(duration) => Some(if excludes_enabled {
                        add_duration(
                            start,
                            *duration,
                            &excluded_dates,
                            &excluded_weekdays,
                            exclude_weekends,
                            weekend_friday,
                        )
                    } else {
                        start + duration
                    }),
                    EndSpec::Until(refs) => {
                        let mut starts_found = Vec::new();
                        let mut pending = false;
                        for reference in refs {
                            if let Some(target) = ids
                                .iter()
                                .position(|id| id.as_deref() == Some(reference.as_str()))
                            {
                                match resolved_start[target] {
                                    Some(value) => starts_found.push(value),
                                    None => pending = true,
                                }
                            }
                        }
                        if pending || starts_found.is_empty() {
                            None
                        } else {
                            Some(
                                starts_found
                                    .into_iter()
                                    .reduce(f64::max)
                                    .unwrap_or(start)
                                    .max(start),
                            )
                        }
                    }
                };
                if let Some(value) = value {
                    resolved_end[index] = Some(value);
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let mut tasks = Vec::new();
    let mut markers = Vec::new();
    for (index, raw) in raw_tasks.iter().enumerate() {
        let start = resolved_start[index].unwrap_or(0.0);
        let end = resolved_end[index].unwrap_or(start);
        if raw.marker {
            markers.push(GanttMarker {
                label: raw.label.clone(),
                time: start,
            });
            continue;
        }
        tasks.push(GanttTask {
            id: ids[index].clone(),
            label: raw.label.clone(),
            section: raw.section,
            start,
            end: end.max(start),
            active: raw.active,
            done: raw.done,
            crit: raw.crit,
            milestone: raw.milestone,
        });
    }
    Some(Scene {
        family: "gantt".to_owned(),
        direction: Direction::LeftRight,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Gantt(Gantt {
            tasks,
            markers,
            sections,
            excluded_dates,
            excluded_weekdays,
            exclude_weekends,
            weekend_friday,
            date_format,
            axis_format,
            tick_interval,
            weekday,
            displays_date,
            displays_time,
            origin_date,
            compact,
            today_marker,
        })),
    })
}
