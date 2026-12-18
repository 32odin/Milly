//! Native adapter for density profiles: the profile lives in `milly-theme`;
//! token parity is checked here.

pub use milly_theme::density::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::tokens::number;

    #[test]
    fn density_factors_match_the_design_tokens() {
        assert_eq!(
            Density::Comfortable.factor(),
            number::DENSITY_COMFORTABLE
        );
        assert_eq!(Density::Compact.factor(), number::DENSITY_COMPACT);
    }
}
