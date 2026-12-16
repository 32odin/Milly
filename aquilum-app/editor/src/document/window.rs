//! Pure window geometry for the windowed document view.
//!
//! The native document owns the rope, loaded line indexes and height cache;
//! these functions map offsets/y positions, estimate off-screen regions and
//! clamp window growth.

pub const MARGIN: usize = 3000;
pub const JUMP: usize = 256;
pub const SPAN_BYTES: usize = 512 * 1024;

/// Byte offset corresponding to a viewport `y` coordinate, interpolating in
/// the estimated off-screen regions.
pub fn byte_at(y: f64, base: usize, end: usize, len: usize, inner: f64, above: f64, below: f64) -> usize {
    if y < above {
        return (base as f64 * (y / above).clamp(0.0, 1.0)) as usize;
    }
    let below = if below > 0.0 { ((y - above - inner) / below).clamp(0.0, 1.0) } else { 0.0 };
    end + ((len - end) as f64 * below) as usize
}

/// Vertical position for an offset outside the loaded window, or `None` when
/// the offset is loaded and should be resolved from actual line heights.
pub fn outside_y(offset: usize, base: usize, end: usize, len: usize, above: f64, inner: f64, below: f64) -> Option<f64> {
    match offset {
        o if o < base => Some(above * o as f64 / base as f64),
        o if o > end && len > end => Some(above + inner + below * (o - end) as f64 / (len - end) as f64),
        _ => None,
    }
}

/// Above/below estimates after aligning a loaded window to an anchor line.
pub fn aligned(base: usize, end: usize, len: usize, inner: f64, total: f64, line_top: f64, y: f64) -> (f64, f64) {
    let above = if base > 0 { (y - line_top).max(0.0) } else { 0.0 };
    let below = if end < len { (total - above - inner).max(0.0) } else { 0.0 };
    (above, below)
}

/// Line reached when growing backwards, clamped to both line count and bytes.
pub fn back_line(line: usize, from_line: usize, lines: usize) -> usize {
    line.saturating_sub(lines).max(from_line)
}

/// Line reached when growing forwards, clamped to both the last line and bytes.
pub fn forth_line(line: usize, from_line: usize, lines: usize, last: usize) -> usize {
    line.saturating_add(lines).min(last).min(from_line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_at_interpolates_above_loaded_and_below_regions() {
        assert_eq!(byte_at(-50.0, 1000, 3000, 9000, 500.0, 1000.0, 2000.0), 0);
        assert_eq!(byte_at(500.0, 1000, 3000, 9000, 500.0, 1000.0, 2000.0), 500);
        assert_eq!(byte_at(1500.0, 1000, 3000, 9000, 500.0, 1000.0, 2000.0), 3000);
        assert_eq!(byte_at(2500.0, 1000, 3000, 9000, 500.0, 1000.0, 2000.0), 6000);
        assert_eq!(byte_at(9000.0, 1000, 3000, 9000, 500.0, 1000.0, 2000.0), 9000);
        assert_eq!(byte_at(1500.0, 1000, 3000, 3000, 500.0, 1000.0, 2000.0), 3000);
    }

    #[test]
    fn outside_y_only_projects_unloaded_offsets() {
        assert_eq!(outside_y(500, 1000, 3000, 9000, 1000.0, 500.0, 2000.0), Some(500.0));
        assert_eq!(outside_y(2500, 1000, 3000, 9000, 1000.0, 500.0, 2000.0), None);
        assert_eq!(outside_y(6000, 1000, 3000, 9000, 1000.0, 500.0, 2000.0), Some(2500.0));
        assert_eq!(outside_y(3000, 1000, 3000, 9000, 1000.0, 500.0, 2000.0), None);
        assert_eq!(outside_y(0, 0, 3000, 9000, 1000.0, 500.0, 2000.0), None);
    }

    #[test]
    fn aligned_and_growth_clamps_respect_the_window_bounds() {
        assert_eq!(aligned(0, 3000, 9000, 500.0, 2000.0, 100.0, 600.0), (0.0, 1500.0));
        assert_eq!(aligned(1000, 3000, 3000, 500.0, 2000.0, 100.0, 80.0), (0.0, 0.0));
        assert_eq!(aligned(1000, 3000, 9000, 500.0, 2000.0, 100.0, 600.0), (500.0, 1000.0));
        assert_eq!(back_line(10, 3, 20), 3);
        assert_eq!(back_line(10, 3, 4), 6);
        assert_eq!(forth_line(10, 25, 4, 40), 14);
        assert_eq!(forth_line(10, 12, 4, 40), 12);
        assert_eq!(forth_line(38, 40, 4, 39), 39);
    }
}
