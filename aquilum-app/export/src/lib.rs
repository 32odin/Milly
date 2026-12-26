use std::io::{Cursor, Write};
use std::path::Path;

use base64::Engine;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, html};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

pub struct Colors {
    pub bg: String,
    pub fg: String,
    pub link: String,
    pub border: String,
    pub highlight_default: String,
    pub highlight_red: String,
    pub highlight_orange: String,
    pub highlight_yellow: String,
    pub highlight_blue: String,
    pub highlight_green: String,
    pub highlight_purple: String,
}

/// Localized strings and callbacks shared by both exporters.
pub struct Labels<'a> {
    /// "Рис. N. Подпись" / "Figure N. Caption".
    pub caption: &'a dyn Fn(usize, &str) -> String,
    /// "Рис. N" / "Figure N".
    pub reference: &'a dyn Fn(usize) -> String,
    /// Heading of the figure list.
    pub figures: &'a str,
}

struct Media {
    id: usize,
    name: String,
    bytes: Vec<u8>,
}

struct Docx<'a> {
    note: &'a Path,
    root: Option<&'a Path>,
    media: Vec<Media>,
    links: Vec<Link>,
    next: usize,
    figure: usize,
    caption: &'a dyn Fn(usize, &str) -> String,
}

pub fn html(
    title: &str,
    body: &str,
    colors: &Colors,
    note: &Path,
    root: Option<&Path>,
    labels: &Labels<'_>,
) -> Result<Vec<u8>, String> {
    let figures = milly_content::FigureIndex::scan(body);
    let body = figures.replace_references(body, labels.reference);
    let body = escape_user_html(&body);
    let body = html_figures(&body, labels.caption);
    let body = format!("{body}{}", figures_list(&figures, labels));
    let rendered = render_html(title, &body, colors)?;
    let rendered = String::from_utf8_lossy(&rendered);
    Ok(embed_images(&rendered, note, root).into_bytes())
}

pub fn docx(
    title: &str,
    body: &str,
    note: &Path,
    root: Option<&Path>,
    labels: &Labels<'_>,
) -> Result<Vec<u8>, String> {
    let figures = milly_content::FigureIndex::scan(body);
    let body = figures.replace_references(body, labels.reference);
    render_docx(title, &body, note, root, labels, &figures)
}
fn render_docx(
    title: &str,
    body: &str,
    note: &Path,
    root: Option<&Path>,
    labels: &Labels<'_>,
    figures: &milly_content::FigureIndex,
) -> Result<Vec<u8>, String> {
    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Default Extension="jpg" ContentType="image/jpeg"/><Default Extension="jpeg" ContentType="image/jpeg"/><Default Extension="gif" ContentType="image/gif"/><Default Extension="webp" ContentType="image/webp"/><Default Extension="bmp" ContentType="image/bmp"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/></Types>"#;
    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
    let mut state = Docx {
        note,
        root,
        media: Vec::new(),
        links: Vec::new(),
        next: 2,
        figure: 0,
        caption: labels.caption,
    };
    let document = document_xml(title, body, &mut state, labels, figures);
    let document_rels = document_rels(&state.media, &state.links);
    let styles = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:rPr><w:sz w:val="22"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:pPr><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:b/><w:sz w:val="36"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:pPr><w:outlineLvl w:val="1"/></w:pPr><w:rPr><w:b/><w:sz w:val="30"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Heading3"><w:name w:val="heading 3"/><w:pPr><w:outlineLvl w:val="2"/></w:pPr><w:rPr><w:b/><w:sz w:val="26"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Code"><w:name w:val="Code"/><w:rPr><w:rFonts w:ascii="Consolas" w:hAnsi="Consolas"/><w:sz w:val="20"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="ListParagraph"><w:name w:val="List Paragraph"/><w:pPr><w:ind w:left="360"/></w:pPr></w:style></w:styles>"#;
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in [
        ("[Content_Types].xml", content_types),
        ("_rels/.rels", root_rels),
        ("word/document.xml", document.as_str()),
        ("word/styles.xml", styles),
        ("word/_rels/document.xml.rels", document_rels.as_str()),
    ] {
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        writer.start_file(name, options).map_err(|error| error.to_string())?;
        writer.write_all(data.as_bytes()).map_err(|error| error.to_string())?;
    }
    for image in &state.media {
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        writer
            .start_file(format!("word/media/{}", image.name), options)
            .map_err(|error| error.to_string())?;
        writer.write_all(&image.bytes).map_err(|error| error.to_string())?;
    }
    let cursor = writer.finish().map_err(|error| error.to_string())?;
    Ok(cursor.into_inner())
}

