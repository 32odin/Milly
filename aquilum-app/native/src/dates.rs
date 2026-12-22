//! Native locale adapter for the pure `milly-time` crate.

use chrono::{DateTime, Local};

use crate::i18n;

pub fn now_ms() -> i64 {
    milly_time::now_ms()
}

pub fn offset_seconds() -> i64 {
    milly_time::offset_seconds()
}

/// Local date/hour and fixed timezone offset captured once per render.
pub struct LocalClock {
    pub today: String,
    pub hour: u8,
    pub offset_minutes: i64,
}

pub fn local_clock() -> LocalClock {
    let now = Local::now();
    LocalClock {
        today: now.format("%Y-%m-%d").to_string(),
        hour: chrono::Timelike::hour(&now) as u8,
        offset_minutes: i64::from(now.offset().local_minus_utc() / 60),
    }
}

pub fn local(epoch_ms: u64) -> Option<DateTime<Local>> {
    milly_time::local(epoch_ms)
}

pub fn time(epoch_ms: u64) -> String {
    milly_time::time(epoch_ms, &i18n::current_language().time)
}

pub fn clock(seconds: f64) -> String {
    milly_time::clock(seconds)
}

pub fn day(epoch_ms: u64, with_year: bool) -> String {
    milly_time::day(epoch_ms, with_year, &i18n::current_language().time)
}

pub fn date_time(epoch_ms: u64) -> String {
    milly_time::date_time(epoch_ms, &i18n::current_language().time)
}
