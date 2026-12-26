//! Shared proportions and card metrics for inline and display math.

use crate::ui::tokens::size;

pub(super) const SCALE: f64 = 1.21;
pub(super) const STROKE: f64 = 0.0375;
pub(super) const TOLERANCE: f64 = 0.1;
pub(super) const MIN_SCALE: f64 = 0.72;

pub(super) const PAD_X: f64 = size::SPACE_24;
pub(super) const PAD_Y: f64 = size::SPACE_20;
pub(super) const MIN_PAD_X: f64 = size::SPACE_8;
pub(super) const PAD_FIT: f64 = 0.08;
