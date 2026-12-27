//! Editor spellchecking.
//!
//! Word extraction and suggestion caching are portable; the dictionary backend
//! uses the Windows Spell Checking API on Windows (system languages and
//! suggestions) and stays inert where no native backend exists yet.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

thread_local! {
    static CACHE: RefCell<HashMap<String, Option<Vec<String>>>> = RefCell::new(HashMap::new());
    static EXCEPTIONS: RefCell<std::collections::HashSet<String>> = RefCell::new(std::collections::HashSet::new());
    #[cfg(test)]
    static TEST_WORDS: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    #[cfg(test)]
    static TEST_SYSTEM: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn is_supported_script(word: &str) -> bool {
    let mut latin = false;
    let mut cyrillic = false;
    for c in word.chars().filter(|c| c.is_alphabetic()) {
        if ('\u{0400}'..='\u{04ff}').contains(&c) {
            cyrillic = true;
        } else if c.is_ascii_alphabetic() || ('\u{00c0}'..='\u{024f}').contains(&c) {
            latin = true;
        } else {
            return false;
        }
    }
    latin || cyrillic
}

fn ignored_token(text: &str, range: &Range<usize>) -> bool {
    let before = &text[..range.start];
    let token_start = before.rfind(char::is_whitespace).map_or(0, |at| {
        at + before[at..].chars().next().map_or(1, char::len_utf8)
    });
    let after = &text[range.end..];
    let token_end = range.end + after.find(char::is_whitespace).unwrap_or(after.len());
    let token = &text[token_start..token_end];
    token.chars().any(|c| {
        c.is_ascii_digit()
            || matches!(
                c,
                ':' | '/' | '\\' | '@' | '`' | '_' | '<' | '>' | '=' | '&' | '#' | '[' | ']'
            )
    })
}

/// Byte ranges of words in a plain paragraph worth checking.
pub fn word_ranges(text: &str) -> Vec<Range<usize>> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut ranges = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].1.is_alphabetic() {
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        while i < chars.len() {
            let (_, c) = chars[i];
            if c.is_alphabetic()
                || matches!(c, '\'' | '\u{2019}')
                    && chars
                        .get(i + 1)
                        .is_some_and(|(_, next)| next.is_alphabetic())
            {
                i += 1;
            } else {
                break;
            }
        }
        let end = if i < chars.len() {
            chars[i].0
        } else {
            text.len()
        };
        let range = chars[start].0..end;
        let word = &text[range.clone()];
        let letters = word.chars().filter(|c| c.is_alphabetic()).count();
        let upper = word
            .chars()
            .filter(|c| c.is_alphabetic())
            .all(|c| !c.is_lowercase());
        if letters < 2 || upper || !is_supported_script(word) || ignored_token(text, &range) {
            continue;
        }
        ranges.push(range);
    }
    ranges
}

fn case_like(source: &str, suggestion: String) -> String {
    let mut source_chars = source.chars().filter(|c| c.is_alphabetic());
    let Some(first) = source_chars.next() else {
        return suggestion;
    };
    if source_chars.all(|c| !c.is_lowercase()) && first.is_uppercase() {
        return suggestion.to_uppercase();
    }
    if first.is_uppercase() {
        let mut chars = suggestion.chars();
        if let Some(head) = chars.next() {
            return head.to_uppercase().chain(chars).collect();
        }
    }
    suggestion
}

/// Replace the user's spellcheck exception dictionary. Words are matched
/// case-insensitively; changing the list clears cached suggestions.
pub fn set_exceptions(words: impl IntoIterator<Item = String>) {
    let next: std::collections::HashSet<String> = words
        .into_iter()
        .map(|word| word.trim().to_lowercase())
        .filter(|word| !word.is_empty())
        .collect();
    let changed = EXCEPTIONS.with(|cell| {
        let mut current = cell.borrow_mut();
        let changed = *current != next;
        *current = next;
        changed
    });
    if changed {
        CACHE.with(|cache| cache.borrow_mut().clear());
    }
}

