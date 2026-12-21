use aquilum_core::settings::models::ReadingSettings;

use super::*;
use crate::render::night;
use crate::ui::keymap;
use crate::ui::theme::CONTRASTS;

#[derive(Clone, Copy)]
struct ReadingPreset {
    label: &'static str,
    size: u32,
    line_height: f32,
    max_width_ch: u32,
}

const READING_PRESETS: [ReadingPreset; 3] = [
    ReadingPreset { label: "settings.reading.presetCompact", size: 16, line_height: 1.7, max_width_ch: 78 },
    ReadingPreset { label: "settings.reading.presetBalanced", size: 18, line_height: 1.9, max_width_ch: 65 },
    ReadingPreset { label: "settings.reading.presetCalm", size: 20, line_height: 2.1, max_width_ch: 58 },
];

impl ReadingPreset {
    fn matches(self, settings: &ReadingSettings) -> bool {
        settings.font.font_size_base == self.size
            && (settings.line_height - self.line_height).abs() < 0.001
            && settings.max_width_ch == self.max_width_ch
    }

    fn apply(self, config: &mut AppConfig) {
        config.reading.font.font_size_base = self.size;
        config.reading.line_height = self.line_height;
        config.reading.max_width_ch = self.max_width_ch;
    }
}

pub(super) fn ui(config: &AppConfig, ctx: &Context) -> Vec<Block> {
    let scale = ctx.scale;
    let scale_row = bound(
        t("settings.ui.scale"),
        Some(t_with("settings.ui.scaleHint", &[("mod", keymap::action_key()), ("reset", &keymap::label(keymap::Scope::Global, keymap::Command::ZoomReset))])),
        Control::Number(Number {
            value: (scale * 100.0).round(),
            min: MIN_SCALE * 100.0,
            max: MAX_SCALE * 100.0,
            step: (SCALE_STEP * 100.0).round(),
            stepper: true,
            commit: false,
            blank: false,
        }),
        Setter::Scale,
    );
    let options: Vec<String> = THEMES
        .iter()
        .map(|theme| t(&format!("theme.{theme}")))
        .chain(ctx.vault_themes.iter().cloned())
        .collect();
    let selected = ctx
        .vault_theme
        .as_deref()
        .and_then(|active| {
            ctx.vault_themes
                .iter()
                .position(|name| name == active)
                .map(|at| THEMES.len() + at)
                .or_else(|| THEMES.iter().position(|code| *code == active))
        })
        .unwrap_or_else(|| position(&THEMES, &config.ui.theme.as_str()));
    let theme = bound(
        t("settings.ui.theme"),
        None,
        Control::Dropdown { options, selected },
        Setter::Theme,
    );
    let contrast = row(
        t("settings.ui.contrast"),
        Some(t("settings.ui.contrastHint")),
        Control::Segmented {
            options: CONTRASTS
                .iter()
                .map(|key| t(match *key { "high" => "settings.ui.contrastHigh", _ => "settings.ui.contrastStandard" }))
                .collect(),
            selected: position(&CONTRASTS, &config.ui.contrast.as_str()),
        },
        |c, v| c.ui.contrast = CONTRASTS[index(v).min(CONTRASTS.len() - 1)].to_owned(),
    );
    let language = row(
        t("settings.ui.language"),
        None,
        Control::Dropdown {
            options: std::iter::once(t("settings.ui.languageAuto")).chain(i18n::LANGUAGES.iter().map(|language| language.native_name.to_owned())).collect(),
            selected: i18n::LANGUAGES.iter().position(|language| language.code == config.ui.language).map_or(0, |at| at + 1),
        },
        |c, v| c.ui.language = index(v).checked_sub(1).and_then(|at| i18n::LANGUAGES.get(at)).map_or("", |language| language.code).to_owned(),
    );
    let density = row(
        t("settings.ui.density"),
        Some(t("settings.ui.densityHint")),
        Control::Segmented {
            options: crate::ui::theme::DENSITIES
                .iter()
                .map(|key| t(match *key { "compact" => "settings.ui.densityCompact", _ => "settings.ui.densityComfortable" }))
                .collect(),
            selected: position(&crate::ui::theme::DENSITIES, &config.ui.density.as_str()),
        },
        |c, v| c.ui.density = crate::ui::theme::DENSITIES[index(v).min(crate::ui::theme::DENSITIES.len() - 1)].to_owned(),
    );
    let fonts = font_rows(
        &config.ui.font,
        &families(&UI_FAMILIES),
        |c, v| c.ui.font.font_family = family(&UI_FAMILIES, v),
        |c, v| c.ui.font.font_weight = pick(&WEIGHTS, v),
        |c, v| c.ui.font.font_size_base = font_size(v, 14),
    );
    let mut display = vec![scale_row, theme, contrast];
    if config.ui.theme == "night" {
        display.push(row(
            t("settings.ui.night"),
            None,
            Control::Dropdown { options: night::VARIANTS.iter().map(|v| t(&format!("night.{v}"))).collect(), selected: position(&night::VARIANTS, &config.ui.night.as_str()) },
            |c, v| c.ui.night = night::VARIANTS[index(v).min(night::VARIANTS.len() - 1)].to_owned(),
        ));
    }
    display.push(language);
    display.push(density);
    if ctx.workspace.is_some() {
        let page = Control::Text { value: ctx.home_page.clone(), commit: false };
        display.push(bound(t("settings.ui.homePage"), Some(t("settings.ui.homePageHint")), page, Setter::HomePage));
        let starter = ".milly/themes/starter/theme.toml";
        display.push(info(
            t("settings.ui.exportTheme"),
            Some(t_with("settings.ui.exportThemeHint", &[("path", starter)])),
            Control::Buttons(vec![Button::new(t("settings.ui.exportThemeButton"), Action::ExportTheme)]),
        ));
    }
    let accent_hint = match &ctx.vault_accent {
        Some(accent) => t_with("settings.ui.primaryColorVaultHint", &[("accent", accent.as_str())]),
        None => t("settings.ui.primaryColorHint"),
    };
    display.push(row(t("settings.ui.primaryColor"), Some(accent_hint), Control::Color(config.ui.primary_color.clone()), |c, v| {
        if let Some([r, g, b]) = crate::ui::theme::parse_hex(&text(v)) {
            c.ui.primary_color = format!("#{r:02x}{g:02x}{b:02x}");
        }
    }));
    display.push(row(t("settings.ui.animations"), Some(t("settings.ui.animationsHint")), Control::Switch(config.ui.animations), |c, v| c.ui.animations = flag(v)));
    display.push(row(
        t("settings.ui.motion"),
        Some(t("settings.ui.motionHint")),
        Control::Segmented {
            options: MOTION_STYLES
                .iter()
                .map(|key| {
                    t(match *key {
                        "swift" => "settings.ui.motionSwift",
                        "gentle" => "settings.ui.motionGentle",
                        _ => "settings.ui.motionBalanced",
                    })
                })
                .collect(),
            selected: position(&MOTION_STYLES, &config.ui.motion.as_str()),
        },
        |c, v| c.ui.motion = pick(&MOTION_STYLES, v).to_owned(),
    ));
    let visible = crate::links::Mode::visible(config);
    let panel_rows = crate::links::Mode::ALL
        .into_iter()
        .filter(|mode| *mode != crate::links::Mode::Git)
        .map(|mode| {
            bound(
                mode.label(),
                None,
                Control::Switch(visible.contains(&mode)),
                Setter::PanelTab(mode.key()),
            )
        })
        .collect();
    let mut blocks = vec![
        Block { title: t("settings.ui.display"), rows: display },
    ];
    if ctx.workspace.is_some() && !ctx.vault_snippets.is_empty() {
        let snippet_rows = ctx
            .vault_snippets
            .iter()
            .enumerate()
            .map(|(index, name)| {
                bound(
                    name.clone(),
                    Some(t("settings.ui.snippetsHint")),
                    Control::Switch(ctx.vault_snippet_selection.iter().any(|selected| selected == name)),
                    Setter::Snippet(index),
                )
            })
            .collect();
        blocks.push(Block { title: t("settings.ui.snippets"), rows: snippet_rows });
    }
    blocks.push(Block { title: t("settings.ui.panelTabs"), rows: panel_rows });
    blocks.push(Block { title: t("settings.font.section"), rows: fonts });
    blocks
}

