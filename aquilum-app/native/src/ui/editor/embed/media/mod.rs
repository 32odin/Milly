mod controls;
mod format;
mod hit;
mod markdown;
mod paint;
mod view;

pub use format::{format, media_line};
pub use hit::{MediaHit, MediaOverlay};
pub use markdown::{EmbedLine, parse};
pub use paint::draw_image;
pub use view::MediaView;

use crate::ui::tokens::size;

const BUTTON: f64 = size::SIZE_24;
pub(super) const CAPTION_GAP: f64 = size::SPACE_6;
const BAR_PAD: f64 = size::SPACE_3;
const BAR_GAP: f64 = size::SPACE_4;
const SEPARATOR: f64 = size::BORDER_1;
const INSET: f64 = size::SPACE_8;
const PLAY: f64 = size::SIZE_56;
const HANDLE: f64 = size::SIZE_10;
const HANDLE_HIT: f64 = size::SPACE_8;
pub const MIN_WIDTH: f64 = size::SIZE_96;
const MIN_HEIGHT: f64 = size::SIZE_48;
const VIDEO_MIN_HEIGHT: f64 = size::SPACE_120;
pub const MIN_CROP: f64 = size::SPACE_5;
pub const FULL: [f64; 4] = [0.0, 0.0, 100.0, 100.0];
