//! Interface strings — embedded `assets/locales/*.json`.
//!
//! A language is metadata plus a locale JSON document; adding a language is a
//! registry entry and data, not a host rebuild. The active language comes from
//! the `ui.language` setting (BCP-47) or the first supported system locale.
//! Lookup falls back from the active locale to its base language, then English
//! and finally the key itself.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Ltr,
    Rtl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluralRule {
    OneOther,
    Russian,
}

impl PluralRule {
    pub fn form(self, count: u64) -> &'static str {
        match self {
            PluralRule::Russian => match (count % 10, count % 100) {
                (1, n) if n != 11 => "one",
                (2..=4, n) if !(12..=14).contains(&n) => "few",
                _ => "many",
            },
            PluralRule::OneOther => {
                if count == 1 {
                    "one"
                } else {
                    "other"
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NumberFormat {
    pub decimal: &'static str,
    pub group: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Language {
    pub code: &'static str,
    pub name: &'static str,
    pub native_name: &'static str,
    pub direction: Direction,
    pub plural: PluralRule,
    pub number: NumberFormat,
    pub speech_english: bool,
    pub time: milly_time::Locale,
    source: &'static str,
}

impl Language {
    pub fn text(&self, key: &str) -> Option<&'static str> {
        lookup_value(data(self), key)
    }

    pub fn data(&self) -> &'static Value {
        data(self)
    }
}

/// Supported interface languages. Add a language by adding its locale JSON and
/// one entry here; the runtime reads code/name/native name/direction/plurals,
/// number separators, speech model and date/time style from this metadata.
pub const LANGUAGES: [Language; 2] = [
    Language {
        code: "ru",
        name: "Russian",
        native_name: "Русский",
        direction: Direction::Ltr,
        plural: PluralRule::Russian,
        number: NumberFormat {
            decimal: ",",
            group: "\u{a0}",
        },
        speech_english: false,
        time: milly_time::RUSSIAN,
        source: include_str!("../assets/locales/ru.json"),
    },
    Language {
        code: "en",
        name: "English",
        native_name: "English",
        direction: Direction::Ltr,
        plural: PluralRule::OneOther,
        number: NumberFormat {
            decimal: ".",
            group: ",",
        },
        speech_english: true,
        time: milly_time::ENGLISH,
        source: include_str!("../assets/locales/en.json"),
    },
];

pub const DEFAULT_LANGUAGE: &str = "en";

fn data(language: &Language) -> &'static Value {
    static DATA: OnceLock<BTreeMap<&'static str, Value>> = OnceLock::new();
    let parsed = DATA.get_or_init(|| {
        LANGUAGES
            .iter()
            .map(|language| {
                let value =
                    serde_json::from_str(language.source).expect("embedded locale JSON is valid");
                (language.code, value)
            })
            .collect()
    });
    parsed
        .get(language.code)
        .expect("every registry language has parsed data")
}

fn lookup_value<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    key.split('.')
        .try_fold(value, |node, part| node.get(part))?
        .as_str()
}

fn resolve<'a>(active: &'a Value, fallback: &'a Value, key: &str) -> Option<&'a str> {
    lookup_value(active, key).or_else(|| lookup_value(fallback, key))
}

fn default_language() -> &'static Language {
    LANGUAGES
        .iter()
        .find(|language| language.code == DEFAULT_LANGUAGE)
        .expect("default language is registered")
}

/// Parsed BCP-47-style locale tag retained for routing and text direction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locale {
    tag: String,
    language: String,
}

impl Locale {
    pub fn parse(value: &str) -> Option<Locale> {
        let normalized = value.trim().replace('_', "-").to_ascii_lowercase();
        let parts: Vec<&str> = normalized
            .split('-')
            .filter(|part| !part.is_empty())
            .collect();
        let (&base, rest) = parts.split_first()?;
        if !(2..=8).contains(&base.len()) || !base.bytes().all(|byte| byte.is_ascii_alphabetic()) {
            return None;
        }
        if rest
            .iter()
            .any(|part| part.len() > 8 || !part.bytes().all(|byte| byte.is_ascii_alphanumeric()))
        {
            return None;
        }
        Some(Locale {
            tag: parts.join("-"),
            language: base.to_owned(),
        })
    }