pub(super) fn editor(config: &AppConfig) -> Vec<Block> {
    let e = &config.editor;
    let mut fonts = font_rows(
        &e.font,
        &families(&EDITOR_FAMILIES),
        |c, v| c.editor.font.font_family = family(&EDITOR_FAMILIES, v),
        |c, v| c.editor.font.font_weight = pick(&WEIGHTS, v),
        |c, v| c.editor.font.font_size_base = font_size(v, 16),
    );
    fonts.push(row(
        t("settings.editor.lineHeight"),
        None,
        Control::Number(Number::new(f64::from(e.line_height), 1.2, 2.0, 0.05)),
        |c, v| c.editor.line_height = number(v) as f32,
    ));
    let switch = |key: &str, on: bool, set: fn(&mut AppConfig, &Value)| {
        row(t(&format!("settings.editor.{key}")), Some(t(&format!("settings.editor.{key}Hint"))), Control::Switch(on), set)
    };
    const YAML_MODES: [&str; 3] = ["visible", "hidden", "source"];
    let yaml = row(
        t("settings.editor.yamlProperties"),
        Some(t("settings.editor.yamlPropertiesHint")),
        Control::Segmented {
            options: vec![t("settings.editor.yamlVisible"), t("settings.editor.yamlHidden"), t("settings.editor.yamlSource")],
            selected: position(&YAML_MODES, &e.yaml_properties.as_str()),
        },
        |c, v| c.editor.yaml_properties = pick(&YAML_MODES, v).to_owned(),
    );
    vec![
        Block { title: t("settings.font.section"), rows: fonts },
        Block {
            title: t("settings.editor.layout"),
            rows: vec![
                row(
                    t("settings.editor.maxWidth"),
                    Some(t("settings.editor.maxWidthHint")),
                    Control::Number(Number::new(f64::from(e.max_width_ch), 40.0, 120.0, 1.0)),
                    |c, v| c.editor.max_width_ch = number(v) as u32,
                ),
                switch("lineNumbers", e.line_numbers, |c, v| c.editor.line_numbers = flag(v)),
                switch("indentGuides", e.indent_guides, |c, v| c.editor.indent_guides = flag(v)),
                switch("tableCoordinates", e.table_coordinates, |c, v| c.editor.table_coordinates = flag(v)),
                switch("inlineTitle", e.inline_title, |c, v| c.editor.inline_title = flag(v)),
                switch("showCounter", e.show_counter, |c, v| c.editor.show_counter = flag(v)),
                switch("readingTime", e.show_reading_time, |c, v| c.editor.show_reading_time = flag(v)),
                yaml,
            ],
        },
        Block {
            title: t("settings.editor.input"),
            rows: vec![
                switch("smartDashes", e.smart_dashes, |c, v| c.editor.smart_dashes = flag(v)),
                switch("listCallouts", e.list_callouts, |c, v| c.editor.list_callouts = flag(v)),
                switch("coloredTags", e.colored_tags, |c, v| c.editor.colored_tags = flag(v)),
                switch("selectionMatches", e.selection_matches, |c, v| c.editor.selection_matches = flag(v)),
                switch("autoLinkTitle", e.auto_link_title, |c, v| c.editor.auto_link_title = flag(v)),
                switch("pasteFormatting", e.paste_formatting, |c, v| c.editor.paste_formatting = flag(v)),
                switch("autoPairs", e.auto_pairs, |c, v| c.editor.auto_pairs = flag(v)),
                switch("spellcheck", e.spellcheck, |c, v| c.editor.spellcheck = flag(v)),
                switch("doubleLineBreak", e.double_line_break, |c, v| c.editor.double_line_break = flag(v)),
            ],
        },
        Block {
            title: t("settings.editor.completion"),
            rows: vec![
                switch("linkSuggest", e.link_suggest, |c, v| c.editor.link_suggest = flag(v)),
                row(
                    t("settings.editor.minChars"),
                    Some(t("settings.editor.minCharsHint")),
                    Control::Number(Number::new(f64::from(e.link_suggest_min_chars), 1.0, 5.0, 1.0)),
                    |c, v| c.editor.link_suggest_min_chars = number(v) as u32,
                ),
            ],
        },
    ]
}

