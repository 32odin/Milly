//! Book callout header parsing shared with the native embed builder.

use milly_content::wiki::{split, strip_markdown_extension};

pub fn book_header(header: &str) -> (bool, String, String) {
    let header = header.trim();
    let Some(rest) = header.strip_prefix("[[") else {
        return (
            false,
            header.to_owned(),
            strip_markdown_extension(header).to_owned(),
        );
    };
    let link = split(rest.find("]]").map_or(rest, |close| &rest[..close]));
    (
        true,
        link.note.to_owned(),
        strip_markdown_extension(link.label.unwrap_or(link.note)).to_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::book_header;

    #[test]
    fn book_headers_split_note_alias_and_extension() {
        assert_eq!(
            book_header(" [[Книга]] "),
            (true, "Книга".into(), "Книга".into())
        );
        assert_eq!(
            book_header("[[Папка/Книга.MD|Красивое имя]]"),
            (true, "Папка/Книга.MD".into(), "Красивое имя".into())
        );
        assert_eq!(
            book_header("[[Книга.md#Глава 1]]"),
            (true, "Книга.md".into(), "Книга".into())
        );
        assert_eq!(book_header("[[a|b|c]]"), (true, "a".into(), "b|c".into()));
        assert_eq!(
            book_header("[[Книга]] и ещё"),
            (true, "Книга".into(), "Книга".into())
        );
        assert_eq!(
            book_header("C# in depth.MD"),
            (false, "C# in depth.MD".into(), "C# in depth".into())
        );
    }
}