    pub fn tag(&self) -> &str {
        &self.tag
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn direction(&self) -> Direction {
        language_for_base(&self.language)
            .map(|language| language.direction)
            .unwrap_or(Direction::Ltr)
    }
}

fn language_for_base(base: &str) -> Option<&'static Language> {
    LANGUAGES
        .iter()
        .find(|language| language.code.eq_ignore_ascii_case(base))
}

fn language_for_tag(tag: &str) -> Option<&'static Language> {
    let locale = Locale::parse(tag)?;
    LANGUAGES
        .iter()
        .find(|language| language.code.eq_ignore_ascii_case(locale.tag()))
        .or_else(|| language_for_base(locale.language()))
}

static ACTIVE: AtomicUsize = AtomicUsize::new(usize::MAX);

pub fn current_language() -> &'static Language {
    let index = ACTIVE.load(Ordering::Relaxed);
    if index < LANGUAGES.len() {
        &LANGUAGES[index]
    } else {
        default_language()
    }
}

/// Resolve a `ui.language` setting and system locale list: exact locale, then
/// base language, falling back to English.
fn chosen<I: Iterator<Item = String>>(
    setting: &str,
    system: impl FnOnce() -> I,
) -> Option<&'static Language> {
    if setting.trim().is_empty() {
        system().find_map(|locale| language_for_tag(&locale))
    } else {
        language_for_tag(setting)
    }
}

/// Set the active interface language from `ui.language`; empty or unknown
/// settings fall back to the first supported system locale, then English.
pub fn set_language(setting: &str) {
    let language = chosen(setting, sys_locale::get_locales).unwrap_or_else(default_language);
    let index = LANGUAGES
        .iter()
        .position(|candidate| candidate.code == language.code)
        .expect("chosen language is registered");
    ACTIVE.store(index, Ordering::Relaxed);
    clear_missing_internal();
}

pub fn locale(code: &str) -> &'static Value {
    let language = language_for_tag(code).unwrap_or_else(default_language);
    data(language)
}

fn missing_registry() -> &'static Mutex<BTreeSet<(String, String)>> {
    static MISSING: OnceLock<Mutex<BTreeSet<(String, String)>>> = OnceLock::new();
    MISSING.get_or_init(|| Mutex::new(BTreeSet::new()))
}

fn record_missing(language: &str, key: &str) {
    if let Ok(mut missing) = missing_registry().lock() {
        missing.insert((language.to_owned(), key.to_owned()));
    }
}

fn clear_missing_internal() {
    if let Ok(mut missing) = missing_registry().lock() {
        missing.clear();
    }
}

#[cfg(test)]
fn missing_keys() -> Vec<(String, String)> {
    missing_registry()
        .lock()
        .map(|missing| missing.iter().cloned().collect())
        .unwrap_or_default()
}

#[cfg(test)]
fn missing_count() -> usize {
    missing_registry()
        .lock()
        .map(|missing| missing.len())
        .unwrap_or(0)
}

#[cfg(test)]
fn clear_missing_keys() {
    clear_missing_internal();
}

fn translate(key: &str) -> Option<&'static str> {
    let active = current_language();
    if let Some(text) = active.text(key) {
        return Some(text);
    }
    record_missing(active.code, key);
    if let Some(base) = language_for_base(active.code)
        && base.code != active.code
        && let Some(text) = base.text(key)
    {
        return Some(text);
    }
    if active.code != DEFAULT_LANGUAGE
        && let Some(text) = resolve(data(active), data(default_language()), key)
    {
        return Some(text);
    }
    None
}

/// Translate `key`; missing keys fall back to the base language, then English,
/// and finally pass through as the key itself.
pub fn t(key: &str) -> String {
    translate(key).unwrap_or(key).to_owned()
}

