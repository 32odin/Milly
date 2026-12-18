//! Contrast profile keys and parsing.

pub const CONTRASTS: [&str; 2] = ["standard", "high"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contrast {
    Standard,
    High,
}

impl Contrast {
    pub fn from_setting(value: &str) -> Self {
        match value {
            "high" => Contrast::High,
            _ => Contrast::Standard,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Contrast::Standard => "standard",
            Contrast::High => "high",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_profiles_map_to_settings_keys() {
        assert_eq!(Contrast::from_setting("standard"), Contrast::Standard);
        assert_eq!(Contrast::from_setting("high"), Contrast::High);
        assert_eq!(Contrast::from_setting("unknown"), Contrast::Standard);
        assert_eq!(Contrast::Standard.key(), "standard");
        assert_eq!(Contrast::High.key(), "high");
    }
}
