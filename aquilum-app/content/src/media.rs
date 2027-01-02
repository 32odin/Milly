pub const EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];
pub const BOOK_EXTENSIONS: [&str; 7] = ["epub", "fb2", "mobi", "azw3", "azw", "prc", "pdf"];
pub const VIEW_EXTENSIONS: [&str; 2] = ["base", "canvas"];
pub const VIDEO_EXTENSIONS: [&str; 7] = ["mp4", "webm", "ogv", "ogg", "mov", "m4v", "mkv"];
/// Every media file the vault lists, including formats shown without decoding
/// (`svg`, `avif`, `ico`).
pub const MEDIA_EXTENSIONS: [&str; 16] = [
    "png", "jpg", "jpeg", "gif", "webp", "svg", "bmp", "avif", "ico", "mp4", "webm", "ogv",
    "ogg", "mov", "m4v", "mkv",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKind {
    Image,
    Video,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewKind {
    Base,
    Canvas,
}

pub fn extension(source: &str) -> Option<&str> {
    let path = source.split(['?', '#']).next()?;
    let name = path.rsplit(['/', '\\']).next()?;
    name.rsplit_once('.').filter(|(stem, extension)| !stem.is_empty() && !extension.is_empty()).map(|(_, extension)| extension)
}

pub fn kind(source: &str) -> Option<MediaKind> {
    let extension = extension(source)?;
    let among = |list: &[&str]| list.iter().any(|known| extension.eq_ignore_ascii_case(known));
    if among(&EXTENSIONS) {
        Some(MediaKind::Image)
    } else if among(&VIDEO_EXTENSIONS) {
        Some(MediaKind::Video)
    } else {
        None
    }
}

pub fn has_extension(source: &str, extensions: &[&str]) -> bool {
    extension(source).is_some_and(|found| extensions.iter().any(|known| found.eq_ignore_ascii_case(known)))
}

pub fn is_book(source: &str) -> bool {
    has_extension(source, &BOOK_EXTENSIONS)
}

pub fn is_media(source: &str) -> bool {
    has_extension(source, &MEDIA_EXTENSIONS)
}

pub fn view(source: &str) -> Option<ViewKind> {
    let extension = extension(source)?;
    if !VIEW_EXTENSIONS.iter().any(|known| extension.eq_ignore_ascii_case(known)) {
        return None;
    }
    if extension.eq_ignore_ascii_case("base") {
        Some(ViewKind::Base)
    } else {
        Some(ViewKind::Canvas)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_decodable_images_and_playable_videos_have_a_kind() {
        for image in ["a.png", "фото.JPG", "a.jpeg", "a.gif", "a.webp", "a.bmp", "https://x.io/a.png?w=1#top", "Files/image 6.png", r"C:\папка\a.PNG"] {
            assert_eq!(kind(image), Some(MediaKind::Image), "{image}");
        }
        for video in ["a.mp4", "a.WEBM", "a.ogv", "a.ogg", "a.mov", "a.m4v", "clip.mkv", "https://x.io/v.mp4?t=1"] {
            assert_eq!(kind(video), Some(MediaKind::Video), "{video}");
        }
        for other in ["a.svg", "a.avif", "a.pdf", "note.md", "без расширения", "точка.в/имени", ".png", "a.png.part", "https://x.io/photo", ""] {
            assert_eq!(kind(other), None, "{other}");
        }
    }

    #[test]
    fn shared_vault_extensions_cover_books_and_viewable_files() {
        for path in ["book.fb2", "Book.AZW", "scan.pdf", "comic.prc"] {
            assert!(super::is_book(path), "{path}");
        }
        assert!(!super::is_book("note.md"));
        assert_eq!(super::view("Board.canvas"), Some(super::ViewKind::Canvas));
        assert_eq!(super::view("Projects.BASE"), Some(super::ViewKind::Base));
        assert_eq!(super::view("note.md"), None);
    }

    #[test]
    fn vault_media_list_covers_every_stored_media_format() {
        for path in ["a.png", "vector.SVG", "scan.avif", "icon.ico", "clip.mkv", "a.webm"] {
            assert!(super::is_media(path), "{path}");
        }
        for path in ["note.md", "book.pdf", "Board.canvas", "script.rs"] {
            assert!(!super::is_media(path), "{path}");
        }
        for image in super::EXTENSIONS {
            assert!(super::MEDIA_EXTENSIONS.contains(&image), "{image}");
        }
        for video in super::VIDEO_EXTENSIONS {
            assert!(super::MEDIA_EXTENSIONS.contains(&video), "{video}");
        }
    }

    #[test]
    fn extension_ignores_query_and_fragment() {
        assert_eq!(extension("https://x.io/a.tar.gz?x=1.png#y.mp4"), Some("gz"));
        assert_eq!(extension("https://x.io/photo"), None);
        assert_eq!(extension("a."), None);
    }
}