fn document_xml(title: &str, body: &str, state: &mut Docx<'_>, labels: &Labels<'_>, figures: &milly_content::FigureIndex) -> String {
    let mut xml = String::from(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"><w:body>"#);
    xml.push_str(&paragraph_runs("Heading1", &text_run(title)));
    let lines: Vec<&str> = body.lines().collect();
    let mut code: Option<(u8, usize)> = None;
    let mut index = 0;
    while index < lines.len() {
        let trimmed = lines[index].trim_end();
        let edge = trimmed.trim();
        if let Some(marker) = code {
            if milly_content::closes_fence(edge, marker) {
                code = None;
            } else {
                xml.push_str(&paragraph_runs("Code", &text_run(trimmed)));
            }
            index += 1;
            continue;
        }
        if let Some(marker) = milly_content::fence_marker(edge) {
            code = Some(marker);
            index += 1;
            continue;
        }
        if trimmed.trim_start().starts_with('|') && trimmed.contains('|') {
            let mut rows = Vec::new();
            while index < lines.len() && lines[index].trim_start().starts_with('|') {
                let cells = table_cells(lines[index]);
                let separator = cells.iter().all(|cell| {
                    !cell.is_empty()
                        && cell
                            .chars()
                            .all(|ch| ch == '-' || ch == ':' || ch.is_whitespace())
                });
                if !separator {
                    rows.push(cells);
                }
                index += 1;
            }
            if !rows.is_empty() {
                xml.push_str(&table_xml(&rows));
            }
            continue;
        }
        index += 1;
        if trimmed.trim().is_empty() {
            continue;
        }
        let (style, text) = if let Some(text) = trimmed.strip_prefix("### ") {
            ("Heading3", text.to_owned())
        } else if let Some(text) = trimmed.strip_prefix("## ") {
            ("Heading2", text.to_owned())
        } else if let Some(text) = trimmed.strip_prefix("# ") {
            ("Heading1", text.to_owned())
        } else if let Some(text) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            ("ListParagraph", format!("• {text}"))
        } else {
            ("Normal", trimmed.to_owned())
        };
        let figure = milly_content::figure_line(trimmed).is_some();
        let runs = inline_xml(&text, state, figure);
        xml.push_str(&paragraph_runs(style, &runs));
    }
    if !figures.entries().is_empty() {
        xml.push_str(&paragraph_runs("Heading2", &text_run(labels.figures)));
        for entry in figures.entries() {
            let label = (labels.caption)(entry.number, &entry.caption);
            xml.push_str(&paragraph_runs("Normal", &text_run(&label)));
        }
    }
    xml.push_str(r#"<w:sectPr/></w:body></w:document>"#);
    xml
}

fn table_cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

fn table_xml(rows: &[Vec<String>]) -> String {
    let mut xml = String::from(
        "<w:tbl><w:tblPr><w:tblW w:w=\"0\" w:type=\"auto\"/><w:tblBorders>\
         <w:top w:val=\"single\" w:sz=\"4\"/><w:left w:val=\"single\" w:sz=\"4\"/>\
         <w:bottom w:val=\"single\" w:sz=\"4\"/><w:right w:val=\"single\" w:sz=\"4\"/>\
         <w:insideH w:val=\"single\" w:sz=\"4\"/><w:insideV w:val=\"single\" w:sz=\"4\"/>\
         </w:tblBorders></w:tblPr>",
    );
    for row in rows {
        xml.push_str("<w:tr>");
        for cell in row {
            xml.push_str("<w:tc><w:p>");
            xml.push_str(&mark_runs(cell));
            xml.push_str("</w:p></w:tc>");
        }
        xml.push_str("</w:tr>");
    }
    xml.push_str("</w:tbl>");
    xml
}

fn paragraph_runs(style: &str, runs: &str) -> String {
    format!("<w:p><w:pPr><w:pStyle w:val=\"{style}\"/></w:pPr>{runs}</w:p>")
}

fn text_run(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    format!(
        "<w:r><w:t xml:space=\"preserve\">{}</w:t></w:r>",
        xml_escape(text)
    )
}

struct Link {
    id: usize,
    url: String,
}

fn code_run(text: &str) -> String {
    format!(
        "<w:r><w:rPr><w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
        xml_escape(text)
    )
}

fn inline_xml(text: &str, state: &mut Docx<'_>, figure: bool) -> String {
    let mut out = String::new();
    let mut cursor = 0;
    let mut plain = 0;
    let code = milly_content::code_ranges(text);
    loop {
        let image = text[cursor..].find("![").map(|offset| cursor + offset);
        let link = link_open(text, cursor);
        let ticks = text[cursor..].find('`').map(|offset| cursor + offset);
        let open = match (image, link, ticks) {
            (Some(image), Some(link), Some(ticks)) => image.min(link).min(ticks),
            (Some(image), Some(link), None) => image.min(link),
            (Some(image), None, Some(ticks)) => image.min(ticks),
            (Some(image), None, None) => image,
            (None, Some(link), Some(ticks)) => link.min(ticks),
            (None, Some(link), None) => link,
            (None, None, Some(ticks)) => ticks,
            (None, None, None) => break,
        };
        if ticks == Some(open)
            && let Some(span) = code.iter().find(|span| span.start == open)
        {
            out.push_str(&mark_runs(&text[plain..open]));
            let run = text[open..].bytes().take_while(|byte| *byte == b'`').count();
            let mut inner = &text[open + run..span.end - run];
            if inner.len() >= 2 && inner.starts_with(' ') && inner.ends_with(' ') && !inner.trim().is_empty() {
                inner = &inner[1..inner.len() - 1];
            }
            out.push_str(&code_run(inner));
            cursor = span.end;
            plain = span.end;
            continue;
        }
        if image == Some(open) {
            if let Some((alt, source, end)) = image_at(text, open) {
                out.push_str(&mark_runs(&text[plain..open]));
                if let Some((data, name, cx, cy)) = image_media(state.note, state.root, source, state.next) {
                    let id = state.next;
                    state.next += 1;
                    state.media.push(Media {
                        id,
                        name: name.clone(),
                        bytes: data,
                    });
                    out.push_str(&image_xml(id, &name, cx, cy));
                    if figure
                        && let Some(figure_caption) = milly_content::parse_image(&format!(
                            "![{alt}]({source})"
                        ))
                        .caption
                    {
                        state.figure += 1;
                        let label = (state.caption)(state.figure, &figure_caption);
                        out.push_str("<w:r><w:br/></w:r>");
                        out.push_str(&text_run(&label));
                    }
                } else {
                    out.push_str(&text_run(alt));
                }
                cursor = end;
                plain = end;
                continue;
            }
        } else if let Some((label, url, end)) = link_at(text, open) {
            out.push_str(&mark_runs(&text[plain..open]));
            let id = state.next;
            state.next += 1;
            state.links.push(Link {
                id,
                url: url.to_owned(),
            });
            out.push_str(&format!(
                "<w:hyperlink r:id=\"rId{id}\"><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:hyperlink>",
                xml_escape(label)
            ));
            cursor = end;
            plain = end;
            continue;
        }
        cursor = open + 1;
    }
    out.push_str(&mark_runs(&text[plain..]));
    out
}

fn styled_run(text: &str, bold: bool, italic: bool, strike: bool, code: bool, color: Option<milly_content::highlight::HighlightColor>) -> String {
    if text.is_empty() {
        return String::new();
    }
    if !bold && !italic && !strike && !code {
        return match color {
            Some(color) => mark_run(text, color),
            None => text_run(text),
        };
    }
    let mut properties = String::new();
    if code {
        properties.push_str("<w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\"/>");
    }
    if let Some(color) = color {
        properties.push_str(&format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/>", docx_fill(color)));
    }
    if bold {
        properties.push_str("<w:b/>");
    }
    if italic {
        properties.push_str("<w:i/>");
    }
    if strike {
        properties.push_str("<w:strike/>");
    }
    format!(
        "<w:r><w:rPr>{properties}</w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
        xml_escape(text)
    )
}

fn emphasis_runs(text: &str, color: Option<milly_content::highlight::HighlightColor>) -> String {
    let mut runs: Vec<(String, bool, bool, bool, bool)> = Vec::new();
    let (mut bold, mut italic, mut strike) = (0usize, 0usize, 0usize);
    let mut push = |text: &str, bold: bool, italic: bool, strike: bool, code: bool| {
        if text.is_empty() {
            return;
        }
        if let Some(last) = runs.last_mut()
            && (last.1, last.2, last.3, last.4) == (bold, italic, strike, code)
        {
            last.0.push_str(text);
            return;
        }
        runs.push((text.to_owned(), bold, italic, strike, code));
    };
    for event in Parser::new_ext(text, Options::ENABLE_STRIKETHROUGH) {
        match event {
            Event::Start(Tag::Strong) => bold += 1,
            Event::End(TagEnd::Strong) => bold = bold.saturating_sub(1),
            Event::Start(Tag::Emphasis) => italic += 1,
            Event::End(TagEnd::Emphasis) => italic = italic.saturating_sub(1),
            Event::Start(Tag::Strikethrough) => strike += 1,
            Event::End(TagEnd::Strikethrough) => strike = strike.saturating_sub(1),
            Event::Text(text) | Event::InlineHtml(text) | Event::Html(text) => {
                push(&text, bold > 0, italic > 0, strike > 0, false);
            }
            Event::Code(text) => {
                let text = text.strip_prefix(' ').filter(|value| value.ends_with(' ')).map_or(text.as_ref(), |value| &value[..value.len() - 1]);
                push(text, bold > 0, italic > 0, strike > 0, true);
            }
            Event::SoftBreak | Event::HardBreak => push(" ", bold > 0, italic > 0, strike > 0, false),
            _ => {}
        }
    }
    runs.into_iter()
        .map(|(text, bold, italic, strike, code)| styled_run(&text, bold, italic, strike, code, color))
        .collect()
}

fn mark_runs(text: &str) -> String {
    let spans = milly_content::highlight::spans(text);
    if spans.is_empty() {
        return emphasis_runs(text, None);
    }
    let mut out = String::new();
    let mut cursor = 0;
    for span in spans {
        out.push_str(&emphasis_runs(&text[cursor..span.whole.start], None));
        out.push_str(&emphasis_runs(&text[span.text], Some(span.color)));
        cursor = span.whole.end;
    }
    out.push_str(&emphasis_runs(&text[cursor..], None));
    out
}

fn mark_run(text: &str, color: milly_content::highlight::HighlightColor) -> String {
    if text.is_empty() {
        return String::new();
    }
    format!(
        "<w:r><w:rPr><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
        docx_fill(color),
        xml_escape(text)
    )
}

fn docx_fill(color: milly_content::highlight::HighlightColor) -> String {
    use milly_content::highlight::HighlightColor;
    let rgb = match color {
        HighlightColor::Default => [0xff, 0xea, 0x00],
        HighlightColor::Red => [0xff, 0x3c, 0x29],
        HighlightColor::Orange => [0xff, 0x84, 0x00],
        HighlightColor::Yellow => [0xff, 0xea, 0x00],
        HighlightColor::Blue => [0x14, 0x71, 0xeb],
        HighlightColor::Green => [0x03, 0xc5, 0x00],
        HighlightColor::Purple => [0x93, 0x33, 0xea],
        HighlightColor::Custom(rgb) => rgb,
    };
    let channel = |value: u8| (255.0 - (255.0 - f64::from(value)) * 0.22).round() as u8;
    format!("{:02X}{:02X}{:02X}", channel(rgb[0]), channel(rgb[1]), channel(rgb[2]))
}

fn link_open(text: &str, from: usize) -> Option<usize> {
    let mut search = from;
    while let Some(offset) = text[search..].find('[') {
        let at = search + offset;
        if at == 0 || text.as_bytes().get(at - 1) != Some(&b'!') {
            return Some(at);
        }
        search = at + 1;
    }
    None
}

fn link_at(text: &str, open: usize) -> Option<(&str, &str, usize)> {
    let close_label = text[open..].find("](")? + open;
    let close_url = text[close_label + 2..].find(')')? + close_label + 2;
    Some((
        &text[open + 1..close_label],
        &text[close_label + 2..close_url],
        close_url + 1,
    ))
}

fn image_at(text: &str, open: usize) -> Option<(&str, &str, usize)> {
    let label_start = open + 2;
    let close_label = text[label_start..].find("](")? + label_start;
    let close_url = text[close_label + 2..].find(')')? + close_label + 2;
    Some((
        &text[label_start..close_label],
        &text[close_label + 2..close_url],
        close_url + 1,
    ))
}

fn image_media(
    note: &Path,
    root: Option<&Path>,
    source: &str,
    id: usize,
) -> Option<(Vec<u8>, String, i64, i64)> {
    let path = resolve_image(note, root, source)?;
    let ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)?;
    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp") {
        return None;
    }
    let bytes = std::fs::read(&path).ok()?;
    let (width, height) = image::image_dimensions(&path).unwrap_or((200, 100));
    let scale = if width > 600 { 600.0 / f64::from(width) } else { 1.0 };
    let cx = (f64::from(width) * scale * 9525.0).round() as i64;
    let cy = (f64::from(height) * scale * 9525.0).round() as i64;
    Some((bytes, format!("image{id}.{ext}"), cx, cy))
}

