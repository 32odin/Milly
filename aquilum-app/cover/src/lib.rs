//! Pure cover-pattern CSS parser and pattern model for Milly.
//!
//! The crate owns the pattern catalogue, the embedded pattern stylesheet, and
//! parsing of CSS colors, `calc()` values, gradients, backgrounds and pattern
//! rules into neutral types. Rasterization, motion, async jobs and UI stay in
//! `aquilum-native`.

use std::collections::HashMap;
use std::sync::OnceLock;

pub mod css;
pub mod motion;
pub mod raster;

pub const PATTERN_IDS: &[&str] = &[
    "origami",
    "scales",
    "chevron",
    "arrows",
    "moire",
    "ruby",
    "rings",
    "notebook",
    "dotgrid",
    "parquet",
    "tartan",
    "plaid",
    "pineapple",
    "stripes",
    "zigzag",
    "hearts",
    "cubes",
    "fan",
    "blueprint",
    "neon",
    "lattice",
    "quilt",
    "foliage",
    "ripples",
    "trellis",
    "dreams",
    "polka",
    "weave",
    "quadrants",
    "woven-tiles",
    "city",
    "tunnel",
];

pub const CSS: &str = concat!(
    include_str!("../assets/patterns/base.pattern"),
    include_str!("../assets/patterns/stripes.pattern"),
    include_str!("../assets/patterns/hearts.pattern"),
    include_str!("../assets/patterns/cubes.pattern"),
    include_str!("../assets/patterns/origami.pattern"),
    include_str!("../assets/patterns/foliage.pattern"),
    include_str!("../assets/patterns/arrows.pattern"),
    include_str!("../assets/patterns/moire.pattern"),
    include_str!("../assets/patterns/parquet.pattern"),
    include_str!("../assets/patterns/ripples.pattern"),
    include_str!("../assets/patterns/trellis.pattern"),
    include_str!("../assets/patterns/grids.pattern"),
    include_str!("../assets/patterns/radial.pattern"),
    include_str!("../assets/patterns/dreams.pattern"),
    include_str!("../assets/patterns/polka.pattern"),
    include_str!("../assets/patterns/weave.pattern"),
    include_str!("../assets/patterns/quadrants.pattern"),
    include_str!("../assets/patterns/woven-tiles.pattern"),
    include_str!("../assets/patterns/city.pattern"),
    include_str!("../assets/patterns/tunnel.pattern"),
);

/// Parse the embedded pattern stylesheet once.
pub fn patterns() -> &'static HashMap<String, css::Pattern> {
    static PATTERNS: OnceLock<HashMap<String, css::Pattern>> = OnceLock::new();
    PATTERNS.get_or_init(|| css::parse_patterns(CSS))
}

/// Default cover pattern id.
pub const DEFAULT_PATTERN: &str = "origami";
/// Prefix used for stored custom pattern names.
pub const PREFIX: &str = "pattern:";
const LEGACY_PREFIX: &str = "builtin:";

/// Render one pattern into a tileable cell.
pub fn render_pattern(id: &str, width: u32, height: u32, scale: f64) -> Option<raster::Cell> {
    let pattern = patterns().get(id)?;
    Some(raster::render(
        &[&pattern.base, &pattern.overlay],
        width,
        height,
        scale,
    ))
}

/// Resolve a stored cover value to a built-in pattern id.
pub fn pattern_id(value: Option<&str>) -> Option<&'static str> {
    let value = value.map(str::trim).unwrap_or_default();
    if value.is_empty() {
        return Some(DEFAULT_PATTERN);
    }
    if let Some(id) = value.strip_prefix(PREFIX) {
        return Some(named_pattern(id).unwrap_or(DEFAULT_PATTERN));
    }
    if let Some(id) = named_pattern(value) {
        return Some(id);
    }
    if let Some(legacy) = value.strip_prefix(LEGACY_PREFIX) {
        let hash = legacy
            .encode_utf16()
            .fold(0u64, |h, c| (h * 31 + u64::from(c)) % 1_000_003);
        return Some(PATTERN_IDS[(hash % PATTERN_IDS.len() as u64) as usize]);
    }
    None
}

fn named_pattern(name: &str) -> Option<&'static str> {
    PATTERN_IDS
        .iter()
        .copied()
        .find(|p| p.eq_ignore_ascii_case(name.trim()))
}

/// Pick a random pattern other than `current`, stored with the pattern prefix.
pub fn random_pattern(current: Option<&str>) -> String {
    let current = pattern_id(current);
    let pool: Vec<&str> = PATTERN_IDS
        .iter()
        .copied()
        .filter(|id| Some(*id) != current)
        .collect();
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as usize)
        .unwrap_or_default();
    format!("{PREFIX}{}", pool[seed % pool.len()])
}

/// Whether the pattern is centered rather than repeated across the cover.
pub fn centered(id: &str) -> bool {
    matches!(id, "city" | "dreams")
}

/// Background color of a pattern as RGBA components.
pub fn base_color(id: &str) -> [f32; 4] {
    let c = patterns().get(id).map(|p| p.base.color).unwrap_or([0.0; 4]);
    [c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_ids_resolve_names_prefixes_and_legacy_hashes() {
        assert_eq!(pattern_id(None), Some(DEFAULT_PATTERN));
        assert_eq!(pattern_id(Some("")), Some(DEFAULT_PATTERN));
        assert_eq!(pattern_id(Some("tunnel")), Some("tunnel"));
        assert_eq!(pattern_id(Some("pattern:Tunnel")), Some("tunnel"));
        assert_eq!(pattern_id(Some("pattern:missing")), Some(DEFAULT_PATTERN));
        assert_eq!(pattern_id(Some("unknown")), None);
        assert!(pattern_id(Some("builtin:abc")).is_some());
        assert!(centered("city") && centered("dreams"));
        assert!(!centered("tunnel"));
        let color = base_color(DEFAULT_PATTERN);
        assert_eq!(color.len(), 4);
        assert!(!random_pattern(Some(DEFAULT_PATTERN)).is_empty());
    }
}
