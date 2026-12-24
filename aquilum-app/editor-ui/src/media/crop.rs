//! Pure crop-box geometry for media overlays.

use masonry::kurbo::{Point, Rect};

pub const FULL: [f64; 4] = [0.0, 0.0, 100.0, 100.0];

/// Map percentage crop bounds onto the image frame.
pub fn rect(frame: Rect, crop: [f64; 4]) -> Rect {
    Rect::new(
        frame.x0 + frame.width() * crop[0] / 100.0,
        frame.y0 + frame.height() * crop[1] / 100.0,
        frame.x0 + frame.width() * crop[2] / 100.0,
        frame.y0 + frame.height() * crop[3] / 100.0,
    )
}

/// Eight crop handles in clockwise order: four corners and four edges.
pub fn handles(frame: Rect, crop: [f64; 4]) -> [Point; 8] {
    let r = rect(frame, crop);
    let (cx, cy) = (r.center().x, r.center().y);
    [
        Point::new(r.x0, r.y0),
        Point::new(cx, r.y0),
        Point::new(r.x1, r.y0),
        Point::new(r.x1, cy),
        Point::new(r.x1, r.y1),
        Point::new(cx, r.y1),
        Point::new(r.x0, r.y1),
        Point::new(r.x0, cy),
    ]
}

/// Drag the crop box (`handle == None`) or one of its eight handles in pixels.
pub fn drag(
    start: [f64; 4],
    handle: Option<u8>,
    dx: f64,
    dy: f64,
    width: f64,
    height: f64,
    min: f64,
) -> [f64; 4] {
    let (px, py) = (dx / width.max(1.0) * 100.0, dy / height.max(1.0) * 100.0);
    let [mut l, mut t, mut r, mut b] = start;
    let round = |v: f64| (v * 10.0).round() / 10.0;
    match handle {
        None => {
            let (w, h) = (r - l, b - t);
            l = (l + px).clamp(0.0, 100.0 - w);
            t = (t + py).clamp(0.0, 100.0 - h);
            r = l + w;
            b = t + h;
        }
        Some(i) => {
            if matches!(i, 0 | 6 | 7) {
                l = (l + px).clamp(0.0, r - min);
            }
            if matches!(i, 2..=4) {
                r = (r + px).clamp(l + min, 100.0);
            }
            if matches!(i, 0..=2) {
                t = (t + py).clamp(0.0, b - min);
            }
            if matches!(i, 4..=6) {
                b = (b + py).clamp(t + min, 100.0);
            }
        }
    }
    [round(l), round(t), round(r), round(b)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_rect_and_handles_follow_frame_percentages() {
        let frame = Rect::new(100.0, 50.0, 300.0, 250.0);
        assert_eq!(
            rect(frame, [25.0, 20.0, 75.0, 80.0]),
            Rect::new(150.0, 90.0, 250.0, 210.0)
        );
        let handles = handles(frame, [25.0, 20.0, 75.0, 80.0]);
        assert_eq!(handles[0], Point::new(150.0, 90.0));
        assert_eq!(handles[1], Point::new(200.0, 90.0));
        assert_eq!(handles[2], Point::new(250.0, 90.0));
        assert_eq!(handles[3], Point::new(250.0, 150.0));
        assert_eq!(handles[4], Point::new(250.0, 210.0));
        assert_eq!(handles[5], Point::new(200.0, 210.0));
        assert_eq!(handles[6], Point::new(150.0, 210.0));
        assert_eq!(handles[7], Point::new(150.0, 150.0));
    }

    #[test]
    fn dragging_the_box_moves_it_inside_the_frame() {
        assert_eq!(
            drag(
                [10.0, 10.0, 50.0, 60.0],
                None,
                40.0,
                20.0,
                200.0,
                100.0,
                5.0
            ),
            [30.0, 30.0, 70.0, 80.0]
        );
        assert_eq!(
            drag(
                [10.0, 10.0, 50.0, 60.0],
                None,
                -40.0,
                80.0,
                200.0,
                100.0,
                5.0
            ),
            [0.0, 50.0, 40.0, 100.0]
        );
        assert_eq!(
            drag(
                [10.0, 10.0, 50.0, 60.0],
                None,
                80.0,
                -80.0,
                200.0,
                100.0,
                5.0
            ),
            [50.0, 0.0, 90.0, 50.0]
        );
    }

    #[test]
    fn dragging_a_handle_respects_minimum_size_and_rounds() {
        let start = [20.0, 20.0, 60.0, 70.0];
        assert_eq!(
            drag(start, Some(0), 30.0, 25.0, 200.0, 100.0, 5.0),
            [35.0, 45.0, 60.0, 70.0]
        );
        assert_eq!(
            drag(start, Some(4), 60.0, 60.0, 200.0, 100.0, 5.0),
            [20.0, 20.0, 90.0, 100.0]
        );
        assert_eq!(
            drag(start, Some(2), -80.0, 15.0, 200.0, 100.0, 5.0),
            [20.0, 35.0, 25.0, 70.0]
        );
        assert_eq!(
            drag(
                [10.0, 10.0, 50.0, 60.0],
                Some(1),
                0.0,
                -43.0,
                200.0,
                100.0,
                5.0
            ),
            [10.0, 0.0, 50.0, 60.0]
        );
    }
}
