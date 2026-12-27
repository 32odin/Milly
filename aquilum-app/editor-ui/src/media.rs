//! Masonry-aligned image/media line model and Markdown serialization.

pub mod crop;
pub mod layout;
pub mod overlay;

use masonry::parley::Alignment;

#[derive(Clone, Debug, PartialEq)]
pub struct ImageParams {
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub align: Alignment,
    pub crop: Option<[f64; 4]>,
}

impl ImageParams {
    pub fn resize(&mut self, width: f64) {
        self.height = self.height.zip(self.width).map(|(height, old)| height * width / old);
        self.width = Some(width);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmbedLine {
    pub src: String,
    pub wiki: bool,
    pub params: ImageParams,
    /// Caption text. Numbers/alignment/crop tokens stay in [`ImageParams`], and a
    /// `{#fig:name}` token is stored in `label`, so the caption stays clean.
    pub caption: Option<String>,
    pub label: Option<String>,
    pub title: String,
}

pub fn parse(line: &str) -> EmbedLine {
    let spec = milly_content::parse_image(line);
    EmbedLine {
        src: spec.src,
        wiki: spec.wiki,
        params: ImageParams {
            width: spec.width,
            height: spec.height,
            align: match spec.align {
                milly_content::Align::Start => Alignment::Start,
                milly_content::Align::End => Alignment::End,
                milly_content::Align::Center => Alignment::Center,
            },
            crop: spec.crop,
        },
        caption: spec.caption,
        label: spec.label,
        title: spec.title,
    }
}

pub fn format(embed: &EmbedLine) -> String {
    milly_content::format_image(&milly_content::ImageSpec {
        src: embed.src.clone(),
        wiki: embed.wiki,
        caption: embed.caption.clone(),
        width: embed.params.width,
        height: embed.params.height,
        align: match embed.params.align {
            Alignment::Start | Alignment::Left => milly_content::Align::Start,
            Alignment::End | Alignment::Right => milly_content::Align::End,
            _ => milly_content::Align::Center,
        },
        crop: embed.params.crop,
        label: embed.label.clone(),
        title: embed.title.clone(),
    })
}

pub fn media_line(src: &str, width: Option<f64>) -> String {
    format(&EmbedLine {
        src: src.to_owned(),
        wiki: true,
        params: ImageParams {
            width,
            height: None,
            align: Alignment::Center,
            crop: None,
        },
        caption: None,
        label: None,
        title: String::new(),
    })
}


#[cfg(test)]
mod tests {
    use super::*;
    use milly_content::is_embed;

    #[test]
    fn round_trips_both_forms() {
        for line in [
            "![601|left](<Files/image 6.png>)",
            "![[file.png|520|right|crop=10,12.5,90,80]]",
            "![](Files/a.png)",
        ] {
            assert_eq!(format(&parse(line)), line);
        }
        let e = parse("![alt text|300](a.png)");
        assert_eq!(e.params.width, Some(300.0));
        assert_eq!(e.caption.as_deref(), Some("alt text"));
        assert_eq!(format(&e), "![alt text|300](a.png)");
    }

    #[test]
    fn captions_coexist_with_size_and_alignment() {
        let e = parse("![Схема|300|right](a.png)");
        assert_eq!(e.caption.as_deref(), Some("Схема"));
        assert_eq!((e.params.width, e.params.align), (Some(300.0), Alignment::End));
        assert_eq!(format(&e), "![Схема|300|right](a.png)");

        let e = parse("![[a.png|300|left|Подпись]]");
        assert_eq!(e.caption.as_deref(), Some("Подпись"));
        assert_eq!(format(&e), "![[a.png|300|left|Подпись]]");

        let e = parse("![[aaa.png| подпись под картинкой]]");
        assert_eq!((e.src.as_str(), e.caption.as_deref()), ("aaa.png", Some("подпись под картинкой")));
        assert_eq!(format(&e), "![[aaa.png|подпись под картинкой]]");
    }

    #[test]
    fn obsidian_caption_resize_and_alignment_forms_parse() {
        for line in [
            "![[image.jpg|This is a caption]]",
            "![This is a caption](image.jpg)",
            "![[image.jpg|This is a caption|150]]",
            "![This is a caption|150](image.jpg)",
            "![[image.jpg|This is a caption|center]]",
            "![[image.jpg|This is a caption|left]]",
            "![[image.jpg|This is a caption|right|150]]",
        ] {
            let e = parse(line);
            assert_eq!(e.caption.as_deref(), Some("This is a caption"), "{line}");
        }
        let right = parse("![[image.jpg|This is a caption|right|150]]");
        assert_eq!((right.params.width, right.params.align), (Some(150.0), Alignment::End));
        let plain = media_line("image.png", None);
        assert_eq!(plain, "![[image.png]]", "insertion uses the Obsidian wiki embed");
        let sized = media_line("image.png", Some(320.0));
        assert_eq!(sized, "![[image.png|320]]");
    }

    #[test]
    fn title_is_not_part_of_the_address() {
        for (line, src) in [
            ("![x](https://e.com/a.png?t=1 \"Подсказка\")", "https://e.com/a.png?t=1"),
            ("![x](<Files/image 6.png> 'Подсказка')", "Files/image 6.png"),
        ] {
            let e = parse(line);
            assert_eq!(e.src, src);
            assert_eq!(format(&e), line, "заголовок остаётся отдельно от адреса");
        }
    }

    #[test]
    fn only_decodable_images_and_playable_videos_are_embeds() {
        for line in ["![[a.png]]", "![[a.PNG|300]]", "![[clip.mp4]]", "![[a.png#x|10]]", "![](a.jpg)", "![](https://x.io/photo)", "![alt](<Files/a b.webp> \"t\")"] {
            assert!(is_embed(line), "{line}");
        }
        for line in ["![[a.svg]]", "![[a.avif|200]]", "![[doc.pdf]]", "![[Картинка]]", "![](a.svg)", "![](https://x.io/a.avif?w=1)", "![](a.png", "![](a.pdf)"] {
            assert!(!is_embed(line), "{line}");
        }
    }

    #[test]
    fn width_by_height_and_html_images_keep_their_size() {
        let e = parse("![[a.png|300x200]]");
        assert_eq!((e.params.width, e.params.height), (Some(300.0), Some(200.0)));
        assert_eq!(format(&e), "![[a.png|300x200]]");
        let mut resized = e.params.clone();
        resized.resize(150.0);
        assert_eq!((resized.width, resized.height), (Some(150.0), Some(100.0)));
        let html = parse(r#"<img alt="x" src="Files/a b.png" width="150px" data-src="no" />"#);
        assert_eq!((html.src.as_str(), html.wiki, html.params.width, html.params.height), ("Files/a b.png", false, Some(150.0), None));
        assert_eq!(html.caption.as_deref(), Some("x"));
        assert!(milly_content::is_html_image("<IMG src=a.png>") && !milly_content::is_html_image("<image>x"));
    }

    #[test]
    fn wiki_address_loses_anchor_and_label() {
        let e = parse("![[ a.png # p | 300 | left ]]");
        assert_eq!((e.src.as_str(), e.params.width, e.params.align), ("a.png", Some(300.0), Alignment::Start));
    }
}
