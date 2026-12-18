//! Pure date, time and template placeholders for Milly.
//!
//! The crate owns localized month/weekday names, date/time formatting and the
//! `{{date}}` / `{{time}}` template syntax. It depends only on `chrono`; the
//! current UI language and system clock callers stay in the host.

pub mod calendar;
mod dates;
mod placeholders;

pub use dates::{clock, date_time, day, local, now_ms, offset_seconds, time};
pub use placeholders::apply_placeholders;
