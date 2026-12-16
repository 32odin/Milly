//! Sync progress/stop observation contract shared by orchestration and halt wrappers.

use crate::{Large, Progress, Size};

pub trait Watch: Sync {
    fn measured(&self, large: Vec<Large>, size: Size);
    fn progress(&self, progress: Progress);
    fn stopped(&self) -> bool;
}
