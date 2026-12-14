use masonry::parley::Alignment;

use super::markdown::{EmbedLine, ImageParams};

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
        wiki: false,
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