fn excepted(word: &str) -> bool {
    let lower = word.to_lowercase();
    EXCEPTIONS.with(|cell| cell.borrow().contains(&lower))
}

/// Suggestions for a misspelled word, or `None` when the word is accepted.
pub fn suggestions(word: &str) -> Option<Vec<String>> {
    if excepted(word) {
        return None;
    }
    #[cfg(test)]
    {
        if let Some(result) = test_suggestions(word) {
            return result.map(|items| {
                items
                    .into_iter()
                    .take(5)
                    .map(|item| case_like(word, item))
                    .collect()
            });
        }
        if !TEST_SYSTEM.with(std::cell::Cell::get) {
            return None;
        }
    }
    if let Some(hit) = CACHE.with(|cache| cache.borrow().get(word).cloned()) {
        return hit;
    }
    let result = backend_suggestions(word);
    let result = result.map(|items| {
        items
            .into_iter()
            .take(5)
            .map(|item| case_like(word, item))
            .collect()
    });
    CACHE.with(|cache| {
        cache.borrow_mut().insert(word.to_owned(), result.clone());
    });
    result
}

/// All misspelled words in one plain paragraph.
pub fn misspellings(text: &str) -> Vec<Range<usize>> {
    word_ranges(text)
        .into_iter()
        .filter(|range| suggestions(&text[range.clone()]).is_some())
        .collect()
}

/// The misspelled word containing (or touching) a byte offset.
pub fn misspelled_at(text: &str, offset: usize) -> Option<Range<usize>> {
    let offset = offset.min(text.len());
    word_ranges(text)
        .into_iter()
        .find(|range| range.start <= offset && offset <= range.end)
        .filter(|range| suggestions(&text[range.clone()]).is_some())
}

#[cfg(test)]
pub fn set_test_words(words: &[&str]) {
    TEST_WORDS.with(|cell| {
        *cell.borrow_mut() = Some(words.iter().map(|word| (*word).to_owned()).collect())
    });
}

#[cfg(test)]
pub fn clear_test_words() {
    TEST_WORDS.with(|cell| *cell.borrow_mut() = None);
    TEST_SYSTEM.with(|cell| cell.set(false));
    EXCEPTIONS.with(|cell| cell.borrow_mut().clear());
    CACHE.with(|cache| cache.borrow_mut().clear());
}

#[cfg(test)]
pub fn use_system_backend(on: bool) {
    TEST_SYSTEM.with(|cell| cell.set(on));
    CACHE.with(|cache| cache.borrow_mut().clear());
}

#[cfg(test)]
fn test_suggestions(word: &str) -> Option<Option<Vec<String>>> {
    let words = TEST_WORDS.with(|cell| cell.borrow().clone())?;
    if words.iter().any(|known| known.eq_ignore_ascii_case(word)) {
        return Some(None);
    }
    let limit = if word.chars().count() <= 4 { 1 } else { 2 };
    let mut scored: Vec<(usize, String)> = words
        .into_iter()
        .map(|candidate| {
            (
                edit_distance(&word.to_lowercase(), &candidate.to_lowercase()),
                candidate,
            )
        })
        .filter(|(distance, _)| *distance <= limit)
        .collect();
    scored.sort();
    Some(Some(
        scored
            .into_iter()
            .map(|(_, candidate)| candidate)
            .take(5)
            .collect(),
    ))
}

#[cfg(test)]
pub(crate) fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        current[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            current[j + 1] = (prev[j + 1] + 1).min(current[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut current);
    }
    prev[b.len()]
}

/// Release cached spell-checker COM objects while the UI thread and process
/// are still healthy. Releasing an out-of-process COM proxy from a
/// thread-local destructor during `ExitProcess` can block in
/// `CoWaitForMultipleHandles` and leave a zombie process with a live window.
pub fn release_backend() {
    #[cfg(target_os = "windows")]
    windows_backend::release_backend();
}

#[cfg(target_os = "windows")]
fn backend_suggestions(word: &str) -> Option<Vec<String>> {
    windows_backend::suggestions(word)
}

