//! Native adapter for the `milly-keymap` crate.
//!
//! The command table, chord matching, pointer/gesture helpers and gesture
//! constants live in `milly-keymap`; host event routing, widgets and i18n stay
//! in `native`. Re-exporting keeps existing `crate::ui::keymap::*` paths
//! source-compatible.

pub use milly_keymap::*;

#[cfg(test)]
mod tests {
    use milly_keymap::{BINDINGS, groups};

    #[test]
    fn every_shortcut_is_listed_in_settings_with_both_translations() {
        let listed: Vec<&str> = groups()
            .into_iter()
            .flat_map(|(title, rows)| {
                std::iter::once(title).chain(rows.into_iter().map(|(label, _)| label))
            })
            .collect();
        for language in crate::i18n::LANGUAGES {
            let json = language.data();
            for key in &listed {
                assert!(
                    json["settings"]["shortcuts"][key].is_string(),
                    "missing translation settings.shortcuts.{key}"
                );
            }
            for binding in BINDINGS {
                if !binding.chords.is_empty() {
                    assert!(
                        json["settings"]["shortcuts"][binding.label].is_string(),
                        "missing translation settings.shortcuts.{}",
                        binding.label
                    );
                }
            }
        }
        assert!(BINDINGS.iter().all(|b| !b.chords.is_empty()
            || !b.hidden.is_empty()
            || !b.gestures.is_empty()));
    }
}
