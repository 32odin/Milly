//! Pure media overlay hit-testing and toolbar geometry.

use masonry::kurbo::{Point, Rect};

use super::crop;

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub button: f64,
    pub bar_pad: f64,
    pub bar_gap: f64,
    pub separator: f64,
    pub inset: f64,
    pub play: f64,
    pub handle_hit: f64,
    pub min_width: f64,
    pub min_height: f64,
    pub video_min_height: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct HitState {
    pub frame: Rect,
    pub video: bool,
    pub hovered: bool,
    pub crop: Option<[f64; 4]>,
    pub video_loaded: bool,
    pub reach: f64,
}

pub fn buttons(video: bool) -> Vec<Option<MediaHit>> {
    let mut out = Vec::new();
    if !video {
        out.extend([Some(MediaHit::Zoom), None]);
    }
    out.extend([
        Some(MediaHit::Align),
        None,
        Some(MediaHit::Crop),
        None,
        Some(MediaHit::Source),
    ]);
    out
}

pub fn toolbar_width(video: bool, metrics: Metrics) -> f64 {
    let items = buttons(video);
    let widths: f64 = items
        .iter()
        .map(|b| {
            if b.is_some() {
                metrics.button
            } else {
                metrics.separator
            }
        })
        .sum();
    widths + metrics.bar_gap * (items.len() - 1) as f64 + metrics.bar_pad * 2.0
}

pub fn toolbar(frame: Rect, video: bool, metrics: Metrics) -> Rect {
    let w = toolbar_width(video, metrics);
    Rect::new(
        frame.x1 - metrics.inset - w,
        frame.y0 + metrics.inset,
        frame.x1 - metrics.inset,
        frame.y0 + metrics.inset + metrics.button + metrics.bar_pad * 2.0,
    )
}

pub fn toolbar_items(frame: Rect, video: bool, metrics: Metrics) -> Vec<(Option<MediaHit>, Rect)> {
    let bar = toolbar(frame, video, metrics);
    let mut x = bar.x0 + metrics.bar_pad;
    let y = bar.y0 + metrics.bar_pad;
    buttons(video)
        .into_iter()
        .map(|b| {
            let w = if b.is_some() {
                metrics.button
            } else {
                metrics.separator
            };
            let rect = if b.is_some() {
                Rect::new(x, y, x + w, y + metrics.button)
            } else {
                Rect::new(x, bar.center().y - 8.0, x + w, bar.center().y + 8.0)
            };
            x += w + metrics.bar_gap;
            (b, rect)
        })
        .collect()
}

pub fn grip(frame: Rect, metrics: Metrics) -> Rect {
    let bottom = frame.y1 - metrics.inset;
    Rect::new(
        frame.x1 - metrics.inset - metrics.button,
        bottom - metrics.button,
        frame.x1 - metrics.inset,
        bottom,
    )
}

pub fn min_width(frame: Rect, video: bool, metrics: Metrics) -> f64 {
    let aspect = frame.width() / frame.height().max(1.0);
    metrics
        .min_width
        .max(toolbar_width(video, metrics) + metrics.inset * 2.0)
        .max(
            ((if video {
                metrics.video_min_height
            } else {
                metrics.min_height
            }) * aspect)
                .round(),
        )
}

pub fn hit(
    state: HitState,
    p: Point,
    metrics: Metrics,
    controls: impl FnOnce(Point) -> Option<MediaHit>,
) -> MediaHit {
    if state.frame.area() <= 0.0 {
        return MediaHit::Outside;
    }
    if let Some(crop) = state.crop
        && let Some(i) = crop::handles(state.frame, crop)
            .iter()
            .position(|h| (*h - p).hypot() <= metrics.handle_hit + state.reach)
    {
        return MediaHit::Handle(i as u8);
    }
    if !state.video
        && (state.hovered || state.crop.is_some())
        && grip(state.frame, metrics)
            .inflate(state.reach, state.reach)
            .contains(p)
    {
        return MediaHit::Grip;
    }
    if let Some(hit) = controls(p) {
        return hit;
    }
    if (state.hovered || state.crop.is_some())
        && let Some((Some(b), _)) = toolbar_items(state.frame, state.video, metrics)
            .into_iter()
            .find(|(b, r)| b.is_some() && r.contains(p))
    {
        return b;
    }
    if !state.frame.contains(p) {
        return MediaHit::Outside;
    }
    if state.crop.is_some() {
        return MediaHit::CropBox;
    }
    if state.video_loaded {
        return MediaHit::Toggle;
    }
    if state.video && (p - state.frame.center()).hypot() <= metrics.play / 2.0 {
        return MediaHit::Play;
    }
    MediaHit::Image
}

