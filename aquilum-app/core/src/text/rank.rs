//! Case-insensitive query ranking with prefix matches first.

use super::matcher::{IGNORE_CASE, Matcher};

/// Indices of items matching `query`, with matches starting at the beginning
/// placed before inner matches while preserving original order.
pub fn order<S: AsRef<str>>(items: &[S], query: &str) -> Vec<usize> {
    let matcher = Matcher::new(query.trim(), IGNORE_CASE);
    let found = items.iter().enumerate().filter_map(|(index, item)| {
        Some((
            index,
            if matcher.is_empty() {
                0
            } else {
                matcher.first(item.as_ref())?.start
            },
        ))
    });
    let (mut first, rest): (Vec<_>, Vec<_>) = found.partition(|&(_, at)| at == 0);
    first.extend(rest);
    first.into_iter().map(|(index, _)| index).collect()
}

/// Matching items as owned strings in ranked order.
pub fn rank<S: AsRef<str>>(items: &[S], query: &str) -> Vec<String> {
    order(items, query)
        .into_iter()
        .map(|index| items[index].as_ref().to_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::rank;

    #[test]
    fn prefix_matches_come_first_and_case_is_ignored() {
        let items = [
            "page_cover_position",
            "Page_cover",
            "cover",
            "Book_cover",
            "Файл в файле",
        ];
        assert_eq!(
            rank(&items, "COVER"),
            ["cover", "page_cover_position", "Page_cover", "Book_cover"]
        );
        assert_eq!(rank(&items, "book"), ["Book_cover"]);
        assert_eq!(rank(&items, "файл"), ["Файл в файле"]);
        assert_eq!(rank(&items, "page"), ["page_cover_position", "Page_cover"]);
        assert_eq!(rank(&items, ""), items);
    }
}