fn image_xml(id: usize, name: &str, cx: i64, cy: i64) -> String {
    format!(
        "<w:r><w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\">\
         <wp:extent cx=\"{cx}\" cy=\"{cy}\"/><wp:docPr id=\"{id}\" name=\"Picture {id}\"/>\
         <a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\">\
         <pic:pic><pic:nvPicPr><pic:cNvPr id=\"{id}\" name=\"{}\"/><pic:cNvPicPr/></pic:nvPicPr>\
         <pic:blipFill><a:blip r:embed=\"rId{id}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>\
         <pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm>\
         <a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic>\
         </a:graphicData></a:graphic></wp:inline></w:drawing></w:r>",
        xml_escape(name)
    )
}

fn document_rels(media: &[Media], links: &[Link]) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
         <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>",
    );
    for image in media {
        xml.push_str(&format!(
            "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"media/{}\"/>",
            image.id, image.name
        ));
    }
    for link in links {
        xml.push_str(&format!(
            "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink\" Target=\"{}\" TargetMode=\"External\"/>",
            link.id,
            xml_escape(&link.url)
        ));
    }
    xml.push_str("</Relationships>");
    xml
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn html_figures(body: &str, caption: &dyn Fn(usize, &str) -> String) -> String {
    let mut out = String::new();
    let mut figure = 0;
    let mut fence = None;
    for line in body.lines() {
        let trimmed = line.trim();
        if let Some(marker) = fence {
            if milly_content::closes_fence(trimmed, marker) {
                fence = None;
            }
            out.push_str(line);
            out.push('\n');
            continue;
        }
        if let Some(marker) = milly_content::fence_marker(trimmed) {
            fence = Some(marker);
            out.push_str(line);
            out.push('\n');
            continue;
        }
        if let Some((prefix, parsed)) = milly_content::figure_line(line) {
            let figure_caption = parsed.caption.as_deref().unwrap_or_default();
            figure += 1;
            let label = caption(figure, figure_caption);
            let width = parsed
                .width
                .map(|width| format!(" width=\"{width:.0}\""))
                .unwrap_or_default();
            let id = parsed
                .label
                .as_deref()
                .map(|label| format!(" id=\"{}\"", escape(&milly_content::figure_anchor(label))))
                .unwrap_or_default();
            out.push_str(prefix);
            out.push_str(&format!(
                "<figure{id}><img src=\"{}\" alt=\"{}\"{width}><figcaption>{}</figcaption></figure>\n",
                xml_escape(&parsed.src),
                xml_escape(figure_caption),
                xml_escape(&label)
            ));
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

fn figures_list(index: &milly_content::FigureIndex, labels: &Labels<'_>) -> String {
    if index.entries().is_empty() {
        return String::new();
    }
    let mut out = format!("<section class=\"figures\"><h2>{}</h2><ol>\n", escape(labels.figures));
    for entry in index.entries() {
        let text = escape(&(labels.caption)(entry.number, &entry.caption));
        match entry.anchor() {
            Some(anchor) => out.push_str(&format!("<li><a href=\"#{}\">{text}</a></li>\n", escape(&anchor))),
            None => out.push_str(&format!("<li>{text}</li>\n")),
        }
    }
    out.push_str("</ol></section>\n");
    out
}

fn escape_user_html(body: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_FOOTNOTES);
    let ranges: Vec<_> = Parser::new_ext(body, options)
        .into_offset_iter()
        .filter_map(|(event, range)| matches!(event, Event::Html(_) | Event::InlineHtml(_)).then_some(range))
        .collect();
    let mut out = body.to_owned();
    for range in ranges.into_iter().rev() {
        if let Some(fragment) = body.get(range.clone()) {
            out.replace_range(range, &escape(fragment));
        }
    }
    out
}

fn safe_href(source: &str) -> bool {
    let trimmed = source.trim();
    if trimmed.starts_with('#') || trimmed.starts_with('/') {
        return true;
    }
    match trimmed.find(':') {
        Some(colon) => {
            let scheme = trimmed[..colon].to_ascii_lowercase();
            matches!(scheme.as_str(), "http" | "https" | "mailto")
        }
        None => true,
    }
}

fn embed_images(html: &str, note: &Path, root: Option<&Path>) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    loop {
        let next_src = rest.find("src=\"");
        let next_href = rest.find("href=\"");
        let (start, attr) = match (next_src, next_href) {
            (Some(src), Some(href)) if src < href => (src, "src=\""),
            (Some(_), Some(href)) => (href, "href=\""),
            (Some(src), None) => (src, "src=\""),
            (None, Some(href)) => (href, "href=\""),
            (None, None) => break,
        };
        let after = start + attr.len();
        let Some(end) = rest[after..].find('"').map(|end| after + end) else {
            break;
        };
        let source = &rest[after..end];
        out.push_str(&rest[..after]);
        if attr == "src=\"" {
            if let Some(uri) = resolve_image(note, root, source).and_then(|path| data_uri(&path)) {
                out.push_str(&uri);
            }
        } else if safe_href(source) {
            out.push_str(source);
        } else {
            out.push('#');
        }
        out.push('"');
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

fn resolve_image(note: &Path, root: Option<&Path>, source: &str) -> Option<std::path::PathBuf> {
    let source = source.trim();
    if source.is_empty()
        || source.starts_with("http://")
        || source.starts_with("https://")
        || source.starts_with("data:")
        || source.starts_with("//")
        || source.contains(':')
    {
        return None;
    }
    let base = root.or_else(|| note.parent())?;
    let canonical_base = std::fs::canonicalize(base).ok()?;
    let path = Path::new(source);
    let mut candidates = Vec::new();
    if path.is_absolute() {
        candidates.push(path.to_path_buf());
    } else {
        if let Some(parent) = note.parent() {
            candidates.push(parent.join(path));
            candidates.push(parent.join("attachments").join(path));
        }
        if let Some(root) = root {
            candidates.push(root.join(path));
            candidates.push(root.join("attachments").join(path));
        }
    }
    candidates.into_iter().find_map(|candidate| {
        let canonical = std::fs::canonicalize(&candidate).ok()?;
        (canonical.is_file() && canonical.starts_with(&canonical_base)).then_some(canonical)
    })
}

fn data_uri(path: &Path) -> Option<String> {
    if std::fs::metadata(path).ok()?.len() > 10 * 1024 * 1024 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let mime = match path.extension().and_then(|ext| ext.to_str()).map(str::to_ascii_lowercase).as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("bmp") => "image/bmp",
        _ => return None,
    };
    Some(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

fn render_html(title: &str, body: &str, colors: &Colors) -> Result<Vec<u8>, String> {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_FOOTNOTES);
    let body = highlight_markdown(body);
    let mut content = String::new();
    html::push_html(&mut content, Parser::new_ext(&body, options));
    let title = escape(title);
    let (bg, fg, link, border) = (&colors.bg, &colors.fg, &colors.link, &colors.border);
    let highlight = highlight_css(colors);
    let page = format!(
        "<!doctype html>\n<html><head><meta charset=\"utf-8\"><title>{title}</title><style>\n\
body{{background:{bg};color:{fg};font-family:system-ui,-apple-system,'Segoe UI',sans-serif;line-height:1.65;max-width:820px;margin:48px auto;padding:0 24px}}\n\
a{{color:{link}}}pre,code{{background:{border};border-radius:6px}}pre{{padding:14px;overflow:auto}}code{{padding:2px 4px}}table{{border-collapse:collapse;width:100%}}th,td{{border:1px solid {border};padding:6px 10px;text-align:left}}blockquote{{border-left:3px solid {border};margin:0;padding-left:16px;color:{fg};opacity:.85}}figure{{margin:24px 0;text-align:center}}figcaption{{margin-top:8px;font-size:.9em;opacity:.7}}section.figures{{margin-top:48px;border-top:1px solid {border};padding-top:12px}}section.figures h2{{font-size:1.15em}}\n\
{highlight}</style></head><body><article>{content}</article></body></html>\n"
    );
    Ok(page.into_bytes())
}

fn highlight_css(colors: &Colors) -> String {
    let tint = |hex: &str| rgba_tint(hex, 0.22);
    format!(
        "mark.hl{{background:transparent;color:inherit;border-radius:3px;padding:0 .12em}}\n\
mark.hl-default{{background:{}}}\nmark.hl-red{{background:{}}}\nmark.hl-orange{{background:{}}}\n\
mark.hl-yellow{{background:{}}}\nmark.hl-blue{{background:{}}}\nmark.hl-green{{background:{}}}\nmark.hl-purple{{background:{}}}\n",
        tint(&colors.highlight_default),
        tint(&colors.highlight_red),
        tint(&colors.highlight_orange),
        tint(&colors.highlight_yellow),
        tint(&colors.highlight_blue),
        tint(&colors.highlight_green),
        tint(&colors.highlight_purple),
    )
}

fn rgba_tint(hex: &str, alpha: f32) -> String {
    let digits = hex.trim().trim_start_matches('#');
    if digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).unwrap_or(0);
        return format!("rgba({}, {}, {}, {alpha:.2})", channel(0), channel(2), channel(4));
    }
    hex.to_owned()
}

fn highlight_markdown(body: &str) -> String {
    use milly_content::highlight::{HighlightColor, spans};
    let mut out = String::with_capacity(body.len() + 64);
    let mut lines = body.split_inclusive('\n').peekable();
    let mut frontmatter = lines.peek().is_some_and(|line| line.trim_end() == "---");
    let mut first = true;
    let mut fence: Option<(u8, usize)> = None;
    for line in body.split_inclusive('\n') {
        let trimmed = line.trim();
        if frontmatter {
            out.push_str(line);
            if !first && trimmed == "---" {
                frontmatter = false;
            }
            first = false;
            continue;
        }
        first = false;
        if let Some(marker) = fence {
            if milly_content::closes_fence(trimmed, marker) {
                fence = None;
            }
            out.push_str(line);
            continue;
        }
        if let Some(marker) = milly_content::fence_marker(trimmed) {
            fence = Some(marker);
            out.push_str(line);
            continue;
        }
        let end = line.trim_end_matches(['\r', '\n']).len();
        let (content, newline) = line.split_at(end);
        let mut cursor = 0;
        for span in spans(content) {
            out.push_str(&content[cursor..span.whole.start]);
            let attr = match span.color {
                HighlightColor::Default => " class=\"hl hl-default\"".to_owned(),
                HighlightColor::Red => " class=\"hl hl-red\"".to_owned(),
                HighlightColor::Orange => " class=\"hl hl-orange\"".to_owned(),
                HighlightColor::Yellow => " class=\"hl hl-yellow\"".to_owned(),
                HighlightColor::Blue => " class=\"hl hl-blue\"".to_owned(),
                HighlightColor::Green => " class=\"hl hl-green\"".to_owned(),
                HighlightColor::Purple => " class=\"hl hl-purple\"".to_owned(),
                HighlightColor::Custom([r, g, b]) => format!(
                    " class=\"hl\" style=\"background:rgba({r}, {g}, {b}, 0.22)\""
                ),
            };
            out.push_str(&format!("<mark{attr}>{}</mark>", &content[span.text]));
            cursor = span.whole.end;
        }
        out.push_str(&content[cursor..]);
        out.push_str(newline);
    }
    out
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn colors() -> Colors {
        Colors {
            bg: "#ffffff".into(),
            fg: "#111111".into(),
            link: "#0055aa".into(),
            border: "#dddddd".into(),
            highlight_default: "#ffea00".into(),
            highlight_red: "#ff3c29".into(),
            highlight_orange: "#ff8400".into(),
            highlight_yellow: "#ffea00".into(),
            highlight_blue: "#1471eb".into(),
            highlight_green: "#03c500".into(),
            highlight_purple: "#9333ea".into(),
        }
    }

    fn caption(number: usize, text: &str) -> String {
        format!("Figure {number}. {text}")
    }

    fn reference(number: usize) -> String {
        format!("Figure {number}")
    }

    #[test]
    fn html_numbers_captions_and_embeds_images() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("pic.png"), b"123").unwrap();
        let note = directory.path().join("note.md");
        let body = "![First {#fig:first}](pic.png)\n\nSee [[#fig:first]].\n\n![300](a.png)\n\n![Second|200](b.png)\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let html = html(
            "Title",
            body,
            &colors(),
            &note,
            Some(directory.path()),
            &labels,
        )
        .unwrap();
        let text = String::from_utf8(html).unwrap();
        assert_eq!(text.matches("<figure").count(), 2);
        assert!(text.contains("Figure 1. First"));
        assert!(text.contains("Figure 2. Second"));
        assert!(text.contains("See Figure 1."), "the label became a reference");
        assert!(!text.contains("{#fig:first}"), "the label never reaches the page");
        assert!(text.contains("data:image/png;base64,MTIz"));
        assert!(text.contains("<figure id=\"fig-first\">"), "the figure gets an anchor");
        assert!(text.contains("section class=\"figures\""), "the list is appended");
        assert!(text.contains("<a href=\"#fig-first\">Figure 1. First</a>"), "the list links to the figure");
    }

    #[test]
    fn html_escapes_user_markup_and_embeds_only_images_inside_the_vault() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("vault");
        std::fs::create_dir(&root).unwrap();
        std::fs::write(directory.path().join("secret.png"), b"SECRET").unwrap();
        let note = root.join("note.md");
        let body = "<script>alert(1)</script>\n\n[x](javascript:alert(1)) [ok](https://example.com)\n\n![remote](https://example.com/a.png)\n\n![out](../secret.png)\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let text = String::from_utf8(html("Title", body, &colors(), &note, Some(&root), &labels).unwrap()).unwrap();
        assert!(!text.contains("<script"), "{text}");
        assert!(!text.contains("javascript:"), "{text}");
        assert!(text.contains("href=\"https://example.com\""), "{text}");
        assert!(!text.contains("src=\"https://example.com"), "{text}");
        assert!(!text.contains("U0VDUkVU"), "an image outside the vault is not embedded: {text}");
    }

    #[test]
    fn html_does_not_turn_a_page_embed_with_an_alias_into_a_figure() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("pic.png"), b"123").unwrap();
        let note = directory.path().join("note.md");
        let body = "![[Заметка|Псевдоним]]\n\n![Pic {#fig:pic}](pic.png)\n\nSee [[#fig:pic]].\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let text = String::from_utf8(html("Title", body, &colors(), &note, Some(directory.path()), &labels).unwrap()).unwrap();
        assert!(!text.contains("<img src=\"Заметка\""), "a page embed must not become an image: {text}");
        assert_eq!(text.matches("<figure").count(), 1, "only the real captioned image is a figure: {text}");
        assert!(text.contains("Figure 1. Pic"));
        assert!(text.contains("<a href=\"#fig-pic\">Figure 1. Pic</a>"));
    }

    #[test]
    fn html_numbers_quoted_captioned_images_as_figures() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("pic.png"), b"123").unwrap();
        let note = directory.path().join("note.md");
        let body = "> ![Quoted {#fig:q}](pic.png)\n\n![After](pic.png)\n\nSee [[#fig:q]].\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let text = String::from_utf8(html("Title", body, &colors(), &note, Some(directory.path()), &labels).unwrap()).unwrap();
        assert_eq!(text.matches("<figure").count(), 2, "{text}");
        assert!(text.contains("<blockquote>") && text.contains("id=\"fig-q\""), "{text}");
        assert!(text.contains("Figure 1. Quoted"), "{text}");
        assert!(text.contains("Figure 2. After"), "{text}");
        assert!(text.contains("See Figure 1."), "{text}");
    }

    #[test]
    fn html_renders_colored_highlights_and_skips_code() {
        let directory = tempfile::tempdir().unwrap();
        let note = directory.path().join("note.md");
        let body = "==plain== ==🔴red **bold**== =={blue}blue== =={red}текст== `==🔴code==`\n\n```\n==🔴fence==\n```\n\n=={#12ab34}custom==\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let text = String::from_utf8(html("Title", body, &colors(), &note, None, &labels).unwrap()).unwrap();
        assert!(text.contains("<mark class=\"hl hl-default\">plain</mark>"), "{text}");
        assert!(text.contains("<mark class=\"hl hl-red\">red <strong>bold</strong></mark>"), "{text}");
        assert!(text.contains("<mark class=\"hl hl-blue\">blue</mark>"), "{text}");
        assert!(text.contains("<mark class=\"hl hl-red\">текст</mark>"), "{text}");
        assert!(text.contains("<mark class=\"hl\" style=\"background:rgba(18, 171, 52, 0.22)\">custom</mark>"), "{text}");
        assert!(!text.contains("==🔴red"), "the color marker is not shown");
        assert!(text.contains("==🔴code=="), "inline code keeps its source");
        assert!(text.contains("==🔴fence=="), "fenced code keeps its source");
    }

    #[test]
    fn docx_has_tables_links_images_and_captions() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("pic.png"), b"png-bytes").unwrap();
        let note = directory.path().join("note.md");
        let body = "# Heading\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n[site](https://example.com)\n\n![Pic {#fig:pic}](pic.png)\n\nSee [[#fig:pic]].\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let bytes = docx("Title", body, &note, Some(directory.path()), &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        assert!(archive.by_name("word/media/image3.png").is_ok());
        let mut document = String::new();
        archive
            .by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut document)
            .unwrap();
        assert!(document.contains("<w:tbl>"));
        assert!(document.contains("<w:hyperlink"));
        assert!(document.contains("<w:drawing>"));
        assert!(document.contains("Figure 1. Pic"));
        assert!(document.matches("Figure 1. Pic").count() >= 2, "caption and figure-list entry");
        assert!(document.contains("Figures"), "the figure list heading");
        assert!(document.contains("See Figure 1."), "the label became a reference");
        assert!(!document.contains("{#fig:pic}"));
        let mut rels = String::new();
        archive
            .by_name("word/_rels/document.xml.rels")
            .unwrap()
            .read_to_string(&mut rels)
            .unwrap();
        assert!(rels.contains("https://example.com"));
        assert!(rels.contains("media/image3.png"));
    }

    #[test]
    fn docx_inline_captioned_image_does_not_shift_figure_numbers() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("pic.png"), b"png-bytes").unwrap();
        let note = directory.path().join("note.md");
        let body = "Text ![Inline](pic.png) tail.\n\n![Real {#fig:real}](pic.png)\n\nSee [[#fig:real]].\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let bytes = docx("Title", body, &note, Some(directory.path()), &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert!(!document.contains("Figure 1. Inline"), "an inline image is not a numbered figure: {document}");
        assert!(!document.contains("Figure 2."), "figure numbers are not shifted: {document}");
        assert!(document.contains("Figure 1. Real"), "{document}");
        assert!(document.matches("Figure 1. Real").count() >= 2, "caption and figure list agree: {document}");
        assert!(document.contains("See Figure 1."), "{document}");
    }

    #[test]
    fn docx_preserves_literal_wiki_links_and_page_embeds() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("pic.png"), b"png-bytes").unwrap();
        let note = directory.path().join("note.md");
        let body = "See [[Note]] and ![[Note|Alias]] brackets.\n\n![Real](pic.png)\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let bytes = docx("Title", body, &note, Some(directory.path()), &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert!(document.contains("See [[Note]] and ![[Note|Alias]] brackets."), "{document}");
        assert!(document.contains("Figure 1. Real"), "a real figure still exports: {document}");
    }

    #[test]
    fn docx_renders_tilde_fences_as_code() {
        let directory = tempfile::tempdir().unwrap();
        let note = directory.path().join("note.md");
        let body = "~~~rust\nlet x = **not bold**;\n~~~\n\nAfter\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let bytes = docx("Title", body, &note, None, &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert!(!document.contains("~~~"), "fence markers never reach the document: {document}");
        assert!(document.contains("<w:pStyle w:val=\"Code\"/>"), "tilde block uses Code style: {document}");
        assert!(document.contains("let x = **not bold**;"), "code text stays verbatim: {document}");
    }

    #[test]
    fn docx_table_cells_render_inline_formatting() {
        let directory = tempfile::tempdir().unwrap();
        let note = directory.path().join("note.md");
        let body = "| A | B |\n| --- | --- |\n| **bold** | `code` |\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let bytes = docx("Title", body, &note, None, &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert!(document.contains("<w:b/>") && document.contains(">bold</w:t>"), "{document}");
        assert!(document.contains("w:ascii=\"Consolas\"") && document.contains(">code</w:t>"), "{document}");
        assert!(!document.contains("**") && !document.contains('`'), "markers stay out of cells: {document}");
    }

    #[test]
    fn docx_renders_inline_code_without_backticks() {
        let directory = tempfile::tempdir().unwrap();
        let note = directory.path().join("note.md");
        let body = "Use `let x = **y**;` now.\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let bytes = docx("Title", body, &note, None, &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert!(!document.contains('`'), "backticks are markup: {document}");
        assert!(document.contains("let x = **y**;"), "inline code stays verbatim: {document}");
        assert!(document.contains("w:ascii=\"Consolas\""), "inline code uses a monospace run: {document}");
    }

    #[test]
    fn docx_renders_bold_italic_and_strike() {
        let directory = tempfile::tempdir().unwrap();
        let note = directory.path().join("note.md");
        let body = "**bold** *italic* ~~gone~~\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let bytes = docx("Title", body, &note, None, &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert!(document.contains("<w:b/>") && document.contains(">bold</w:t>"), "{document}");
        assert!(document.contains("<w:i/>") && document.contains(">italic</w:t>"), "{document}");
        assert!(document.contains("<w:strike/>") && document.contains(">gone</w:t>"), "{document}");
        assert!(!document.contains("**") && !document.contains("~~"), "markers never reach the page: {document}");
    }

    #[test]
    fn docx_shades_colored_highlights_without_the_markers() {
        let directory = tempfile::tempdir().unwrap();
        let note = directory.path().join("note.md");
        let body = "==plain== ==🔴red== =={blue}blue==\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let bytes = docx("Title", body, &note, None, &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert!(document.contains("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"FFFAC7\"/>"), "{document}");
        assert!(document.contains("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"FFD4D0\"/>"), "{document}");
        assert!(document.contains("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"CBE0FB\"/>"), "{document}");
        assert!(document.contains(">plain</w:t>") && document.contains(">red</w:t>") && document.contains(">blue</w:t>"));
        assert!(!document.contains("=={") && !document.contains("==🔴"), "markers never reach the document");
    }
}
