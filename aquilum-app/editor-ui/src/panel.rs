//! Pure panel header and gutter geometry for callouts and code blocks.

use masonry::kurbo::Rect;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub pad: f64,
    pub header_pad: f64,
    pub button: f64,
}

pub fn header_pad(line: f32, metrics: Metrics) -> f64 {
    (f64::from(line).max(metrics.button) - f64::from(line)) / 2.0 + metrics.header_pad
}

pub fn header(line: f32, metrics: Metrics) -> f64 {
    f64::from(line) + header_pad(line, metrics) * 2.0
}

pub fn digits(lines: usize) -> usize {
    (lines.max(1).ilog10() as usize + 1).max(2)
}

pub fn gutter(digits: usize, ch: f32, metrics: Metrics) -> f64 {
    if digits == 0 {
        0.0
    } else {
        digits as f64 * f64::from(ch) + metrics.pad
    }
}

pub fn button(rect: Rect, header: f64, metrics: Metrics) -> Rect {
    let top = rect.y0 + (header - metrics.button) / 2.0;
    Rect::new(
        rect.x1 - metrics.header_pad - metrics.button,
        top,
        rect.x1 - metrics.header_pad,
        top + metrics.button,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const METRICS: Metrics = Metrics {
        pad: 16.0,
        header_pad: 8.0,
        button: 32.0,
    };

    #[test]
    fn header_grows_around_short_lines_and_keeps_the_button_centered() {
        assert_eq!(header_pad(20.0, METRICS), 14.0);
        assert_eq!(header(20.0, METRICS), 48.0);
        assert_eq!(header_pad(40.0, METRICS), 8.0);
        assert_eq!(header(40.0, METRICS), 56.0);
        let rect = Rect::new(0.0, 100.0, 300.0, 200.0);
        assert_eq!(
            button(rect, 48.0, METRICS),
            Rect::new(260.0, 108.0, 292.0, 140.0)
        );
    }

    #[test]
    fn gutter_digits_have_a_minimum_of_two_and_no_gutter_for_zero() {
        assert_eq!(digits(0), 2);
        assert_eq!(digits(9), 2);
        assert_eq!(digits(10), 2);
        assert_eq!(digits(100), 3);
        assert_eq!(gutter(0, 8.0, METRICS), 0.0);
        assert_eq!(gutter(3, 8.0, METRICS), 40.0);
    }
}
