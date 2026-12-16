//! Thin adapter: changes live in `milly-editor`; rope diffing stays in native.

pub use milly_editor::change::*;

pub fn between(old: &crop::Rope, new: &crop::Rope) -> Vec<Change> {
    let lines = pieces(&old.to_string(), &new.to_string(), |c| c == '\n');
    let words = lines.into_iter().flat_map(|line| {
        let start = line.at;
        pieces(&line.removed, &line.inserted, char::is_whitespace).into_iter().map(move |word| Change { at: start + word.at, ..word })
    });
    words.map(|word| narrowed(word, usize::MAX)).collect()
}

fn pieces(old: &str, new: &str, ends: fn(char) -> bool) -> Vec<Change> {
    let (before, after): (Vec<&str>, Vec<&str>) = (old.split_inclusive(ends).collect(), new.split_inclusive(ends).collect());
    let (mut at, mut row, mut changes) = (0, 0, Vec::new());
    for hunk in aquilum_core::documents::merge::line_diff::line_diff(&before, &after).hunks {
        at += before[row..hunk.from].concat().len();
        let change = Change { at, removed: before[hunk.from..hunk.to].concat(), inserted: hunk.lines.concat() };
        at += change.inserted.len();
        row = hunk.to;
        changes.push(change);
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn follow(old: &str, new: &str) -> String {
        let at = old.find('|').unwrap();
        let old = old.replace('|', "");
        let changes = between(&crop::Rope::from(old.as_str()), &crop::Rope::from(new.replace('|', "").as_str()));
        let new = new.replace('|', "");
        let mut moved = map(at, &changes);
        while !new.is_char_boundary(moved) {
            moved -= 1;
        }
        format!("{}|{}", &new[..moved], &new[moved..])
    }

    #[test]
    fn a_place_follows_its_text_into_a_whole_new_version() {
        for (old, new) in [
            ("Привет| мир", "Привет| мир"),
            ("Привет| мир", "Новый Привет| мир"),
            ("Привет| мир", "Привет| мир там"),
            ("Привет|", "Привет большой|"),
            ("абв|\nмир", "абв|\nмир!"),
            ("Строка.\nЗаголовок| текст.\n\nАбзац", "Строка.\nЗаголовок| текст.\n\nАбзац продолжение"),
            ("Абзац\n\nЗаголовок| текст\n\nКонец", "Абзац!\n\nЗаголовок| текст\n\nКонец?"),
            ("а\nб|\nв", "а\n|в"),
            ("а\nб|\nв", "а\nx|\nв"),
            ("а\nб|б\nв", "а\nX|\nв"),
            ("аб|в", "ав|в"),
            ("|", "текст|"),
            ("текст|", "|"),
            ("а|", "а\n|"),
            ("а\n|", "а|"),
            ("длинный|", "\n\nдлинный|"),
            ("x\ny|\nz", "x\nz\ny|\nz"),
            ("один два| три", "новый один два| три!"),
            ("один| два три", "новый один| два три!"),
            ("один два| три", "один X| три"),
            ("а б| в г", "а д: б| в г е"),
            ("Заголовок| текст", "Заголовок| текст."),
        ] {
            assert_eq!(follow(old, new), new, "{old:?}");
        }
    }
}
