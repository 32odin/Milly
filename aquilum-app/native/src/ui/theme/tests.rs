use std::sync::Arc;

use masonry::peniko::{Blob, Color};

use super::colors::DEFAULT_PRIMARY;
use super::fonts::bundled;
use super::parse_hex;
use crate::ui::tokens;

#[test]
fn bundled_fonts_answer_to_the_names_styles_ask_for() {
    use masonry::parley::fontique::{Collection, CollectionOptions};
    let mut collection = Collection::new(CollectionOptions { system_fonts: false, ..CollectionOptions::default() });
    let mut names = Vec::new();
    for data in bundled::FONTS {
        for (id, infos) in collection.register_fonts(Blob::new(Arc::new(*data)), None) {
            let italic = infos.iter().any(|info| info.style() != masonry::parley::fontique::FontStyle::Normal);
            names.extend(collection.family_name(id).map(|name| (name.to_owned(), italic)));
        }
    }
    for wanted in ["Inter", "Inter Cyrillic", "iA Writer Mono", "iA Writer Quattro"] {
        for italic in [false, true] {
            assert!(names.iter().any(|(name, i)| name == wanted && *i == italic), "нет {wanted} (курсив: {italic}), есть {names:?}");
        }
    }
}

#[cfg(target_os = "windows")]
fn has_table(data: &[u8], index: u32, tag: &[u8; 4]) -> bool {
    let read = |at: usize| u32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]) as usize;
    let base = if &data[..4] == b"ttcf" { read(12 + 4 * index as usize) } else { 0 };
    let tables = u16::from_be_bytes([data[base + 4], data[base + 5]]) as usize;
    (0..tables).any(|i| &data[base + 12 + 16 * i..base + 16 + 16 * i] == tag)
}

