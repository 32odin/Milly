use std::path::{Path, PathBuf};

use aquilum_core::Core;
use aquilum_core::files::document::read_text;
use aquilum_core::files::gate;
use aquilum_core::history::Source;

use crate::placeholders::apply_placeholders;
use crate::frontmatter::{self, AUTHOR, BOOK_COVER, BOOK_FILE, BOOK_TYPE, COVER, CREATED, PAGE_COVER, PAGES, RATING, READ_PERCENT, STATUS, TAGS, TYPE};

const CREATED_PLACEHOLDER: &str = "{{date:DD-MM-YYYY}} | ({{time:HH:mm}})";
const BOOK_TEMPLATE: &str = "Book.md";

fn links_tail(newlines: usize) -> String {
    format!("{}***\n\n{}\n- [[]]\n", "\n".repeat(newlines), crate::i18n::t("settings.templates.linksHeading"))
}

fn note_starter() -> String {
    let fields = [(CREATED, CREATED_PLACEHOLDER), (TAGS, "[]"), (AUTHOR, ""), ("source", "")];
    frontmatter::template(&fields) + &links_tail(4)
}

fn book_starter() -> String {
    let tags = format!("[{}, ]", crate::i18n::t("settings.templates.bookTag"));
    let fields = [
        (CREATED, CREATED_PLACEHOLDER),
        (COVER, "true"),
        (TYPE, BOOK_TYPE),
        (AUTHOR, ""),
        (STATUS, "to-read"),
        (PAGES, ""),
        (TAGS, tags.as_str()),
        (RATING, "0"),
        (BOOK_COVER, ""),
        (PAGE_COVER, "pattern:tunnel"),
        (BOOK_FILE, ""),
        (READ_PERCENT, ""),
    ];
    frontmatter::template(&fields) + &links_tail(3)
}

pub fn template_text(path: &Path) -> String {
    apply_placeholders(&read_text(path).unwrap_or_default())
}

pub fn book_note_text(templates: Option<&Path>) -> String {
    templates.map(|folder| folder.join(BOOK_TEMPLATE)).filter(|path| path.is_file()).map_or_else(|| apply_placeholders(&book_starter()), |path| template_text(&path))
}

pub fn write_starters(core: &Core, folder: &Path) -> Vec<PathBuf> {
    if let Err(error) = std::fs::create_dir_all(folder) {
        report!("папка шаблонов не создана: {error}");
        return Vec::new();
    }
    let mut created = Vec::new();
    for (name, content) in [("Note.md", note_starter()), (BOOK_TEMPLATE, book_starter())] {
        let path = folder.join(name);
        if path.exists() {
            continue;
        }
        match gate::create(core, &path, &content, Source::Me, None) {
            Ok(_) => created.push(path),
            Err(error) => report!("{} не создан: {error:?}", path.display()),
        }
    }
    created
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starters_keep_their_text_and_have_valid_frontmatter() {
        let _lock = crate::i18n::locked("ru");
        assert_eq!(note_starter(), "---\ncreated: {{date:DD-MM-YYYY}} | ({{time:HH:mm}})\ntags: []\nauthor: \nsource: \n---\n\n\n\n\n***\n\nСсылки:\n- [[]]\n");
        let book = book_starter();
        assert_eq!(book, "---\ncreated: {{date:DD-MM-YYYY}} | ({{time:HH:mm}})\ncover: true\ntype: book\nauthor: \nstatus: to-read\npages: \ntags: [книга, ]\nrating: 0\nBook_cover: \nPage_cover: pattern:tunnel\nПуть к файлу: \nread_percent: \n---\n\n\n\n***\n\nСсылки:\n- [[]]\n");
        assert!(frontmatter::end(&book).is_some_and(|end| book[end..].starts_with("\n\n\n\n***")));
        assert!(frontmatter::parse(&book).is_some_and(|fields| fields.is_book() && fields.has_page_cover()));
    }

    #[test]
    fn starters_follow_the_interface_language() {
        let _lock = crate::i18n::locked("en");
        let note = note_starter();
        assert!(note.contains("Links:\n- [[]]"));
        let book = book_starter();
        assert!(book.contains("tags: [book, ]"));
        assert!(book.contains("Links:\n- [[]]"));
        assert!(frontmatter::parse(&book).is_some_and(|fields| fields.is_book()));
    }

    #[test]
    fn crlf_templates_reach_the_editor_without_carriage_returns() {
        let dir = crate::test_dir::tempdir();
        let path = dir.path().join("Книга.md");
        std::fs::write(&path, "---\r\ntype: book\r\n---\r\n\r\nСсылки:\r\n- [[]]\r\n").unwrap();
        let text = template_text(&path);
        assert!(!text.contains('\r'));
        assert!(frontmatter::parse(&text).is_some_and(|fields| fields.is_book()));
    }
}