pub(super) fn reading(config: &AppConfig) -> Vec<Block> {
    let r = &config.reading;
    let selected = READING_PRESETS.iter().position(|preset| preset.matches(r)).unwrap_or(READING_PRESETS.len());
    let preset = row(
        t("settings.reading.preset"),
        Some(t("settings.reading.presetHint")),
        Control::Dropdown {
            options: READING_PRESETS
                .iter()
                .map(|preset| t(preset.label))
                .chain(std::iter::once(t("settings.reading.presetCustom")))
                .collect(),
            selected,
        },
        |c, v| {
            if let Some(preset) = READING_PRESETS.get(index(v)) {
                preset.apply(c);
            }
        },
    );
    let mut fonts = font_rows(
        &r.font,
        &families(&READER_FAMILIES),
        |c, v| c.reading.font.font_family = family(&READER_FAMILIES, v),
        |c, v| c.reading.font.font_weight = pick(&WEIGHTS, v),
        |c, v| c.reading.font.font_size_base = font_size(v, 18),
    );
    fonts.push(row(
        t("settings.reading.lineHeight"),
        None,
        Control::Number(Number::new(f64::from(r.line_height), 1.2, 2.4, 0.05)),
        |c, v| c.reading.line_height = number(v) as f32,
    ));
    vec![
        Block { title: t("settings.reading.presetSection"), rows: vec![preset] },
        Block { title: t("settings.font.section"), rows: fonts },
        Block {
            title: t("settings.reading.layout"),
            rows: vec![
                row(
                    t("settings.reading.maxWidth"),
                    Some(t("settings.reading.maxWidthHint")),
                    Control::Number(Number::new(f64::from(r.max_width_ch), 30.0, 120.0, 1.0)),
                    |c, v| c.reading.max_width_ch = number(v) as u32,
                ),
                row(
                    t("settings.reading.progress"),
                    Some(t("settings.reading.progressHint")),
                    Control::Switch(r.show_progress),
                    |c, v| c.reading.show_progress = flag(v),
                ),
            ],
        },
    ]
}