#[cfg(target_os = "windows")]
#[test]
fn symbols_and_emoji_find_a_font() {
    use super::{editor_font, font_context, ui_font};
    use masonry::parley::{LayoutContext, PositionedLayoutItem, StyleProperty};
    let mut fcx = font_context();
    let mut lcx = LayoutContext::<masonry::core::BrushIndex>::new();
    for family in [editor_font("iA Writer Mono"), editor_font("iA Writer Quattro"), ui_font("Inter")] {
        for text in ["∈ ∉ ⊂ ∪ ⇒ ⇔ ∑ ∏ ∫", "😀🚀❤️👍"] {
            let mut builder = lcx.ranged_builder(&mut fcx, text, 1.0, true);
            builder.push_default(StyleProperty::FontFamily(family.clone()));
            let mut layout = builder.build(text);
            layout.break_all_lines(None);
            for line in layout.lines() {
                for item in line.items() {
                    if let PositionedLayoutItem::GlyphRun(run) = item {
                        let font = run.run().font();
                        assert!(run.glyphs().all(|g| g.id != 0), "{text}: пустые глифы в стеке {family:?}");
                        if text.starts_with('😀') {
                            assert!(has_table(font.data.data(), font.index, b"COLR"), "эмодзи взяты из чёрно-белого шрифта");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn default_primary_recolors_to_original_tokens() {
    let close = |a: Color, b: Color| a.to_rgba8().to_u8_array().iter().zip(b.to_rgba8().to_u8_array()).all(|(x, y)| x.abs_diff(y) <= 1);
    for (dark, original) in [(false, tokens::LIGHT), (true, tokens::DARK)] {
        let [r, g, b] = DEFAULT_PRIMARY.map(|c| f32::from(c) / 255.0);
        let mut theme = original;
        tokens::recolor(&mut theme, dark, [[r, g, b, 1.0], [r, g, b, 1.0], [r * 0.78, g * 0.78, b * 0.78, 1.0]]);
        assert!(close(theme.bg_accent, original.bg_accent));
        assert!(close(theme.bg_accent_subtle, original.bg_accent_subtle));
        assert!(close(theme.text_link, original.text_link));
        assert!(close(theme.border_focus_ring, original.border_focus_ring));
    }
    let mut theme = tokens::LIGHT;
    tokens::recolor(&mut theme, false, [[1.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 1.0], [0.78, 0.0, 0.0, 1.0]]);
    assert_eq!(theme.bg_accent.to_rgba8().to_u8_array(), [255, 0, 0, 255]);
    assert_eq!(parse_hex("#E05A2B"), Some([0xe0, 0x5a, 0x2b]));
    assert_eq!(parse_hex("e05a2"), None);
}

#[test]
fn graph_backdrop_is_the_note_background_in_both_themes() {
    let _lock = super::test_lock();
    let before = super::is_dark();
    for dark in [true, false] {
        super::apply_setting(if dark { "dark" } else { "light" }, dark, "#1471eb");
        let theme = super::current();
        assert_eq!(theme.graph_backdrop, theme.editor_bg, "фон графа не совпадает с фоном заметки (тёмная тема: {dark})");
    }
    super::apply_setting(if before { "dark" } else { "light" }, before, "#1471eb");
}

#[test]
fn a_system_family_is_asked_for_by_its_own_name_with_a_fallback() {
    let masonry::parley::FontFamily::Source(stack) = super::editor_font("Georgia") else { panic!("ожидался список имён") };
    assert!(stack.starts_with("\"Georgia\", \"iA Writer Quattro\""), "{stack}");
    let masonry::parley::FontFamily::Source(mono) = super::editor_font("iA Writer Mono") else { panic!("ожидался список имён") };
    assert!(mono.contains("monospace"));
}

#[test]
fn installed_families_are_sorted_unique_and_skip_the_bundled_ones() {
    let known = ["Inter", "iA Writer Quattro", "iA Writer Mono"];
    let names = super::installed_families(&known);
    assert!(names.windows(2).all(|pair| pair[0].to_lowercase() <= pair[1].to_lowercase()));
    assert!(names.iter().all(|name| !known.contains(&name.as_str()) && !name.starts_with(['.', '@'])));
}

#[test]
fn text_on_a_light_custom_accent_stays_readable_and_the_default_keeps_white() {
    use super::colors::{contrast, themed};
    for hex in ["#FFE066", "#F2F2F2", "#7CFC00", "#00E5FF", "#1471EB", "#B00020"] {
        let rgb = parse_hex(hex).unwrap();
        for dark in [false, true] {
            let theme = themed(dark, rgb);
            assert!(contrast(theme.text_on_accent, theme.bg_accent) >= 4.5, "{hex} (тёмная: {dark}): {:.2}", contrast(theme.text_on_accent, theme.bg_accent));
            assert!(contrast(theme.icon_on_accent, theme.bg_accent) >= 3.0, "значки на {hex} (тёмная: {dark})");
        }
    }
    let default = themed(false, DEFAULT_PRIMARY);
    assert_eq!(default.text_on_accent, tokens::LIGHT.text_on_accent);
}

#[test]
fn text_and_icon_roles_stay_readable_across_themes_and_contrast_profiles() {
    use super::colors::contrast;
    use super::{apply_setting_with_contrast, current, test_lock};
    use crate::ui::text::TextRole;

    let _lock = test_lock();
    let before = super::is_dark();
    let over = |top: Color, bottom: Color| {
        let c = top.components;
        let a = c[3];
        let mix = |i: usize| c[i] * a + bottom.components[i] * (1.0 - a);
        Color::new([mix(0), mix(1), mix(2), 1.0])
    };
    for setting in ["light", "dark", "paper", "dusk"] {
        for profile in ["standard", "high"] {
            apply_setting_with_contrast(setting, false, "#1471eb", profile);
            let t = current();
            let surfaces = [
                ("canvas", t.bg_canvas),
                ("surface", t.bg_surface),
                ("dialog", t.dialog_bg),
            ];
            for role in [
                TextRole::Title,
                TextRole::Section,
                TextRole::Label,
                TextRole::Description,
                TextRole::Caption,
                TextRole::Error,
            ] {
                let color = (role.paint())(&t);
                for (surface, bg) in surfaces {
                    let ratio = contrast(color, bg);
                    assert!(ratio >= 4.5, "{setting}/{profile} {role:?} on {surface}: {ratio:.2}");
                }
            }
            let canvas = t.bg_canvas;
            for (name, color, subtle) in [
                ("accent", t.text_accent, t.bg_accent_subtle),
                ("link", t.text_link, t.bg_accent_subtle),
                ("danger", t.text_danger, t.bg_danger_subtle),
                ("success", t.text_success, t.bg_success_subtle),
                ("warning", t.text_warning, t.bg_warning_subtle),
            ] {
                let ratio = contrast(color, over(subtle, canvas));
                assert!(ratio >= 4.5, "{setting}/{profile} {name} text on its subtle surface: {ratio:.2}");
            }
            for (name, color, subtle) in [
                ("accent", t.icon_accent, t.bg_accent_subtle),
                ("danger", t.icon_danger, t.bg_danger_subtle),
                ("success", t.icon_success, t.bg_success_subtle),
                ("warning", t.icon_warning, t.bg_warning_subtle),
            ] {
                let ratio = contrast(color, over(subtle, canvas));
                assert!(ratio >= 3.0, "{setting}/{profile} {name} icon on its subtle surface: {ratio:.2}");
            }
            let muted = contrast(t.icon_muted, t.bg_canvas);
            assert!(muted >= 3.0, "{setting}/{profile} muted icons on canvas: {muted:.2}");
        }
    }
    apply_setting_with_contrast(if before { "dark" } else { "light" }, before, "#1471eb", "standard");
}

#[test]
fn reading_typography_follows_the_editor() {
    use super::{EditorFont, editor_font_settings, set_editor_font, test_lock};
    let _lock = test_lock();
    let before_editor = editor_font_settings();
    set_editor_font(EditorFont { family: "iA Writer Mono".into(), size: 19.0, weight: 450.0, line_height: 1.8, max_width_ch: 60 });
    let size = crate::ui::style::reading_text().iter().find_map(|property| match property {
        masonry::core::StyleProperty::FontSize(size) => Some(*size),
        _ => None,
    });
    assert_eq!(size, Some(19.0), "Reading text uses the editor size");
    let family = crate::ui::style::reading_text().iter().any(|property| matches!(property, masonry::core::StyleProperty::FontFamily(family) if format!("{family:?}").contains("iA Writer Mono")));
    assert!(family, "Reading text uses the editor font family");
    assert_eq!(editor_font_settings().max_width_ch, 60);
    set_editor_font((*before_editor).clone());
}

#[test]
fn highlight_colors_have_light_and_dark_tokens_and_a_custom_hex_path() {
    use milly_content::highlight::HighlightColor;
    let _lock = super::test_lock();
    let before = super::is_dark();
    for (dark, theme) in [(false, tokens::LIGHT), (true, tokens::DARK)] {
        super::apply_setting(if dark { "dark" } else { "light" }, dark, "#1471eb");
        let tones: Vec<_> = HighlightColor::NAMED.into_iter().map(super::highlight).collect();
        for (index, tone) in tones.iter().enumerate() {
            assert!(tones[..index].iter().all(|other| other != tone), "{tone:?} must be distinct in dark={dark}");
        }
        assert_eq!(super::highlight(HighlightColor::Red), theme.highlight_red);
        assert_eq!(super::highlight(HighlightColor::Default), theme.list_callout_highlight);
        let custom = super::highlight(HighlightColor::Custom([0x12, 0xab, 0x34])).to_rgba8().to_u8_array();
        assert_eq!(&custom[..3], &[0x12, 0xab, 0x34]);
    }
    super::apply_setting(if before { "dark" } else { "light" }, before, "#1471eb");
}

#[test]
fn calm_themes_tint_surfaces_keep_contrast_and_recolour_the_accent() {
    use super::colors::contrast;
    use super::{apply_setting_with_contrast, current, is_dark, test_lock};
    let _lock = test_lock();
    let before = super::is_dark();
    for (setting, dark) in [("paper", false), ("dusk", true)] {
        apply_setting_with_contrast(setting, !dark, "#1471eb", "standard");
        let calm = current();
        assert_eq!(is_dark(), dark, "{setting} sets its own light/dark side");
        apply_setting_with_contrast(if dark { "dark" } else { "light" }, !dark, "#1471eb", "standard");
        let base = current();
        assert_ne!(calm.bg_canvas, base.bg_canvas, "{setting} has its own canvas");
        assert_eq!(calm.editor_bg, calm.bg_canvas);
        assert_eq!(calm.graph_backdrop, calm.editor_bg);
        let matte = tokens::number::MATTE_OPACITY as f32;
        assert_eq!(calm.dialog_bg.components[3], 1.0, "{setting} dialog stays solid for legibility");
        assert!((calm.menu_bg.components[3] - matte).abs() < 0.01, "{setting} menu stays matte translucent");
        assert!((calm.capsule_bg.components[3] - matte).abs() < 0.01, "{setting} capsule stays matte translucent");
        assert_ne!(calm.dialog_bg, base.dialog_bg, "{setting} dialog follows the calm canvas");
        assert_eq!(calm.capsule_bg, calm.dictation_bg);
        assert_eq!(calm.border_solid, calm.editor_table_border);
        assert!(contrast(calm.text_primary, calm.bg_canvas) >= 4.5, "{setting} primary text contrast");
        assert!(contrast(calm.editor_text, calm.editor_bg) >= 4.5, "{setting} editor text contrast");
        apply_setting_with_contrast(setting, !dark, "#e05a2b", "standard");
        let accent = current().bg_accent.to_rgba8().to_u8_array();
        assert!(accent[0] > accent[2], "{setting} recolours the accent");
        apply_setting_with_contrast(setting, !dark, "#1471eb", "high");
        assert_eq!(current().bg_canvas, calm.bg_canvas, "{setting} high contrast keeps the calm canvas");
    }
    apply_setting_with_contrast(if before { "dark" } else { "light" }, before, "#1471eb", "standard");
}

#[test]
fn editor_typography_uses_comfortable_leading_and_soft_standard_contrast() {
    use super::colors::contrast;
    use super::{apply_setting_with_contrast, current};
    let _lock = super::test_lock();
    let before = super::is_dark();
    assert_eq!(super::fonts::default_editor_font().line_height, 1.65, "theme editor leading");
    assert_eq!(
        aquilum_core::settings::models::EditorSettings::default().line_height,
        tokens::number::EDITOR_LINE_HEIGHT as f32,
        "the default profile matches the editor leading token"
    );
    for dark in [false, true] {
        let setting = if dark { "dark" } else { "light" };
        apply_setting_with_contrast(setting, dark, "#1471eb", "standard");
        let standard = current();
        let soft = contrast(standard.editor_text, standard.editor_bg);
        assert!(soft >= 4.5, "{setting} editor text keeps readable contrast: {soft:.2}");
        apply_setting_with_contrast(setting, dark, "#1471eb", "high");
        let high = current();
        assert!(contrast(high.editor_text, high.editor_bg) > soft, "{setting} high contrast keeps full ink");
    }
    apply_setting_with_contrast(if before { "dark" } else { "light" }, before, "#1471eb", "standard");
}

#[test]
fn floating_chrome_is_matte_and_high_contrast_turns_it_opaque() {
    use super::{apply_setting_with_contrast, current, test_lock};
    let _lock = test_lock();
    let before = super::is_dark();
    let matte = tokens::number::MATTE_OPACITY as f32;
    for dark in [false, true] {
        let setting = if dark { "dark" } else { "light" };
        apply_setting_with_contrast(setting, dark, "#1471eb", "standard");
        let t = current();
        for (name, color) in [
            ("dialog", t.dialog_bg),
            ("menu", t.menu_bg),
            ("capsule", t.capsule_bg),
            ("dictation", t.dictation_bg),
            ("plugin view backdrop", t.plugin_view_backdrop),
        ] {
            let expected = match name {
                "dialog" => 1.0,
                "plugin view backdrop" => 0.9,
                _ => matte,
            };
            assert!((color.components[3] - expected).abs() < 0.01, "{setting} {name} keeps its surface opacity: {}", color.components[3]);
        }
        apply_setting_with_contrast(setting, dark, "#1471eb", "high");
        let high = current();
        for (name, color) in [
            ("dialog", high.dialog_bg),
            ("menu", high.menu_bg),
            ("capsule", high.capsule_bg),
            ("dictation", high.dictation_bg),
            ("plugin view backdrop", high.plugin_view_backdrop),
        ] {
            assert_eq!(color.components[3], 1.0, "{setting} {name} is opaque in high contrast");
        }
    }
    apply_setting_with_contrast(if before { "dark" } else { "light" }, before, "#1471eb", "standard");
}

#[test]
fn high_contrast_profile_strengthens_text_icons_and_borders() {
    use super::colors::contrast;
    use super::{apply_setting_with_contrast, current, test_lock};
    let _lock = test_lock();
    let before = super::is_dark();
    for dark in [false, true] {
        let setting = if dark { "dark" } else { "light" };
        apply_setting_with_contrast(setting, dark, "#1471eb", "standard");
        let standard = current();
        apply_setting_with_contrast(setting, dark, "#1471eb", "high");
        let high = current();
        assert_eq!(high.text_primary.to_rgba8().to_u8_array()[3], 255, "high contrast primary text is opaque");
        assert!(contrast(high.text_primary, high.bg_canvas) > contrast(standard.text_primary, standard.bg_canvas));
        assert!(contrast(high.text_muted, high.bg_canvas) > contrast(standard.text_muted, standard.bg_canvas));
        assert!(contrast(high.icon_muted, high.bg_canvas) > contrast(standard.icon_muted, standard.bg_canvas));
        assert!(contrast(high.border_default, high.bg_canvas) > contrast(standard.border_default, standard.bg_canvas));
        assert_eq!(high.editor_text, high.text_primary);
        assert_eq!(high.sidebar_text, high.text_secondary);
        assert_eq!(high.dialog_border, high.border_default);
    }
    apply_setting_with_contrast(if before { "dark" } else { "light" }, before, "#1471eb", "standard");
}

#[test]
fn a_scoped_theme_wins_over_the_shared_one_and_is_restored() {
    use super::{apply_setting, current, is_dark, test_lock, with_scope};
    let _lock = test_lock();
    apply_setting("light", false, "#1471eb");
    let shared = current();
    let scoped = Arc::new(tokens::DARK);
    let (inside, dark) = with_scope(Arc::clone(&scoped), true, || (current(), is_dark()));
    assert!(Arc::ptr_eq(&inside, &scoped), "scoped reads see the window theme");
    assert!(dark);
    assert!(Arc::ptr_eq(&current(), &shared), "the shared theme returns after the scope");
    assert!(!is_dark());
}
