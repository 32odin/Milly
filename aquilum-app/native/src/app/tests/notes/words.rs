use super::*;
use crate::i18n::t_with;

fn words(h: &Harness) -> String {
    let caption = h.app.note_ids.as_ref().unwrap().bar.words.unwrap();
    caption.get(&h.root).unwrap().inner().text().to_owned()
}

#[test]
fn the_word_count_skips_frontmatter_and_markdown_markers() {
    let mut h = Harness::new();
    let note = h.write_note(
        "Заметка.md",
        "---\ntags: [a]\n---\n# Заголовок\n\nдва слова.\n",
    );
    h.open(note);

    assert_eq!(
        words(&h),
        t_with("editor.wordCount", &[("count", "3")]),
        "frontmatter и решётка не считаются словами"
    );

    h.replace_body("# Заголовок\n\nодно\n");
    assert_eq!(words(&h), t_with("editor.wordCount", &[("count", "3")]), "пересчёт отложен на время ввода");
    assert!(h.app.deadline().is_some());

    h.app.tick(&mut h.root, std::time::Instant::now() + std::time::Duration::from_millis(200));
    assert_eq!(words(&h), t_with("editor.wordCount", &[("count", "2")]));
}
