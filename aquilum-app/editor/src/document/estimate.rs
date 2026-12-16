//! Pure layout height estimation for off-screen document regions.

pub fn line_height(explicit: f64, font_size: Option<f32>) -> f64 {
    if explicit > 0.0 {
        explicit
    } else {
        font_size.map_or(20.0, |size| f64::from(size) * 1.6)
    }
}

pub fn columns(width: Option<f32>, ch: f32) -> Option<f64> {
    width.filter(|w| *w > 0.0 && ch > 0.0).map(|w| f64::from(w) / f64::from(ch))
}

pub fn estimate_line(chars: usize, columns: Option<f64>, height: f64) -> f64 {
    columns.map_or(1.0, |columns| (chars as f64 / columns).ceil().max(1.0)) * height
}

pub fn guess_height(lines: usize, units: usize, columns: Option<f64>, line_height: f64) -> f64 {
    let lines = lines as f64;
    let units = units as f64;
    let visual = columns.map_or(lines, |columns| lines + ((units - lines * columns * 0.5) / columns).max(0.0));
    visual * line_height
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_height_falls_back_to_font_scale_or_default() {
        assert_eq!(line_height(24.0, Some(16.0)), 24.0);
        assert_eq!(line_height(0.0, Some(20.0)), 32.0);
        assert_eq!(line_height(0.0, None), 20.0);
    }

    #[test]
    fn columns_require_positive_width_and_character_width() {
        assert_eq!(columns(Some(800.0), 8.0), Some(100.0));
        assert_eq!(columns(None, 8.0), None);
        assert_eq!(columns(Some(800.0), 0.0), None);
        assert_eq!(columns(Some(0.0), 8.0), None);
    }

    #[test]
    fn line_and_region_heights_scale_with_estimated_wraps() {
        assert_eq!(estimate_line(100, Some(50.0), 20.0), 40.0);
        assert_eq!(estimate_line(10, Some(50.0), 20.0), 20.0);
        assert_eq!(estimate_line(100, None, 20.0), 20.0);
        assert_eq!(guess_height(5, 0, Some(50.0), 20.0), 100.0);
        assert_eq!(guess_height(2, 300, Some(50.0), 20.0), 140.0);
        assert_eq!(guess_height(5, 0, None, 20.0), 100.0);
        assert_eq!(guess_height(0, 0, Some(50.0), 20.0), 0.0);
    }
}
