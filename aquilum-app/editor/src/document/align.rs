//! Pure horizontal slot computation for aligned document blocks.
//!
//! Boxed runs (tables, code panels, embeds) are centered/ended as a single
//! wide block; ordinary text lines keep the full width.

pub fn fill(lines: &[(bool, f64)], width: f64, share: f64) -> Vec<(f64, f64)> {
    let mut slots = Vec::with_capacity(lines.len());
    while slots.len() < lines.len() {
        let first = slots.len();
        let boxed = lines[first].0;
        let mut end = first + 1;
        while end < lines.len() && lines[end].0 == boxed {
            end += 1;
        }
        let wide = if boxed { lines[first..end].iter().map(|line| line.1).fold(0.0, f64::max).min(width) } else { width };
        let slot = ((width - wide) * share, wide);
        slots.extend(std::iter::repeat_n(slot, end - first));
    }
    slots
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxed_runs_share_the_widest_extent_and_plain_lines_use_full_width() {
        let lines = [(false, 100.0), (true, 100.0), (true, 200.0), (false, 50.0), (true, 600.0)];
        let slots = fill(&lines, 500.0, 0.5);
        assert_eq!(
            slots,
            [(0.0, 500.0), (150.0, 200.0), (150.0, 200.0), (0.0, 500.0), (0.0, 500.0)]
        );
        assert_eq!(fill(&[], 500.0, 0.5), Vec::<(f64, f64)>::new());
    }

    #[test]
    fn end_share_puts_the_free_space_on_the_left() {
        let lines = [(true, 200.0), (false, 10.0)];
        assert_eq!(fill(&lines, 500.0, 1.0), [(300.0, 200.0), (0.0, 500.0)]);
        assert_eq!(fill(&lines, 500.0, 0.0), [(0.0, 200.0), (0.0, 500.0)]);
    }
}
