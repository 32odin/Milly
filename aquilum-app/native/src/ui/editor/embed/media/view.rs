use std::path::PathBuf;

use masonry::core::BrushIndex;
use masonry::kurbo::{Point, Rect};
use masonry::parley::Layout;
use masonry::peniko::ImageBrush;

use super::super::metrics::{IMAGE_PAD_X, IMAGE_PAD_Y};
use super::{CAPTION_GAP, EmbedLine, FULL, METRICS, MIN_CROP, MediaHit};
use crate::ui::editor::resolve::{Fetch, Media};

pub struct MediaView {
    pub height: f64,
    pub line: EmbedLine,
    pub image: Option<ImageBrush>,
    pub video: bool,
    pub path: Option<PathBuf>,
    pub frame: Rect,
    pub room: f64,
    pub(super) caption: Option<Layout<BrushIndex>>,
    uncropped: bool,
}

impl MediaView {
    pub fn new(
        fetched: &Fetch<Media>,
        line: EmbedLine,
        caption: Option<Layout<BrushIndex>>,
        available: f64,
        uncropped: bool,
    ) -> MediaView {
        let (image, natural, video, path) = match fetched {
            Fetch::Ready(media) => (media.image.clone(), media.natural, media.video, media.path.clone()),
            Fetch::Pending if crate::images::kind(&line.src) == Some(crate::images::MediaKind::Video) => (None, (0, 0), true, None),
            _ => {
                let room = milly_editor_ui::media::layout::room(available, IMAGE_PAD_X);
                return MediaView { height: IMAGE_PAD_Y * 2.0, line, image: None, video: false, path: None, frame: Rect::ZERO, room, caption, uncropped };
            }
        };
        let metrics = milly_editor_ui::media::layout::Metrics { pad_x: IMAGE_PAD_X, pad_y: IMAGE_PAD_Y, caption_gap: CAPTION_GAP };
        let laid = milly_editor_ui::media::layout::frame(
            milly_editor_ui::media::layout::Input {
                image: image.is_some(),
                natural,
                video,
                width: line.params.width,
                height: line.params.height,
                align: line.params.align,
                crop: line.params.crop,
                uncropped,
            },
            available,
            caption.as_ref().map(|layout| f64::from(layout.height())),
            metrics,
        );
        MediaView {
            height: laid.height,
            line,
            image,
            video,
            path,
            frame: laid.frame,
            room: laid.room,
            caption,
            uncropped,
        }
    }

    #[cfg(test)]
    pub(crate) fn caption_layout(&self) -> Option<&Layout<BrushIndex>> {
        self.caption.as_ref()
    }

    pub fn crop(&self) -> [f64; 4] {
        if self.uncropped { FULL } else { self.line.params.crop.unwrap_or(FULL) }
    }

    pub fn aspect(&self) -> f64 {
        self.frame.width() / self.frame.height().max(1.0)
    }

    pub fn min_width(&self) -> f64 {
        milly_editor_ui::media::overlay::min_width(self.frame, self.video, METRICS)
    }

    pub fn toolbar(&self) -> Rect {
        milly_editor_ui::media::overlay::toolbar(self.frame, self.video, METRICS)
    }

    pub fn toolbar_items(&self) -> Vec<(Option<MediaHit>, Rect)> {
        milly_editor_ui::media::overlay::toolbar_items(self.frame, self.video, METRICS)
    }

    pub fn grip(&self) -> Rect {
        milly_editor_ui::media::overlay::grip(self.frame, METRICS)
    }

    pub fn crop_rect(&self, crop: [f64; 4]) -> Rect {
        milly_editor_ui::media::crop::rect(self.frame, crop)
    }

    pub fn handles(&self, crop: [f64; 4]) -> [Point; 8] {
        milly_editor_ui::media::crop::handles(self.frame, crop)
    }

    pub fn drag_crop(&self, start: [f64; 4], handle: Option<u8>, dx: f64, dy: f64) -> [f64; 4] {
        milly_editor_ui::media::crop::drag(start, handle, dx, dy, self.frame.width(), self.frame.height(), MIN_CROP)
    }
}
