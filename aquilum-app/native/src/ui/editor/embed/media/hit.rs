use masonry::kurbo::Point;

use super::{HANDLE_HIT, MediaView, PLAY};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaHit {
    Zoom,
    Align,
    Crop,
    Source,
    Grip,
    Play,
    Image,
    Handle(u8),
    CropBox,
    Toggle,
    Mute,
    Bar,
    Full,
    Outside,
}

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
        if self.frame.area() <= 0.0 {
            return MediaHit::Outside;
        }
        if let Some(crop) = overlay.crop
            && let Some(i) = self.handles(crop).iter().position(|h| (*h - p).hypot() <= HANDLE_HIT + reach)
        {
            return MediaHit::Handle(i as u8);
        }
        if !self.video && (overlay.hovered || overlay.crop.is_some()) && self.grip().inflate(reach, reach).contains(p) {
            return MediaHit::Grip;
        }
        if overlay.controls()
            && let Some(hit) = self.control_hit(p)
        {
            return hit;
        }
        if (overlay.hovered || overlay.crop.is_some())
            && let Some((Some(b), _)) = self.toolbar_items().into_iter().find(|(b, r)| b.is_some() && r.contains(p))
        {
            return b;
        }
        if !self.frame.contains(p) {
            return MediaHit::Outside;
        }
        if overlay.crop.is_some() {
            return MediaHit::CropBox;
        }
        if overlay.video.is_some() {
            return MediaHit::Toggle;
        }
        if self.video && (p - self.frame.center()).hypot() <= PLAY / 2.0 {
            return MediaHit::Play;
        }
        MediaHit::Image
    }
}
