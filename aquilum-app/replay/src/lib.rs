//! Pure measurement and replay helpers for Milly.
//!
//! `stats` holds small numeric summary helpers used by frame metrics and the
//! memory probe; `replay` schedules deterministic scroll/fling/graph/focus
//! input scenarios and summarizes their frame cadence. CLI parsing, host
//! wiring and measurement scripts stay in `aquilum-native` / `scripts`.

pub mod metrics;
pub mod replay;
pub mod stats;