pub(super) fn reader(config: &AppConfig) -> Vec<Block> {
    let r = &config.reader;
    let mut fonts = font_rows(
        &r.font,
        &families(&READER_FAMILIES),
        |c, v| c.reader.font.font_family = family(&READER_FAMILIES, v),
        |c, v| c.reader.font.font_weight = pick(&WEIGHTS, v),
        |c, v| c.reader.font.font_size_base = font_size(v, 18),
    );
    fonts.push(row(
        t("settings.reader.lineHeight"),
        None,
        Control::Number(Number::new(f64::from(r.line_height), 1.2, 2.4, 0.05)),
        |c, v| c.reader.line_height = number(v) as f32,
    ));
    let switch = |key: &str, on: bool, set: fn(&mut AppConfig, &Value)| {
        row(t(&format!("settings.reader.{key}")), Some(t(&format!("settings.reader.{key}Hint"))), Control::Switch(on), set)
    };
    vec![
        Block { title: t("settings.font.section"), rows: fonts },
        Block {
            title: t("settings.reader.page"),
            rows: vec![
                row(
                    t("settings.reader.flow"),
                    Some(t("settings.reader.flowHint")),
                    Control::Segmented {
                        options: vec![t("settings.reader.flowPaginated"), t("settings.reader.flowScrolled")],
                        selected: position(&READER_FLOWS, &r.flow.as_str()),
                    },
                    |c, v| c.reader.flow = pick(&READER_FLOWS, v).to_owned(),
                ),
                row(
                    t("settings.reader.maxWidth"),
                    Some(t("settings.reader.maxWidthHint")),
                    Control::Number(Number::new(f64::from(r.max_width_ch), 30.0, 120.0, 1.0)),
                    |c, v| c.reader.max_width_ch = number(v) as u32,
                ),
                row(
                    t("settings.reader.margin"),
                    Some(t("settings.reader.marginHint")),
                    Control::Number(Number::new(f64::from(r.margin_px), 0.0, 160.0, 4.0)),
                    |c, v| c.reader.margin_px = number(v) as u32,
                ),
            ],
        },
        Block {
            title: t("settings.reader.typesetting"),
            rows: vec![
                switch("justify", r.justify, |c, v| c.reader.justify = flag(v)),
                switch("hyphenate", r.hyphenate, |c, v| c.reader.hyphenate = flag(v)),
            ],
        },
    ]
}
