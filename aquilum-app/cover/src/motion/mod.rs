mod city;
mod dreams;
mod target;
mod tunnel;

pub use city::forget as forget_tile;
use target::pack;
pub use target::{Pixels, Target, canvas_order, over};

pub fn fps(id: &str) -> f64 {
    match id {
        "city" => 20.0,
        "dreams" => 30.0,
        _ => 45.0,
    }
}

pub fn animated(id: &str) -> bool {
    matches!(id, "city" | "dreams" | "tunnel")
}

pub fn render(id: &str, target: &mut Target<'_>, seconds: f64, viewport: f64) {
    match id {
        "city" => city::draw(target, seconds),
        "dreams" => dreams::draw(target, seconds, viewport),
        "tunnel" => tunnel::draw(target, seconds),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_and_pixel_blending_are_stable() {
        assert_eq!(fps("city"), 20.0);
        assert_eq!(fps("dreams"), 30.0);
        assert_eq!(fps("tunnel"), 45.0);
        assert!(animated("city") && animated("dreams") && animated("tunnel"));
        assert!(!animated("origami"));
        assert_eq!(over(0xff00_0000, 0x0000_0000), 0xff00_0000);
        assert_eq!(over(0x0000_0000, 0x1122_3344), 0x1122_3344);
        assert_eq!(canvas_order(0x1122_3344, true), 0x1122_3344);
        assert_eq!(canvas_order(0x1122_3344, false), 0x1144_3322);
    }
}
