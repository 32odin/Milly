//! Pure date, time and template placeholders for Milly.
//!
//! The crate owns localized month/weekday names, date/time formatting and the
//! `{{date}}` / `{{time}}` template syntax. Formatters take a data-driven
//! `Locale`; the UI language registry and system clock callers stay in the host.

pub mod calendar;
mod dates;
mod locale;
mod placeholders;

pub use dates::{clock, date_time, day, local, now_ms, offset_seconds, time};
pub use locale::{ENGLISH, Locale, Meridiem, Ordinal, RUSSIAN};
pub use placeholders::apply_placeholders;