#[cfg(not(target_os = "windows"))]
fn backend_suggestions(_word: &str) -> Option<Vec<String>> {
    None
}

#[cfg(all(test, target_os = "windows"))]
pub(crate) fn backend_loaded() -> bool {
    windows_backend::backend_loaded()
}

#[cfg(target_os = "windows")]
mod windows_backend {
    use std::cell::{Cell, RefCell};

    use windows::Win32::Globalization::{ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        CoTaskMemFree,
    };
    use windows::core::{HSTRING, PWSTR};

    thread_local! {
        static COM_READY: Cell<bool> = const { Cell::new(false) };
        static CHECKERS: RefCell<Option<Checkers>> = const { RefCell::new(None) };
    }

    struct Checkers {
        russian: Option<ISpellChecker>,
        english: Option<ISpellChecker>,
    }

    fn ensure_com() {
        COM_READY.with(|ready| {
            if !ready.get() {
                let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
                ready.set(true);
            }
        });
    }

    fn free_string(pointer: PWSTR) -> String {
        if pointer.0.is_null() {
            return String::new();
        }
        let text = unsafe { pointer.to_string() }.unwrap_or_default();
        unsafe { CoTaskMemFree(Some(pointer.0.cast())) };
        text
    }

    fn create(factory: &ISpellCheckerFactory, tag: &str) -> Option<ISpellChecker> {
        let tag = HSTRING::from(tag);
        unsafe { factory.CreateSpellChecker(&tag) }.ok()
    }

    fn with_checkers<T>(body: impl FnOnce(&Checkers) -> T) -> Option<T> {
        ensure_com();
        CHECKERS.with(|cell| {
            if cell.borrow().is_none() {
                let factory: ISpellCheckerFactory =
                    unsafe { CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER) }
                        .ok()?;
                let checkers = Checkers {
                    russian: create(&factory, "ru-RU"),
                    english: create(&factory, "en-US"),
                };
                *cell.borrow_mut() = Some(checkers);
            }
            cell.borrow().as_ref().map(body)
        })
    }

    fn cyrillic(word: &str) -> bool {
        word.chars().any(|c| ('\u{0400}'..='\u{04ff}').contains(&c))
    }

    fn checker_for<'a>(checkers: &'a Checkers, word: &str) -> Option<&'a ISpellChecker> {
        if cyrillic(word) {
            checkers.russian.as_ref()
        } else {
            checkers.english.as_ref()
        }
    }

    pub(super) fn release_backend() {
        let _ = CHECKERS.try_with(|cell| {
            if let Ok(mut checkers) = cell.try_borrow_mut() {
                *checkers = None;
            }
        });
    }

    #[cfg(test)]
    pub(super) fn backend_loaded() -> bool {
        CHECKERS
            .try_with(|cell| cell.try_borrow().is_ok_and(|checkers| checkers.is_some()))
            .unwrap_or(false)
    }

    pub(super) fn suggestions(word: &str) -> Option<Vec<String>> {
        with_checkers(|checkers| {
            let checker = checker_for(checkers, word)?;
            let wide = HSTRING::from(word);
            let errors = unsafe { checker.Check(&wide) }.ok()?;
            let mut error = None;
            let more = unsafe { errors.Next(&mut error) };
            if more.is_ok() && error.is_none() {
                return None;
            }
            let suggested = unsafe { checker.Suggest(&wide) }.ok()?;
            let mut output = Vec::new();
            loop {
                let mut one = [PWSTR::null()];
                let mut fetched = 0u32;
                let result = unsafe { suggested.Next(&mut one, Some(&mut fetched)) };
                if !result.is_ok() || fetched == 0 || one[0].0.is_null() {
                    break;
                }
                let candidate = free_string(one[0]);
                if !candidate.is_empty() && !candidate.eq_ignore_ascii_case(word) {
                    output.push(candidate);
                }
                if output.len() >= 5 {
                    break;
                }
            }
            Some(output)
        })
        .flatten()
    }
}