#[cfg(test)]
mod tests {
    use super::*;

    const METRICS: Metrics = Metrics {
        button: 24.0,
        bar_pad: 8.0,
        bar_gap: 12.0,
        separator: 1.0,
        inset: 16.0,
        play: 56.0,
        handle_hit: 16.0,
        min_width: 96.0,
        min_height: 48.0,
        video_min_height: 120.0,
    };

    #[test]
    fn toolbar_and_grip_geometry_follow_the_frame() {
        let frame = Rect::new(100.0, 100.0, 500.0, 400.0);
        assert_eq!(toolbar_width(false, METRICS), 187.0);
        assert_eq!(toolbar_width(true, METRICS), 138.0);
        assert_eq!(
            toolbar(frame, false, METRICS),
            Rect::new(297.0, 116.0, 484.0, 156.0)
        );
        let items = toolbar_items(frame, false, METRICS);
        assert_eq!(items.len(), 7);
        assert_eq!(
            items[0],
            (Some(MediaHit::Zoom), Rect::new(305.0, 124.0, 329.0, 148.0))
        );
        assert_eq!(items[1].0, None);
        assert_eq!(items[1].1, Rect::new(341.0, 128.0, 342.0, 144.0));
        assert_eq!(grip(frame, METRICS), Rect::new(460.0, 360.0, 484.0, 384.0));
        assert_eq!(min_width(frame, false, METRICS), 219.0);
    }

    #[test]
    fn hit_priority_covers_handles_grip_controls_toolbar_and_frame() {
        let frame = Rect::new(0.0, 0.0, 200.0, 200.0);
        let state = |video, hovered, crop, video_loaded| HitState {
            frame,
            video,
            hovered,
            crop,
            video_loaded,
            reach: 0.0,
        };
        assert_eq!(
            hit(
                HitState {
                    frame: Rect::ZERO,
                    ..state(false, false, None, false)
                },
                Point::ZERO,
                METRICS,
                |_| None
            ),
            MediaHit::Outside
        );
        assert_eq!(
            hit(
                state(false, true, Some(crop::FULL), false),
                Point::new(0.0, 0.0),
                METRICS,
                |_| Some(MediaHit::Bar)
            ),
            MediaHit::Handle(0)
        );
        assert_eq!(
            hit(
                state(false, true, None, false),
                Point::new(172.0, 172.0),
                METRICS,
                |_| None
            ),
            MediaHit::Grip
        );
        assert_eq!(
            hit(
                state(false, true, None, false),
                Point::new(20.0, 20.0),
                METRICS,
                |_| Some(MediaHit::Bar)
            ),
            MediaHit::Bar
        );
        assert_eq!(
            hit(
                state(false, true, Some(crop::FULL), false),
                Point::new(100.0, 100.0),
                METRICS,
                |_| None
            ),
            MediaHit::CropBox
        );
        assert_eq!(
            hit(
                state(true, true, None, true),
                Point::new(100.0, 100.0),
                METRICS,
                |_| None
            ),
            MediaHit::Toggle
        );
        assert_eq!(
            hit(
                state(true, false, None, false),
                Point::new(100.0, 100.0),
                METRICS,
                |_| None
            ),
            MediaHit::Play
        );
        assert_eq!(
            hit(
                state(false, false, None, false),
                Point::new(100.0, 100.0),
                METRICS,
                |_| None
            ),
            MediaHit::Image
        );
    }
}
