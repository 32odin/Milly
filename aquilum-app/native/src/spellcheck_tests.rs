use crate::spellcheck::{
    clear_test_words, edit_distance, misspelled_at, misspellings, set_exceptions, set_test_words,
    suggestions, word_ranges,
};

#[test]
fn extracts_words_and_skips_urls_code_and_acronyms() {
    let text = "helo `cdoe` https://example.com/word API well-known";
    let words: Vec<&str> = word_ranges(text)
        .into_iter()
        .map(|range| &text[range])
        .collect();
    assert_eq!(words, ["helo", "well", "known"]);
    assert_eq!(edit_distance("helo", "hello"), 1);
}

#[test]
fn test_dictionary_finds_misspellings_and_suggestions() {
    set_test_words(&["hello", "help", "world", "word"]);
    assert_eq!(suggestions("hello"), None);
    assert_eq!(
        suggestions("Helo"),
        Some(vec!["Hello".into(), "Help".into()])
    );
    assert_eq!(
        suggestions("wold"),
        Some(vec!["word".into(), "world".into()])
    );

    let text = "helo world wold";
    let ranges = misspellings(text);
    assert_eq!(
        ranges
            .iter()
            .map(|range| &text[range.clone()])
            .collect::<Vec<_>>(),
        ["helo", "wold"]
    );
    assert_eq!(misspelled_at(text, 2), Some(0..4));
    assert_eq!(misspelled_at(text, 6), None);
    assert_eq!(misspelled_at(text, 12), Some(11..15));
    clear_test_words();
}

#[test]
fn user_exceptions_are_accepted_without_changing_the_dictionary() {
    set_test_words(&["hello", "world"]);
    set_exceptions(["Helo".to_owned(), "wrold".to_owned()]);
    assert_eq!(suggestions("helo"), None, "exceptions are case-insensitive");
    let text = "helo world wrold";
    assert_eq!(misspellings(text), Vec::<std::ops::Range<usize>>::new());
    set_exceptions(Vec::new());
    assert!(suggestions("helo").is_some(), "clearing the list checks the word again");
    clear_test_words();
}

#[cfg(target_os = "windows")]
#[test]
fn windows_system_dictionary_flags_typos_and_suggests_corrections() {
    use crate::spellcheck::use_system_backend;
    clear_test_words();
    use_system_backend(true);
    assert_eq!(suggestions("hello"), None);
    let english = suggestions("helo").expect("English typo is detected");
    assert!(
        english
            .iter()
            .any(|suggestion| suggestion.eq_ignore_ascii_case("hello")),
        "expected hello suggestions, got {english:?}"
    );
    let russian = suggestions("превет").expect("Russian typo is detected");
    assert!(
        russian
            .iter()
            .any(|suggestion| suggestion.eq_ignore_ascii_case("привет")),
        "expected привет suggestions, got {russian:?}"
    );
    clear_test_words();
    crate::spellcheck::release_backend();
}

#[cfg(target_os = "windows")]
#[test]
fn releasing_the_spellcheck_backend_clears_cached_com_objects() {
    use crate::spellcheck::{backend_loaded, release_backend, use_system_backend};
    clear_test_words();
    use_system_backend(true);
    assert!(suggestions("helo").is_some());
    assert!(backend_loaded(), "the system backend caches its COM checkers");
    release_backend();
    assert!(!backend_loaded(), "release drops the cached COM checkers");
    use_system_backend(true);
    assert!(suggestions("helo").is_some());
    assert!(backend_loaded(), "the backend can initialize again after release");
    release_backend();
    clear_test_words();
}