/// Translate `key` and replace `{{name}}` placeholders.
pub fn t_with(key: &str, params: &[(&str, &str)]) -> String {
    let mut text = t(key);
    for (name, value) in params {
        text = text.replace(&format!("{{{{{name}}}}}"), value);
    }
    text
}

/// Choose a plural form (`.one`, `.few`, `.many`, `.other`) and replace
/// `{{count}}`.
pub fn plural(key: &str, count: u64) -> String {
    let form = current_language().plural.form(count);
    let template = translate(&format!("{key}.{form}"))
        .or_else(|| translate(&format!("{key}.other")))
        .unwrap_or(key);
    template.replace("{{count}}", &count.to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum IssueKind {
    Missing,
    Extra,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LocaleIssue {
    pub language: String,
    pub key: String,
    pub kind: IssueKind,
}

fn collect_keys(value: &Value, prefix: &str, out: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let path = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                collect_keys(child, &path, out);
            }
        }
        _ => {
            out.insert(prefix.to_owned());
        }
    }
}

fn plural_extra(key: &str, english: &BTreeSet<String>) -> bool {
    let Some((base, form)) = key.rsplit_once('.') else {
        return false;
    };
    matches!(form, "few" | "many" | "zero" | "two")
        && (english.contains(&format!("{base}.one")) || english.contains(&format!("{base}.other")))
}

