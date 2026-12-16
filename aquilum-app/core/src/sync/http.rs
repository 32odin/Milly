//! Thin adapter: HTTP retry/dialect transport lives in `milly-sync`.

pub use milly_sync::http::{Body, Dialect, FIRST_PAUSE, Http, copy, json};
