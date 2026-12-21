//! Data-driven date/time locale descriptor.
//!
//! The formatter only reads these fields; adding a language means supplying
//! another `Locale` value from the caller's registry instead of changing the
//! date or placeholder code.

use crate::calendar::{EN, Names, RU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ordinal {
    Russian,
    English,
    Dot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meridiem {
    Russian,
    English,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Locale {
    pub names: &'static Names,
    pub time_24h: bool,
    pub day_first: bool,
    pub genitive_after_day: bool,
    pub year_separator: &'static str,
    pub year_suffix: &'static str,
    pub date_connector: &'static str,
    pub ordinal: Ordinal,
    pub meridiem: Meridiem,
}

pub const RUSSIAN: Locale = Locale {
    names: &RU,
    time_24h: true,
    day_first: true,
    genitive_after_day: true,
    year_separator: " ",
    year_suffix: " г.",
    date_connector: " в ",
    ordinal: Ordinal::Russian,
    meridiem: Meridiem::Russian,
};

pub const ENGLISH: Locale = Locale {
    names: &EN,
    time_24h: false,
    day_first: false,
    genitive_after_day: false,
    year_separator: ", ",
    year_suffix: "",
    date_connector: " at ",
    ordinal: Ordinal::English,
    meridiem: Meridiem::English,
};
