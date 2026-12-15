use crate::ui::tokens::number;

/// Named density profiles. A profile is one layout scale on top of the token
/// system, not a set of per-widget exceptions: the host multiplies the
/// interface scale by [`Density::factor`], so spacing and control sizes derived
/// from tokens shrink or grow together.
pub const DENSITIES: [&str; 2] = ["comfortable", "compact"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Density {
    Comfortable,
    Compact,
}

impl Density {
    pub fn from_setting(value: &str) -> Self {
        match value {
            "compact" => Density::Compact,
            _ => Density::Comfortable,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Density::Comfortable => "comfortable",
            Density::Compact => "compact",
        }
    }

    pub fn factor(self) -> f64 {
        match self {
            Density::Comfortable => number::DENSITY_COMFORTABLE,
            Density::Compact => number::DENSITY_COMPACT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn density_profiles_map_to_token_factors() {
        assert_eq!(Density::from_setting("comfortable"), Density::Comfortable);
        assert_eq!(Density::from_setting("compact"), Density::Compact);
        assert_eq!(Density::from_setting("unknown"), Density::Comfortable);
        assert_eq!(Density::Comfortable.key(), "comfortable");
        assert_eq!(Density::Compact.key(), "compact");
        assert_eq!(Density::Comfortable.factor(), 1.0);
        assert_eq!(Density::Compact.factor(), 0.9);
    }
}
