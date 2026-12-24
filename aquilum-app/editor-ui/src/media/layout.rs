//! Pure media frame sizing for Markdown image and video embeds.

use masonry::kurbo::Rect;
use masonry::parley::Alignment;

use super::crop::FULL;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub pad_x: f64,
    pub pad_y: f64,
    pub caption_gap: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Input {
    /// Whether a decoded image is available for natural-size and aspect math.
    pub image: bool,
    pub natural: (u32, u32),
    pub video: bool,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub align: Alignment,
    pub crop: Option<[f64; 4]>,
    pub uncropped: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub room: f64,
    pub frame: Rect,
    pub height: f64,
}

pub fn room(available: f64, pad_x: f64) -> f64 {
    (available - pad_x * 2.0).max(1.0)
}

pub fn frame(input: Input, available: f64, caption: Option<f64>, metrics: Metrics) -> Frame {
    let room = room(available, metrics.pad_x);
    let crop = if input.uncropped {
        FULL
    } else {
        input.crop.unwrap_or(FULL)
    };
    let [l, t, r, b] = crop;
    let (sw, sh) = ((r - l) / 100.0, (b - t) / 100.0);
    let (nw, nh) = (f64::from(input.natural.0), f64::from(input.natural.1));
    let aspect = if input.image {
        nw * sw / (nh * sh).max(1.0)
    } else {
        16.0 / 9.0
    };
    let natural = if input.image { nw * sw } else { room };
    let w = input
        .width
        .unwrap_or(if input.video { room } else { natural })
        .min(room);
    let h = input
        .height
        .zip(input.width)
        .map_or(w / aspect, |(height, width)| height * w / width);
    let x = metrics.pad_x
        + match input.align {
            Alignment::Start | Alignment::Left => 0.0,
            Alignment::End | Alignment::Right => room - w,
            _ => (room - w) / 2.0,
        };
    let frame = Rect::new(x, metrics.pad_y, x + w, metrics.pad_y + h);
    let caption = caption.map_or(0.0, |height| height + metrics.caption_gap);
    Frame {
        room,
        frame,
        height: h + metrics.pad_y * 2.0 + caption,
    }
}

/// Place a crop-scaled image inside `frame`; returns the image rectangle and
/// scale factor.
pub fn image_rect(image: (f64, f64), frame: Rect, crop: [f64; 4]) -> (Rect, f64) {
    let (iw, ih) = image;
    let [l, t, r, b] = crop;
    let (w, h) = (iw * (r - l) / 100.0, ih * (b - t) / 100.0);
    let k = (frame.width() / w).max(frame.height() / h);
    let x = frame.x0 + (frame.width() - w * k) / 2.0 - iw * l / 100.0 * k;
    let y = frame.y0 + (frame.height() - h * k) / 2.0 - ih * t / 100.0 * k;
    (Rect::new(x, y, x + iw * k, y + ih * k), k)
}

#[cfg(test)]
mod tests {
    use super::*;

    const METRICS: Metrics = Metrics {
        pad_x: 8.0,
        pad_y: 6.0,
        caption_gap: 4.0,
    };

    #[test]
    fn images_follow_crop_aspect_and_alignment() {
        let input = Input {
            image: true,
            natural: (1000, 500),
            video: false,
            width: None,
            height: None,
            align: Alignment::Start,
            crop: None,
            uncropped: false,
        };
        let laid = frame(input, 516.0, Some(20.0), METRICS);
        assert_eq!(laid.room, 500.0);
        assert_eq!(laid.frame, Rect::new(8.0, 6.0, 508.0, 256.0));
        assert_eq!(laid.height, 250.0 + 12.0 + 20.0 + 4.0);

        let cropped = frame(
            Input {
                crop: Some([25.0, 0.0, 75.0, 100.0]),
                align: Alignment::Center,
                ..input
            },
            1016.0,
            None,
            METRICS,
        );
        assert_eq!(cropped.room, 1000.0);
        assert_eq!(cropped.frame, Rect::new(258.0, 6.0, 758.0, 506.0));

        let end = frame(
            Input {
                align: Alignment::End,
                ..input
            },
            516.0,
            None,
            METRICS,
        );
        assert_eq!(end.frame.x1, 508.0);
    }

    #[test]
    fn explicit_size_and_video_defaults_use_the_available_room() {
        let video = frame(
            Input {
                image: false,
                natural: (0, 0),
                video: true,
                width: None,
                height: None,
                align: Alignment::Center,
                crop: None,
                uncropped: false,
            },
            516.0,
            None,
            METRICS,
        );
        assert_eq!(video.room, 500.0);
        assert_eq!(video.frame, Rect::new(8.0, 6.0, 508.0, 287.25));

        let sized = frame(
            Input {
                image: true,
                natural: (1000, 500),
                video: false,
                width: Some(200.0),
                height: Some(100.0),
                align: Alignment::Start,
                crop: None,
                uncropped: false,
            },
            516.0,
            None,
            METRICS,
        );
        assert_eq!(sized.frame.width(), 200.0);
        assert_eq!(sized.frame.height(), 100.0);

        let uncropped = frame(
            Input {
                image: true,
                natural: (1000, 500),
                video: false,
                width: None,
                height: None,
                align: Alignment::Start,
                crop: Some([25.0, 0.0, 75.0, 100.0]),
                uncropped: true,
            },
            516.0,
            None,
            METRICS,
        );
        assert_eq!(uncropped.frame.width(), 500.0);
        assert_eq!(uncropped.frame.height(), 250.0);
    }

    #[test]
    fn image_fit_covers_the_frame_and_honors_crop_bounds() {
        let frame = Rect::new(0.0, 0.0, 100.0, 100.0);
        let (placed, scale) = image_rect((200.0, 100.0), frame, FULL);
        assert_eq!(placed, Rect::new(-50.0, 0.0, 150.0, 100.0));
        assert_eq!(scale, 1.0);

        let (cropped, scale) = image_rect((200.0, 100.0), frame, [25.0, 0.0, 75.0, 100.0]);
        assert_eq!(cropped, Rect::new(-50.0, 0.0, 150.0, 100.0));
        assert_eq!(scale, 1.0);

        let (wide, scale) = image_rect(
            (200.0, 100.0),
            Rect::new(0.0, 0.0, 50.0, 100.0),
            [0.0, 0.0, 50.0, 100.0],
        );
        assert_eq!(wide, Rect::new(-25.0, 0.0, 175.0, 100.0));
        assert_eq!(scale, 1.0);
    }
}
