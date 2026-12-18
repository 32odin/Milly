//! Native motion adapter: profile runtime lives in `milly-motion`; timing and
//! easing constants come from the design tokens.

pub use super::tokens::motion::*;
pub use milly_motion::*;

#[cfg(test)]
pub fn set(enabled: bool) {
    apply(enabled, "balanced");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tokens_come_from_the_design_system() {
        assert_eq!(
            (FAST, MEDIUM, NORMAL, MORPH, SLOWER),
            (0.1, 0.15, 0.2, 0.45, 0.5)
        );
        assert_eq!(EASE_OUT, (0.0, 0.0, 0.2, 1.0));
        assert_eq!(EASE_DEFAULT, (0.4, 0.0, 0.2, 1.0));
    }
}
