//! Pure UI animation profile runtime for Milly.
//!
//! The crate owns the transition profile state (`Swift`, `Balanced`, `Gentle`,
//! `Off`) and scales duration/travel for every animated surface consistently.
//! Design-token timings and easing curves stay in `aquilum-native`; this crate
//! only depends on `std` and stores the active profile per thread.

use std::cell::Cell;

/// Character of transitions. The master switch still turns motion off;
/// a profile only scales duration and travel so every surface moves together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Swift,
    Balanced,
    Gentle,
    Off,
}

impl Style {
    pub fn from_setting(enabled: bool, name: &str) -> Self {
        if !enabled {
            return Style::Off;
        }
        match name {
            "swift" => Style::Swift,
            "gentle" => Style::Gentle,
            _ => Style::Balanced,
        }
    }

    fn duration_scale(self) -> f64 {
        match self {
            Style::Swift => 0.75,
            Style::Balanced => 1.0,
            Style::Gentle => 1.25,
            Style::Off => 0.0,
        }
    }

    fn travel_scale(self) -> f64 {
        match self {
            Style::Swift => 0.65,
            Style::Balanced => 1.0,
            Style::Gentle => 1.35,
            Style::Off => 0.0,
        }
    }
}

thread_local! {
    static STYLE: Cell<Style> = const { Cell::new(Style::Balanced) };
}

/// Apply the user's settings: the master switch plus the chosen profile.
pub fn apply(enabled: bool, name: &str) {
    set_style(Style::from_setting(enabled, name));
}

fn set_style(style: Style) {
    STYLE.set(style);
}

pub fn style() -> Style {
    STYLE.get()
}

pub fn on() -> bool {
    style() != Style::Off
}

fn seconds(seconds: f64) -> f64 {
    seconds * style().duration_scale()
}

/// Travel distance for slide transitions, already scaled by the active profile.
pub fn travel(distance: f64) -> f64 {
    if on() {
        distance * style().travel_scale()
    } else {
        0.0
    }
}

pub fn progress(elapsed: f64, seconds_total: f64) -> f64 {
    let seconds_total = seconds(seconds_total);
    if on() && seconds_total > 0.0 {
        (elapsed / seconds_total).min(1.0)
    } else {
        1.0
    }
}

pub fn running(elapsed: f64, seconds_total: f64) -> bool {
    on() && elapsed < seconds(seconds_total)
}

pub fn step(passed: f64, seconds_total: f64) -> f64 {
    let seconds_total = seconds(seconds_total);
    if on() && seconds_total > 0.0 {
        passed / seconds_total
    } else {
        1.0
    }
}

pub fn eased(fraction: f64) -> f64 {
    if on() { fraction } else { 1.0 }
}

pub fn approach(value: f64, goal: f64, step: f64) -> f64 {
    if value < goal {
        (value + step).min(goal)
    } else {
        (value - step).max(goal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(enabled: bool) {
        apply(enabled, "balanced");
    }

    #[test]
    fn switching_motion_off_finishes_everything_at_once() {
        set(true);
        assert_eq!(
            (progress(0.05, 0.1), running(0.05, 0.1), step(0.05, 0.1)),
            (0.5, true, 0.5)
        );
        set(false);
        assert_eq!(
            (progress(0.05, 0.1), running(0.05, 0.1), step(0.05, 0.1)),
            (1.0, false, 1.0)
        );
        assert!(!running(0.0, 0.1) && step(0.0, 0.1) >= 1.0);
        set(true);
    }

    #[test]
    fn motion_profiles_scale_duration_and_travel_together() {
        apply(true, "swift");
        assert_eq!(style(), Style::Swift);
        assert!(progress(0.05, 0.1) > 0.5 && travel(8.0) < 8.0);
        apply(true, "gentle");
        assert_eq!(style(), Style::Gentle);
        assert!(progress(0.05, 0.1) < 0.5 && travel(8.0) > 8.0);
        apply(true, "balanced");
        assert_eq!(style(), Style::Balanced);
        assert_eq!((progress(0.05, 0.1), travel(8.0)), (0.5, 8.0));
        apply(false, "gentle");
        assert_eq!((on(), travel(8.0)), (false, 0.0));
        set(true);
    }

    #[test]
    fn easing_helpers_pass_through_and_approach_both_directions() {
        apply(true, "balanced");
        assert_eq!(eased(0.25), 0.25);
        assert_eq!(approach(0.0, 1.0, 0.25), 0.25);
        assert_eq!(approach(1.0, 0.0, 0.25), 0.75);
        assert_eq!(approach(0.9, 1.0, 0.25), 1.0);
        assert_eq!(approach(0.1, 0.0, 0.25), 0.0);
        apply(false, "balanced");
        assert_eq!(eased(0.25), 1.0);
    }
}
