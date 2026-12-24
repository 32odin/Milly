use masonry::kurbo::Point;

use super::{METRICS, MediaHit, MediaView};

#[derive(Clone, Debug, Default)]
pub struct MediaOverlay {
    pub hovered: bool,
    pub selected: bool,
    pub hover: Option<MediaHit>,
    pub crop: Option<[f64; 4]>,
    pub video: Option<crate::video::State>,
    pub fade: f32,
    pub session: crate::ui::player::Session,
}

impl MediaOverlay {
    pub fn controls(&self) -> bool {
        self.video.as_ref().is_some_and(|state| self.hovered || self.session.shown(state.playing))
    }
}

impl MediaView {
    pub fn hit(&self, p: Point, overlay: &MediaOverlay, reach: f64) -> MediaHit {
        milly_editor_ui::media::overlay::hit(
            milly_editor_ui::media::overlay::HitState {
                frame: self.frame,
                video: self.video,
                hovered: overlay.hovered,
                crop: overlay.crop,
                video_loaded: overlay.video.is_some(),
                reach,
            },
            p,
            METRICS,
            |point| overlay.controls().then(|| self.control_hit(point)).flatten(),
        )
    }
}
