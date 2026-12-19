//! Platform and shell appearance profile.
//!
//! Every OS-dependent look decision lives here instead of scattered
//! `cfg(target_os)` checks in widgets: window chrome, title-bar contents,
//! window list placement and platform input conventions. Visual values stay in
//! design tokens; platform-specific token overrides live in
//! `assets/styles/platform/<os>.tokens` and are compiled by `build.rs` for the
//! target OS only.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Windows,
    MacOs,
    Linux,
    Android,
    Other,
}

impl Platform {
    pub const CURRENT: Platform = current();

    #[cfg(test)]
    pub fn from_os(os: &str) -> Self {
        match os {
            "windows" => Platform::Windows,
            "macos" => Platform::MacOs,
            "linux" => Platform::Linux,
            "android" => Platform::Android,
            _ => Platform::Other,
        }
    }

    pub const fn is_mobile(self) -> bool {
        matches!(self, Platform::Android)
    }

    /// Desktop title bar and window controls are drawn by the app; macOS uses
    /// native traffic lights and Android has no window chrome at all.
    pub const fn window_chrome(self) -> bool {
        !self.is_mobile()
    }

    pub const fn own_window_controls(self) -> bool {
        !matches!(self, Platform::MacOs | Platform::Android)
    }

    /// Whether the title bar shows the window list (the Windows menu).
    pub const fn window_list_in_titlebar(self) -> bool {
        !self.is_mobile()
    }

    /// Linux/X11 middle-click primary-selection paste convention.
    pub const fn primary_selection(self) -> bool {
        matches!(self, Platform::Linux)
    }

    /// Whether menus should show desktop keyboard shortcut hints. Touch-first
    /// mobile platforms have no hardware shortcuts to advertise.
    pub const fn shortcut_hints(self) -> bool {
        !self.is_mobile()
    }
}

const fn current() -> Platform {
    if cfg!(target_os = "windows") {
        Platform::Windows
    } else if cfg!(target_os = "macos") {
        Platform::MacOs
    } else if cfg!(target_os = "linux") {
        Platform::Linux
    } else if cfg!(target_os = "android") {
        Platform::Android
    } else {
        Platform::Other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_names_map_to_platform_profiles() {
        assert_eq!(Platform::from_os("windows"), Platform::Windows);
        assert_eq!(Platform::from_os("macos"), Platform::MacOs);
        assert_eq!(Platform::from_os("linux"), Platform::Linux);
        assert_eq!(Platform::from_os("android"), Platform::Android);
        assert_eq!(Platform::from_os("freebsd"), Platform::Other);
    }

    #[test]
    fn shell_profiles_match_platform_conventions() {
        assert!(Platform::Windows.own_window_controls());
        assert!(Platform::Linux.own_window_controls());
        assert!(!Platform::MacOs.own_window_controls(), "macOS keeps native traffic lights");
        assert!(!Platform::Android.window_chrome());
        assert!(!Platform::Android.window_list_in_titlebar());
        assert!(Platform::Windows.window_list_in_titlebar());
        assert!(Platform::Linux.primary_selection());
        assert!(!Platform::Windows.primary_selection());
        assert!(Platform::Windows.shortcut_hints());
        assert!(!Platform::Android.shortcut_hints());
    }
}