/// Compare every registered locale with the canonical English key set and
/// report missing keys and unexpected extra keys.
pub fn audit_locales() -> Vec<LocaleIssue> {
    let english = data(default_language());
    let mut english_keys = BTreeSet::new();
    collect_keys(english, "", &mut english_keys);
    let mut issues = BTreeSet::new();
    for language in &LANGUAGES {
        if language.code == DEFAULT_LANGUAGE {
            continue;
        }
        let mut keys = BTreeSet::new();
        collect_keys(data(language), "", &mut keys);
        for key in &english_keys {
            if !keys.contains(key) {
                issues.insert(LocaleIssue {
                    language: language.code.to_owned(),
                    key: key.clone(),
                    kind: IssueKind::Missing,
                });
            }
        }
        for key in &keys {
            if !english_keys.contains(key) && !plural_extra(key, &english_keys) {
                issues.insert(LocaleIssue {
                    language: language.code.to_owned(),
                    key: key.clone(),
                    kind: IssueKind::Extra,
                });
            }
        }
    }
    issues.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::MutexGuard;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn lock() -> MutexGuard<'static, ()> {
        TEST_LOCK.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn language(code: &str) -> &'static Language {
        LANGUAGES
            .iter()
            .find(|language| language.code == code)
            .expect("registered language")
    }

    #[test]
    fn russian_plurals_and_params() {
        let _guard = lock();
        set_language("ru");
        assert_eq!(plural("fileTree.dragCount", 1), "1 заметка");
        assert_eq!(plural("fileTree.dragCount", 3), "3 заметки");
        assert_eq!(plural("fileTree.dragCount", 12), "12 заметок");
        assert_eq!(t_with("confirm.deleteMany", &[("count", "5")]), "Удалить 5");
        assert_eq!(t("нет.такого.ключа"), "нет.такого.ключа");
        set_language("en");
        assert_eq!(t("common.delete"), "Delete");
    }

    #[test]
    fn automatic_language_takes_the_first_supported_system_language() {
        let _guard = lock();
        let system = |locales: &'static [&'static str]| {
            move || locales.iter().map(|locale| (*locale).to_owned())
        };
        let code = |language: Option<&'static Language>| language.map(|language| language.code);
        assert_eq!(code(chosen("", system(&["ru-RU", "en-US"]))), Some("ru"));
        assert_eq!(
            code(chosen("", system(&["uk-UA", "ru_RU", "en"]))),
            Some("ru")
        );
        assert_eq!(
            code(chosen("", system(&["de-DE", "en-GB", "ru"]))),
            Some("en")
        );
        assert_eq!(code(chosen("", system(&["de-DE", "fr"]))), None);
        assert_eq!(code(chosen("", system(&[]))), None);
        assert_eq!(code(chosen("en", system(&["ru-RU"]))), Some("en"));
        assert_eq!(code(chosen("ru", system(&["en-US"]))), Some("ru"));
        set_language("unknown");
        assert_eq!(current_language().code, DEFAULT_LANGUAGE);
    }

    #[test]
    fn locale_metadata_and_bcp47_parsing() {
        let _guard = lock();
        let parsed = Locale::parse("ru_RU").expect("valid locale");
        assert_eq!(parsed.tag(), "ru-ru");
        assert_eq!(parsed.language(), "ru");
        assert_eq!(parsed.direction(), Direction::Ltr);
        assert!(Locale::parse("not a locale").is_none());
        assert!(Locale::parse("").is_none());
        let ru = language("ru");
        let en = language("en");
        assert_eq!(ru.native_name, "Русский");
        assert_eq!(ru.plural, PluralRule::Russian);
        assert_eq!(
            ru.number,
            NumberFormat {
                decimal: ",",
                group: "\u{a0}"
            }
        );
        assert_eq!(
            en.number,
            NumberFormat {
                decimal: ".",
                group: ","
            }
        );
        assert_eq!(ru.plural.form(1), "one");
        assert_eq!(ru.plural.form(3), "few");
        assert_eq!(ru.plural.form(12), "many");
        assert_eq!(en.plural.form(1), "one");
        assert_eq!(en.plural.form(2), "other");
        assert!(!ru.speech_english && en.speech_english);
        assert_eq!(ru.time.time_24h, true);
        assert_eq!(en.time.time_24h, false);
        assert_eq!(
            language_for_tag("en-GB").map(|language| language.code),
            Some("en")
        );
        assert_eq!(locale("unknown")["common"].is_object(), true);
    }

    #[test]
    fn english_is_canonical_and_contains_every_russian_key() {
        let _guard = lock();
        let en = language("en");
        let ru = language("ru");
        let mut en_keys = BTreeSet::new();
        let mut ru_keys = BTreeSet::new();
        collect_keys(en.data(), "", &mut en_keys);
        collect_keys(ru.data(), "", &mut ru_keys);
        assert!(!en_keys.is_empty());
        for key in &en_keys {
            assert!(en.text(key).is_some(), "missing English key {key}");
            assert!(
                ru_keys.contains(key) || key.ends_with(".one") || key.ends_with(".other"),
                "missing Russian key {key}"
            );
        }
        for key in &ru_keys {
            if !en_keys.contains(key) {
                assert!(
                    key.ends_with(".few") || key.ends_with(".many"),
                    "unexpected Russian-only key {key}"
                );
            }
        }
        assert_eq!(audit_locales(), Vec::new());
    }

    #[test]
    fn missing_keys_are_counted_and_cleared() {
        let _guard = lock();
        set_language("ru");
        clear_missing_keys();
        assert_eq!(missing_count(), 0);
        assert_eq!(t("no.such.key"), "no.such.key");
        assert_eq!(missing_count(), 1);
        assert_eq!(
            missing_keys(),
            vec![("ru".to_owned(), "no.such.key".to_owned())]
        );
        clear_missing_keys();
        assert_eq!(missing_count(), 0);
        set_language("en");
    }

    #[test]
    fn a_missing_translation_falls_back_to_english_value() {
        let primary: Value =
            serde_json::from_str(r#"{"a":"A ru","nested":{"only":"ru"}}"#).unwrap();
        let fallback: Value = serde_json::from_str(r#"{"a":"A en","b":"B en"}"#).unwrap();
        assert_eq!(lookup_value(&primary, "a"), Some("A ru"));
        assert_eq!(lookup_value(&primary, "b"), None);
        assert_eq!(resolve(&primary, &fallback, "a"), Some("A ru"));
        assert_eq!(resolve(&primary, &fallback, "b"), Some("B en"));
        assert_eq!(lookup_value(&primary, "nested.only"), Some("ru"));
        assert_eq!(resolve(&primary, &fallback, "absent"), None);
    }
}
