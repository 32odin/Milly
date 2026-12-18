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
