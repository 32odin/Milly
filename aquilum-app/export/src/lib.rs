use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use base64::Engine;
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd, html};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

mod rich;

pub use milly_mermaid::Appearance as MermaidAppearance;

const MAX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;
const HL_OPEN_DEFAULT: char = '\u{E000}';
const HL_OPEN_RED: char = '\u{E001}';
const HL_OPEN_ORANGE: char = '\u{E002}';
const HL_OPEN_YELLOW: char = '\u{E003}';
const HL_OPEN_BLUE: char = '\u{E004}';
const HL_OPEN_GREEN: char = '\u{E005}';
const HL_OPEN_PURPLE: char = '\u{E006}';
const HL_OPEN_CUSTOM: char = '\u{E007}';
const HL_CUSTOM_END: char = '\u{E008}';
const HL_CLOSE: char = '\u{E00F}';

/// Export behavior shared by HTML and DOCX. The default is the safe offline
/// profile: only images inside the note folder or vault are embedded.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ExportOptions {
    /// Explicitly embed local images that live outside the note folder/vault.
    pub allow_external_images: bool,
    /// Use the Next Mermaid SVG backend when the note's engine is Next.
    pub mermaid_next: bool,
    /// Shared Mermaid appearance (connectors, gradients, stroke scale, density, corners).
    pub mermaid_appearance: milly_mermaid::Appearance,
}

#[derive(Clone, Debug)]
pub struct Metrics {
    pub font_size: f64,
    pub line_height: f64,
    pub max_width: f64,
    pub radius: f64,
}

impl Default for Metrics {
    fn default() -> Self {
        Metrics { font_size: 16.0, line_height: 1.7, max_width: 780.0, radius: 10.0 }
    }
}

pub struct Colors {
    pub bg: String,
    pub fg: String,
    pub heading: String,
    pub muted: String,
    pub link: String,
    pub border: String,
    pub subtle: String,
    pub surface: String,
    pub surface_strong: String,
    pub surface_stripe: String,
    pub code_bg: String,
    pub quote_border: String,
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
    colors: &'a Colors,
    metrics: &'a Metrics,
    media: Vec<Media>,
    links: Vec<Link>,
    next: usize,
    figure: usize,
    caption: &'a dyn Fn(usize, &str) -> String,
    allow_external_images: bool,
    mermaid_next: bool,
    mermaid_appearance: milly_mermaid::Appearance,
}

pub fn html(
    title: &str,
    body: &str,
    colors: &Colors,
    note: &Path,
    root: Option<&Path>,
    labels: &Labels<'_>,
) -> Result<Vec<u8>, String> {
    html_styled(title, body, colors, &Metrics::default(), note, root, labels)
}

pub fn html_styled(
    title: &str,
    body: &str,
    colors: &Colors,
    metrics: &Metrics,
    note: &Path,
    root: Option<&Path>,
    labels: &Labels<'_>,
) -> Result<Vec<u8>, String> {
    html_with_style(
        title,
        body,
        colors,
        metrics,
        note,
        root,
        labels,
        ExportOptions::default(),
    )
}

pub fn html_with(
    title: &str,
    body: &str,
    colors: &Colors,
    note: &Path,
    root: Option<&Path>,
    labels: &Labels<'_>,
    options: ExportOptions,
) -> Result<Vec<u8>, String> {
    html_with_style(title, body, colors, &Metrics::default(), note, root, labels, options)
}

#[allow(clippy::too_many_arguments)]
pub fn html_with_style(
    title: &str,
    body: &str,
    colors: &Colors,
    metrics: &Metrics,
    note: &Path,
    root: Option<&Path>,
    labels: &Labels<'_>,
    options: ExportOptions,
) -> Result<Vec<u8>, String> {
    let body = rich::normalize_math_fences(body);
    let body = replace_figure_references(&body, labels);
    let body = highlight_markdown(&strip_highlight_tokens(&body));
    let figures = milly_content::FigureIndex::scan(&body);
    let target = HtmlTarget {
        body: &body,
        note,
        root,
        colors,
        metrics,
        labels,
        figures: &figures,
        options,
    };
    render_html(title, colors, metrics, &target)
}

pub fn docx(
    title: &str,
    body: &str,
    colors: &Colors,
    note: &Path,
    root: Option<&Path>,
    labels: &Labels<'_>,
) -> Result<Vec<u8>, String> {
    docx_styled(title, body, colors, &Metrics::default(), note, root, labels)
}

pub fn docx_styled(
    title: &str,
    body: &str,
    colors: &Colors,
    metrics: &Metrics,
    note: &Path,
    root: Option<&Path>,
    labels: &Labels<'_>,
) -> Result<Vec<u8>, String> {
    docx_with_style(title, body, colors, metrics, note, root, labels, ExportOptions::default())
}

pub fn docx_with(
    title: &str,
    body: &str,
    colors: &Colors,
    note: &Path,
    root: Option<&Path>,
    labels: &Labels<'_>,
    options: ExportOptions,
) -> Result<Vec<u8>, String> {
    docx_with_style(title, body, colors, &Metrics::default(), note, root, labels, options)
}

#[allow(clippy::too_many_arguments)]
pub fn docx_with_style(
    title: &str,
    body: &str,
    colors: &Colors,
    metrics: &Metrics,
    note: &Path,
    root: Option<&Path>,
    labels: &Labels<'_>,
    options: ExportOptions,
) -> Result<Vec<u8>, String> {
    let body = rich::normalize_math_fences(body);
    let body = replace_figure_references(&body, labels);
    render_docx(title, &body, colors, metrics, note, root, labels, options)
}

fn replace_figure_references(body: &str, labels: &Labels<'_>) -> String {
    let figures = milly_content::FigureIndex::scan(body);
    figures.replace_references_with(body, &|entry| (labels.caption)(entry.number, &entry.caption))
}
#[allow(clippy::too_many_arguments)]
fn render_docx(
    title: &str,
    body: &str,
    colors: &Colors,
    metrics: &Metrics,
    note: &Path,
    root: Option<&Path>,
    labels: &Labels<'_>,
    options: ExportOptions,
) -> Result<Vec<u8>, String> {
    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Default Extension="jpg" ContentType="image/jpeg"/><Default Extension="jpeg" ContentType="image/jpeg"/><Default Extension="gif" ContentType="image/gif"/><Default Extension="webp" ContentType="image/webp"/><Default Extension="bmp" ContentType="image/bmp"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/></Types>"#;
    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
    let mut state = Docx {
        note,
        root,
        colors,
        metrics,
        media: Vec::new(),
        links: Vec::new(),
        next: 2,
        figure: 0,
        caption: labels.caption,
        allow_external_images: options.allow_external_images,
        mermaid_next: options.mermaid_next,
        mermaid_appearance: options.mermaid_appearance,
    };
    let document = document_xml(title, body, &mut state);
    let document_rels = document_rels(&state.media, &state.links);
    let points = |scale: f64| (metrics.font_size * 1.5 * scale).round().max(16.0) as u32;
    let line = (metrics.line_height * 240.0).round().max(240.0) as u32;
    let styles = DOCX_STYLES
        .replace("$surface-strong", &docx_hex(&colors.surface_strong))
        .replace("$surface-stripe", &docx_hex(&colors.surface_stripe))
        .replace("$surface", &docx_hex(&colors.surface))
        .replace("$subtle", &docx_hex(&colors.subtle))
        .replace("$heading", &docx_hex(&colors.heading))
        .replace("$fg", &docx_hex(&colors.fg))
        .replace("$muted", &docx_hex(&colors.muted))
        .replace("$quote", &docx_hex(&colors.quote_border))
        .replace("$line", &line.to_string())
        .replace("$sz-h1", &points(1.8).to_string())
        .replace("$sz-h2", &points(1.4).to_string())
        .replace("$sz-h3", &points(1.2).to_string())
        .replace("$sz-caption", &points(0.85).to_string())
        .replace("$sz-table", &points(0.9).to_string())
        .replace("$sz-code", &points(0.85).to_string())
        .replace("$sz-body", &points(1.0).to_string());
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in [
        ("[Content_Types].xml", content_types),
        ("_rels/.rels", root_rels),
        ("word/document.xml", document.as_str()),
        ("word/styles.xml", styles.as_str()),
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

fn document_xml(title: &str, body: &str, state: &mut Docx<'_>) -> String {
    let mut xml = String::from(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"><w:body>"#);
    xml.push_str(&paragraph_runs("Heading1", &text_run(title)));
    let lines: Vec<&str> = body.lines().collect();
    let mut fence: Option<Fence> = None;
    let mut index = 0;
    while index < lines.len() {
        let trimmed = lines[index].trim_end();
        let edge = trimmed.trim();
        if let Some(open) = fence.as_mut() {
            if milly_content::closes_fence(edge, open.marker) {
                if let Some(open) = fence.take() {
                    xml.push_str(&fence_xml(open, state));
                }
            } else {
                open.lines.push(trimmed.to_owned());
            }
            index += 1;
            continue;
        }
        if let Some(marker) = milly_content::fence_marker(edge) {
            let lang = edge
                .trim_start_matches(['`', '~'])
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_ascii_lowercase();
            fence = Some(Fence { marker, lang, lines: Vec::new() });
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
                xml.push_str(&table_xml(&rows, state.colors));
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
        } else if let Some(text) = trimmed.trim_start().strip_prefix('>') {
            ("Quote", text.strip_prefix(' ').unwrap_or(text).to_owned())
        } else {
            ("Normal", trimmed.to_owned())
        };
        let figure = milly_content::figure_line(trimmed).is_some();
        let runs = inline_xml(&text, state, figure);
        xml.push_str(&paragraph_runs(style, &runs));
    }
    if let Some(open) = fence.take() {
        xml.push_str(&fence_xml(open, state));
    }
    xml.push_str(r#"<w:sectPr><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="708" w:footer="708" w:gutter="0"/></w:sectPr></w:body></w:document>"#);
    xml
}

struct Fence {
    marker: (u8, usize),
    lang: String,
    lines: Vec<String>,
}

fn fence_xml(fence: Fence, state: &mut Docx<'_>) -> String {
    let source = fence.lines.join("\n");
    let rendered = match fence.lang.as_str() {
        "math" => rich::math_svg(source.trim(), state.metrics.font_size, &state.colors.fg, true)
            .and_then(|svg| rich::rasterize(&svg, 600.0)),
        "mermaid" => rich::mermaid_svg_with_appearance(
            source.trim(),
            state.colors,
            state.metrics.font_size,
            state.mermaid_next,
            state.mermaid_appearance,
        )
        .and_then(|svg| rich::rasterize(&svg, 600.0)),
        _ => None,
    };
    if let Some((bytes, width, height)) = rendered {
        let id = state.next;
        state.next += 1;
        let name = format!("rich{id}.png");
        let scale = (600.0 / width).min(600.0 / height).clamp(0.05, 1.0);
        let cx = (width * scale * 9525.0).round() as i64;
        let cy = (height * scale * 9525.0).round() as i64;
        state.media.push(Media { id, name: name.clone(), bytes });
        return format!(
            "<w:p><w:pPr><w:spacing w:before=\"120\" w:after=\"160\"/><w:jc w:val=\"center\"/></w:pPr>{}</w:p>",
            image_xml(id, &name, cx, cy)
        );
    }
    fence
        .lines
        .iter()
        .map(|line| paragraph_runs("Code", &text_run(line)))
        .collect()
}

fn table_cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

fn table_xml(rows: &[Vec<String>], colors: &Colors) -> String {
    let border = docx_hex(&colors.border);
    let subtle = docx_hex(&colors.subtle);
    let header_fill = docx_hex(&colors.surface_strong);
    let stripe_fill = docx_hex(&colors.surface_stripe);
    let mut xml = format!(
        "<w:tbl><w:tblPr><w:tblW w:w=\"5000\" w:type=\"pct\"/><w:tblBorders>\
         <w:top w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"{border}\"/>\
         <w:left w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"{border}\"/>\
         <w:bottom w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"{border}\"/>\
         <w:right w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"{border}\"/>\
         <w:insideH w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"{subtle}\"/>\
         <w:insideV w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"{subtle}\"/>\
         </w:tblBorders><w:tblCellMar>\
         <w:top w:w=\"80\" w:type=\"dxa\"/><w:left w:w=\"120\" w:type=\"dxa\"/>\
         <w:bottom w:w=\"80\" w:type=\"dxa\"/><w:right w:w=\"120\" w:type=\"dxa\"/>\
         </w:tblCellMar></w:tblPr>"
    );
    for (row_index, row) in rows.iter().enumerate() {
        let header = row_index == 0;
        let striped = row_index > 1 && (row_index - 1) % 2 == 1;
        xml.push_str(if header { "<w:tr><w:trPr><w:tblHeader/></w:trPr>" } else { "<w:tr>" });
        for cell in row {
            xml.push_str("<w:tc>");
            let fill = if header { Some(&header_fill) } else if striped { Some(&stripe_fill) } else { None };
            if let Some(fill) = fill {
                xml.push_str(&format!("<w:tcPr><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{fill}\"/></w:tcPr>"));
            }
            let style = if header { "TableHeader" } else { "TableText" };
            xml.push_str(&paragraph_runs(style, &mark_runs(cell, colors)));
            xml.push_str("</w:tc>");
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

fn code_run(text: &str, colors: &Colors) -> String {
    format!(
        "<w:r><w:rPr><w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\"/><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
        docx_hex(&colors.code_bg),
        xml_escape(text)
    )
}

fn math_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_MATH);
    Parser::new_ext(text, options)
        .into_offset_iter()
        .filter_map(|(event, range)| {
            matches!(event, Event::InlineMath(_) | Event::DisplayMath(_)).then_some(range)
        })
        .collect()
}

fn inline_xml(text: &str, state: &mut Docx<'_>, figure: bool) -> String {
    let colors = state.colors;
    let mut out = String::new();
    let mut cursor = 0;
    let mut plain = 0;
    let code = milly_content::code_ranges(text);
    let math = math_ranges(text);
    loop {
        let image = text[cursor..].find("![").map(|offset| cursor + offset);
        let link = link_open(text, cursor);
        let ticks = text[cursor..].find('`').map(|offset| cursor + offset);
        let dollar = math.iter().find(|range| range.start >= cursor).map(|range| range.start);
        let Some(open) = [image, link, ticks, dollar].into_iter().flatten().min() else {
            break;
        };
        if ticks == Some(open)
            && let Some(span) = code.iter().find(|span| span.start == open)
        {
            out.push_str(&mark_runs(&text[plain..open], colors));
            let run = text[open..].bytes().take_while(|byte| *byte == b'`').count();
            let mut inner = &text[open + run..span.end - run];
            if inner.len() >= 2 && inner.starts_with(' ') && inner.ends_with(' ') && !inner.trim().is_empty() {
                inner = &inner[1..inner.len() - 1];
            }
            out.push_str(&code_run(inner, colors));
            cursor = span.end;
            plain = span.end;
            continue;
        }
        if dollar == Some(open)
            && let Some(span) = math.iter().find(|span| span.start == open)
        {
            out.push_str(&mark_runs(&text[plain..open], colors));
            let raw = &text[open..span.end];
            let delimiter = if raw.starts_with("$$") { 2 } else { 1 };
            let inner = &raw[delimiter..raw.len().saturating_sub(delimiter)];
            let display = delimiter == 2;
            let png = rich::math_svg(inner.trim(), state.metrics.font_size, &state.colors.fg, display)
                .and_then(|svg| rich::rasterize(&svg, 1200.0));
            if let Some((bytes, width, height)) = png {
                let id = state.next;
                state.next += 1;
                let name = format!("math{id}.png");
                let cx = (width * 9525.0).round() as i64;
                let cy = (height * 9525.0).round() as i64;
                state.media.push(Media { id, name: name.clone(), bytes });
                out.push_str(&image_xml(id, &name, cx, cy));
            } else {
                out.push_str(&text_run(raw));
            }
            cursor = span.end;
            plain = span.end;
            continue;
        }
        if image == Some(open) {
            if let Some((alt, source, end)) = image_at(text, open) {
                out.push_str(&mark_runs(&text[plain..open], colors));
                if let Some((data, name, cx, cy)) = image_media(
                    state.note,
                    state.root,
                    source,
                    state.next,
                    state.allow_external_images,
                ) {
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
            out.push_str(&mark_runs(&text[plain..open], colors));
            if let Some(url) = safe_href(url) {
                let id = state.next;
                state.next += 1;
                state.links.push(Link { id, url });
                out.push_str(&format!(
                    "<w:hyperlink r:id=\"rId{id}\"><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:hyperlink>",
                    xml_escape(label)
                ));
            } else {
                out.push_str(&text_run(label));
            }
            cursor = end;
            plain = end;
            continue;
        }
        cursor = open + 1;
    }
    out.push_str(&mark_runs(&text[plain..], colors));
    out
}

fn styled_run(text: &str, bold: bool, italic: bool, strike: bool, code: bool, color: Option<milly_content::highlight::HighlightColor>, colors: &Colors) -> String {
    if text.is_empty() {
        return String::new();
    }
    if !bold && !italic && !strike && !code {
        return match color {
            Some(color) => mark_run(text, color, colors),
            None => text_run(text),
        };
    }
    let mut properties = String::new();
    if code {
        properties.push_str("<w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\"/>");
    }
    if let Some(color) = color {
        properties.push_str(&format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/>", docx_fill(color, colors)));
    } else if code {
        properties.push_str(&format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/>", docx_hex(&colors.code_bg)));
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

fn emphasis_runs(text: &str, color: Option<milly_content::highlight::HighlightColor>, colors: &Colors) -> String {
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
        .map(|(text, bold, italic, strike, code)| styled_run(&text, bold, italic, strike, code, color, colors))
        .collect()
}

fn mark_runs(text: &str, colors: &Colors) -> String {
    let spans = milly_content::highlight::spans(text);
    if spans.is_empty() {
        return emphasis_runs(text, None, colors);
    }
    let mut out = String::new();
    let mut cursor = 0;
    for span in spans {
        out.push_str(&emphasis_runs(&text[cursor..span.whole.start], None, colors));
        out.push_str(&emphasis_runs(&text[span.text], Some(span.color), colors));
        cursor = span.whole.end;
    }
    out.push_str(&emphasis_runs(&text[cursor..], None, colors));
    out
}

fn mark_run(text: &str, color: milly_content::highlight::HighlightColor, colors: &Colors) -> String {
    if text.is_empty() {
        return String::new();
    }
    format!(
        "<w:r><w:rPr><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
        docx_fill(color, colors),
        xml_escape(text)
    )
}

fn hex_rgb(value: &str) -> Option<[u8; 3]> {
    let digits = value.trim().trim_start_matches('#');
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some([channel(0)?, channel(2)?, channel(4)?])
}

fn docx_fill(color: milly_content::highlight::HighlightColor, colors: &Colors) -> String {
    use milly_content::highlight::HighlightColor;
    let rgb = match color {
        HighlightColor::Default => hex_rgb(&colors.highlight_default),
        HighlightColor::Red => hex_rgb(&colors.highlight_red),
        HighlightColor::Orange => hex_rgb(&colors.highlight_orange),
        HighlightColor::Yellow => hex_rgb(&colors.highlight_yellow),
        HighlightColor::Blue => hex_rgb(&colors.highlight_blue),
        HighlightColor::Green => hex_rgb(&colors.highlight_green),
        HighlightColor::Purple => hex_rgb(&colors.highlight_purple),
        HighlightColor::Custom(rgb) => Some(rgb),
    }
    .unwrap_or([0xee, 0xee, 0xee]);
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
    allow_external: bool,
) -> Option<(Vec<u8>, String, i64, i64)> {
    let path = resolve_image(note, root, source, allow_external)?;
    let ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)?;
    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp") {
        return None;
    }
    if std::fs::metadata(&path).ok()?.len() > MAX_IMAGE_BYTES {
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

fn markdown_options() -> Options {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_MATH);
    options
}

fn safe_href(source: &str) -> Option<String> {
    let trimmed = source.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
        return None;
    }
    if trimmed.starts_with('#') {
        return Some(trimmed.to_owned());
    }
    if trimmed.starts_with('/') {
        return (!trimmed.starts_with("//")).then(|| trimmed.to_owned());
    }
    if let Some(colon) = trimmed.find(':') {
        let scheme = &trimmed[..colon];
        if scheme.is_empty()
            || !scheme
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '-' | '.'))
        {
            return None;
        }
        let scheme = scheme.to_ascii_lowercase();
        return matches!(scheme.as_str(), "http" | "https" | "mailto").then(|| trimmed.to_owned());
    }
    Some(trimmed.to_owned())
}

fn resolve_image(
    note: &Path,
    root: Option<&Path>,
    source: &str,
    allow_external: bool,
) -> Option<PathBuf> {
    let source = source.trim();
    if source.is_empty() || source.contains(['\0', '\r', '\n']) || source.starts_with("//") {
        return None;
    }
    let lower = source.to_ascii_lowercase();
    if ["http://", "https://", "data:", "file:", "javascript:"]
        .iter()
        .any(|scheme| lower.starts_with(scheme))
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
        if !canonical.is_file() {
            return None;
        }
        if !allow_external && !canonical.starts_with(&canonical_base) {
            return None;
        }
        Some(canonical)
    })
}

fn data_uri(path: &Path) -> Option<String> {
    if std::fs::metadata(path).ok()?.len() > MAX_IMAGE_BYTES {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let mime = match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("bmp") => "image/bmp",
        _ => return None,
    };
    Some(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

fn strip_highlight_tokens(body: &str) -> String {
    body.chars()
        .map(|ch| {
            if ('\u{E000}'..='\u{E0FF}').contains(&ch) {
                '\u{FFFD}'
            } else {
                ch
            }
        })
        .collect()
}

fn restore_highlight_tokens(html: &str) -> String {
    let mut out = String::with_capacity(html.len() + 64);
    let mut chars = html.chars();
    while let Some(ch) = chars.next() {
        match ch {
            HL_OPEN_DEFAULT => out.push_str("<mark class=\"hl hl-default\">"),
            HL_OPEN_RED => out.push_str("<mark class=\"hl hl-red\">"),
            HL_OPEN_ORANGE => out.push_str("<mark class=\"hl hl-orange\">"),
            HL_OPEN_YELLOW => out.push_str("<mark class=\"hl hl-yellow\">"),
            HL_OPEN_BLUE => out.push_str("<mark class=\"hl hl-blue\">"),
            HL_OPEN_GREEN => out.push_str("<mark class=\"hl hl-green\">"),
            HL_OPEN_PURPLE => out.push_str("<mark class=\"hl hl-purple\">"),
            HL_OPEN_CUSTOM => {
                let mut raw = String::new();
                for inner in chars.by_ref() {
                    if inner == HL_CUSTOM_END {
                        break;
                    }
                    raw.push(inner);
                }
                let values: Vec<u8> = raw
                    .split(',')
                    .filter_map(|part| part.trim().parse::<u8>().ok())
                    .collect();
                if let [r, g, b] = values.as_slice() {
                    out.push_str(&format!(
                        "<mark class=\"hl\" style=\"background:rgba({r}, {g}, {b}, 0.22)\">"
                    ));
                } else {
                    out.push_str("<mark class=\"hl\">");
                }
            }
            HL_CLOSE => out.push_str("</mark>"),
            _ => out.push(ch),
        }
    }
    out
}

struct HtmlTarget<'a, 'l> {
    body: &'a str,
    note: &'a Path,
    root: Option<&'a Path>,
    colors: &'a Colors,
    metrics: &'a Metrics,
    labels: &'a Labels<'l>,
    figures: &'a milly_content::FigureIndex,
    options: ExportOptions,
}

fn render_events(
    events: &[(Event<'static>, std::ops::Range<usize>)],
    target: &HtmlTarget<'_, '_>,
) -> String {
    let HtmlTarget {
        body,
        note,
        root,
        colors,
        metrics,
        labels,
        figures,
        options,
    } = target;
    let mut transformed: Vec<Event<'static>> = Vec::with_capacity(events.len());
    let mut links: Vec<bool> = Vec::new();
    let mut index = 0;
    while index < events.len() {
        let (event, range) = &events[index];
        match event {
            Event::Html(text) | Event::InlineHtml(text) => {
                transformed.push(Event::Text(text.clone()));
                index += 1;
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let info = match kind {
                    CodeBlockKind::Fenced(info) => info.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                let lang = info.split_whitespace().next().unwrap_or_default().to_ascii_lowercase();
                index += 1;
                let mut text = String::new();
                while index < events.len() {
                    match &events[index].0 {
                        Event::End(TagEnd::CodeBlock) => {
                            index += 1;
                            break;
                        }
                        Event::Text(part) => text.push_str(part),
                        Event::SoftBreak | Event::HardBreak => text.push('\n'),
                        _ => {}
                    }
                    index += 1;
                }
                let svg = match lang.as_str() {
                    "math" => rich::math_svg(text.trim(), metrics.font_size, &colors.fg, true),
                    "mermaid" => rich::mermaid_svg_with_appearance(
                        text.trim(),
                        colors,
                        metrics.font_size,
                        options.mermaid_next,
                        options.mermaid_appearance,
                    ),
                    _ => None,
                };
                if let Some(svg) = svg {
                    transformed.push(Event::InlineHtml(format!("<figure class=\"rich {lang}\">{svg}</figure>").into()));
                } else {
                    let class = if lang.is_empty() { String::new() } else { format!(" class=\"language-{}\"", escape(&lang)) };
                    transformed.push(Event::InlineHtml(format!("<pre><code{class}>{}</code></pre>", escape(&text)).into()));
                }
            }
            Event::InlineMath(text) => {
                match rich::math_svg(text, metrics.font_size, &colors.fg, false) {
                    Some(svg) => transformed.push(Event::InlineHtml(
                        format!("<span class=\"math inline\">{svg}</span>").into(),
                    )),
                    None => transformed.push(Event::Text(format!("${text}$").into())),
                }
                index += 1;
            }
            Event::DisplayMath(text) => {
                match rich::math_svg(text, metrics.font_size, &colors.fg, true) {
                    Some(svg) => transformed.push(Event::InlineHtml(
                        format!("<span class=\"math display\">{svg}</span>").into(),
                    )),
                    None => transformed.push(Event::Text(format!("$${text}$$").into())),
                }
                index += 1;
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                let source = dest_url.to_string();
                let start = range.start;
                index += 1;
                let mut alt = String::new();
                while index < events.len() {
                    match &events[index].0 {
                        Event::End(TagEnd::Image) => {
                            index += 1;
                            break;
                        }
                        Event::Text(text)
                        | Event::Code(text)
                        | Event::Html(text)
                        | Event::InlineHtml(text) => alt.push_str(text),
                        Event::SoftBreak | Event::HardBreak => alt.push(' '),
                        _ => {}
                    }
                    index += 1;
                }
                let figure = figures.entries().iter().find(|entry| {
                    let line_end = body[entry.offset..]
                        .find('\n')
                        .map_or(body.len(), |offset| entry.offset + offset);
                    start >= entry.offset && start <= line_end
                });
                let uri = resolve_image(note, *root, &source, options.allow_external_images)
                    .and_then(|path| data_uri(&path));
                if let Some(entry) = figure {
                    let caption = strip_highlight_tokens(&entry.caption);
                    let label = (labels.caption)(entry.number, &caption);
                    let clean_alt = strip_highlight_tokens(&alt);
                    let spec = milly_content::parse_image(&format!("![{clean_alt}]({source})"));
                    let width = spec
                        .width
                        .map(|width| format!(" width=\"{width:.0}\""))
                        .unwrap_or_default();
                    let id = entry
                        .anchor()
                        .map(|anchor| format!(" id=\"{}\"", escape(&anchor)))
                        .unwrap_or_default();
                    let mut html = format!("<figure{id}>");
                    if let Some(uri) = uri {
                        html.push_str(&format!(
                            "<img src=\"{uri}\" alt=\"{}\"{width}>",
                            escape(&caption)
                        ));
                    }
                    html.push_str(&format!(
                        "<figcaption>{}</figcaption></figure>",
                        escape(&label)
                    ));
                    transformed.push(Event::InlineHtml(html.into()));
                } else if let Some(uri) = uri {
                    let alt = strip_highlight_tokens(&alt);
                    transformed.push(Event::InlineHtml(
                        format!("<img src=\"{uri}\" alt=\"{}\">", escape(&alt)).into(),
                    ));
                } else {
                    transformed.push(Event::Text(alt.into()));
                }
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                if let Some(url) = safe_href(dest_url) {
                    links.push(true);
                    transformed.push(Event::Start(Tag::Link {
                        link_type: *link_type,
                        dest_url: url.into(),
                        title: title.clone(),
                        id: id.clone(),
                    }));
                } else {
                    links.push(false);
                }
                index += 1;
            }
            Event::End(TagEnd::Link) => {
                if links.pop() == Some(true) {
                    transformed.push(Event::End(TagEnd::Link));
                }
                index += 1;
            }
            other => {
                transformed.push(other.clone());
                index += 1;
            }
        }
    }
    let mut content = String::new();
    html::push_html(&mut content, transformed.into_iter());
    content
}

fn css_number(value: f64) -> String {
    format!("{value:.2}").trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn render_html(
    title: &str,
    colors: &Colors,
    metrics: &Metrics,
    target: &HtmlTarget<'_, '_>,
) -> Result<Vec<u8>, String> {
    let events: Vec<(Event<'static>, std::ops::Range<usize>)> =
        Parser::new_ext(target.body, markdown_options())
            .into_offset_iter()
            .map(|(event, range)| (event.into_static(), range))
            .collect();
    let content = render_events(&events, target);
    let content = restore_highlight_tokens(&content);
    let title = escape(title);
    let style = HTML_STYLE
        .replace("$bg", &colors.bg)
        .replace("$fg", &colors.fg)
        .replace("$heading", &colors.heading)
        .replace("$muted", &colors.muted)
        .replace("$link", &colors.link)
        .replace("$border", &colors.border)
        .replace("$subtle", &colors.subtle)
        .replace("$surface-strong", &colors.surface_strong)
        .replace("$surface-stripe", &colors.surface_stripe)
        .replace("$surface", &colors.surface)
        .replace("$code-bg", &colors.code_bg)
        .replace("$quote-border", &colors.quote_border)
        .replace("$font-size", &format!("{}px", css_number(metrics.font_size)))
        .replace("$line-height", &css_number(metrics.line_height))
        .replace("$max-width", &format!("{}px", css_number(metrics.max_width)))
        .replace("$radius", &format!("{}px", css_number(metrics.radius)));
    let highlight = highlight_css(colors);
    let page = format!(
        "<!doctype html>\n<html><head><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'\"><meta name=\"referrer\" content=\"no-referrer\"><title>{title}</title><style>\n{style}\n{highlight}</style></head><body><article>{content}</article></body></html>\n"
    );
    Ok(page.into_bytes())
}

const HTML_STYLE: &str = r#":root {
  --bg: $bg;
  --fg: $fg;
  --heading: $heading;
  --muted: $muted;
  --link: $link;
  --border: $border;
  --subtle: $subtle;
  --surface: $surface;
  --surface-strong: $surface-strong;
  --surface-stripe: $surface-stripe;
  --code-bg: $code-bg;
  --quote-border: $quote-border;
  --radius: $radius;
}
* { box-sizing: border-box; }
body { background: var(--bg); color: var(--fg); font-family: system-ui, -apple-system, "Segoe UI", Roboto, Inter, sans-serif; font-size: $font-size; line-height: $line-height; max-width: $max-width; margin: 48px auto; padding: 0 24px; }
article > :first-child { margin-top: 0; }
h1, h2, h3, h4 { line-height: 1.25; letter-spacing: -0.01em; margin: 1.6em 0 0.6em; font-weight: 650; color: var(--heading); }
h1 { font-size: 2em; }
h2 { font-size: 1.45em; padding-bottom: 0.3em; border-bottom: 1px solid var(--subtle); }
h3 { font-size: 1.2em; }
p { margin: 0 0 1em; }
a { color: var(--link); text-decoration-thickness: 0.08em; text-underline-offset: 0.18em; }
a:hover { text-decoration-thickness: 0.14em; }
strong { font-weight: 650; }
hr { border: 0; border-top: 1px solid var(--subtle); margin: 2em 0; }
img { max-width: 100%; height: auto; border-radius: var(--radius); border: 1px solid var(--subtle); box-shadow: 0 1px 2px rgba(0, 0, 0, 0.06), 0 8px 24px rgba(0, 0, 0, 0.06); vertical-align: middle; background: var(--surface); }
figure { margin: 28px 0; text-align: center; }
figure img { display: block; margin: 0 auto; }
figure.rich { margin: 24px 0; padding: 16px; border: 1px solid var(--subtle); border-radius: var(--radius); background: var(--surface); overflow-x: auto; }
figure.rich svg { max-width: 100%; height: auto; }
figure.rich.math { padding: 12px 16px; }
.math { white-space: nowrap; }
.math svg { max-width: 100%; }
.math.display { display: block; margin: 18px 0; text-align: center; }
.math.display svg { height: auto; }
figcaption { margin-top: 10px; font-size: 0.9em; font-style: italic; color: var(--muted); }
blockquote { margin: 1.25em 0; padding: 12px 16px; border-left: 3px solid var(--quote-border); border-radius: 0 8px 8px 0; background: var(--surface); color: var(--fg); }
blockquote > :last-child { margin-bottom: 0; }
ul, ol { padding-left: 1.5em; margin: 0 0 1em; }
li + li { margin-top: 0.2em; }
li > p { margin-bottom: 0.4em; }
input[type="checkbox"] { accent-color: var(--link); margin-right: 0.35em; }
code { font-family: ui-monospace, "SFMono-Regular", Consolas, "Liberation Mono", monospace; font-size: 0.9em; background: var(--code-bg); border: 1px solid var(--subtle); border-radius: 5px; padding: 0.12em 0.35em; }
pre { margin: 1.25em 0; background: var(--surface); border: 1px solid var(--subtle); border-radius: var(--radius); padding: 16px; overflow: auto; line-height: 1.55; }
pre code { background: transparent; border: 0; border-radius: 0; padding: 0; font-size: 0.9em; }
table { width: 100%; margin: 1.5em 0; border-collapse: separate; border-spacing: 0; border: 1px solid var(--subtle); border-radius: var(--radius); overflow: hidden; font-size: 0.95em; }
th, td { padding: 8px 12px; text-align: left; border-bottom: 1px solid var(--subtle); }
th { background: var(--surface-strong); font-weight: 650; color: var(--heading); }
tr:nth-child(even) td { background: var(--surface-stripe); }
tr:last-child td { border-bottom: 0; }
th:not(:last-child), td:not(:last-child) { border-right: 1px solid var(--subtle); }
::selection { background: var(--surface-strong); }
@media (max-width: 640px) { body { margin: 24px auto; padding: 0 16px; } h1 { font-size: 1.7em; } }
@media print { body { max-width: none; margin: 0; padding: 0; } img, pre, table { box-shadow: none; } }"#;

const DOCX_STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:eastAsia="Calibri"/><w:sz w:val="$sz-body"/><w:color w:val="$fg"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="160" w:line="$line" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults>
  <w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/></w:style>
  <w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:pPr><w:keepNext/><w:spacing w:before="360" w:after="160"/><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:b/><w:color w:val="$heading"/><w:sz w:val="$sz-h1"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:pPr><w:keepNext/><w:spacing w:before="280" w:after="120"/><w:outlineLvl w:val="1"/></w:pPr><w:rPr><w:b/><w:color w:val="$heading"/><w:sz w:val="$sz-h2"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="Heading3"><w:name w:val="heading 3"/><w:pPr><w:keepNext/><w:spacing w:before="240" w:after="80"/><w:outlineLvl w:val="2"/></w:pPr><w:rPr><w:b/><w:color w:val="$heading"/><w:sz w:val="$sz-h3"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="Code"><w:name w:val="Code"/><w:pPr><w:shd w:val="clear" w:color="auto" w:fill="$surface"/><w:spacing w:before="0" w:after="0" w:line="240" w:lineRule="auto"/><w:ind w:left="120" w:right="120"/></w:pPr><w:rPr><w:rFonts w:ascii="Consolas" w:hAnsi="Consolas"/><w:color w:val="$fg"/><w:sz w:val="$sz-code"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="Quote"><w:name w:val="Quote"/><w:pPr><w:pBdr><w:left w:val="single" w:sz="18" w:space="8" w:color="$quote"/></w:pBdr><w:spacing w:before="120" w:after="160"/><w:ind w:left="240"/></w:pPr><w:rPr><w:i/><w:color w:val="$muted"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="Caption"><w:name w:val="caption"/><w:pPr><w:jc w:val="center"/><w:spacing w:before="80" w:after="160"/></w:pPr><w:rPr><w:i/><w:color w:val="$muted"/><w:sz w:val="$sz-caption"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="ListParagraph"><w:name w:val="List Paragraph"/><w:pPr><w:spacing w:after="80"/><w:ind w:left="360"/></w:pPr></w:style>
  <w:style w:type="paragraph" w:styleId="TableText"><w:name w:val="Table Text"/><w:rPr><w:sz w:val="$sz-table"/><w:color w:val="$fg"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="TableHeader"><w:name w:val="Table Header"/><w:rPr><w:b/><w:sz w:val="$sz-table"/><w:color w:val="$heading"/></w:rPr></w:style>
</w:styles>"#;

fn docx_hex(value: &str) -> String {
    value.trim().trim_start_matches('#').to_ascii_uppercase()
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
            let marker = match span.color {
                HighlightColor::Default => HL_OPEN_DEFAULT.to_string(),
                HighlightColor::Red => HL_OPEN_RED.to_string(),
                HighlightColor::Orange => HL_OPEN_ORANGE.to_string(),
                HighlightColor::Yellow => HL_OPEN_YELLOW.to_string(),
                HighlightColor::Blue => HL_OPEN_BLUE.to_string(),
                HighlightColor::Green => HL_OPEN_GREEN.to_string(),
                HighlightColor::Purple => HL_OPEN_PURPLE.to_string(),
                HighlightColor::Custom([r, g, b]) => {
                    format!("{HL_OPEN_CUSTOM}{r},{g},{b}{HL_CUSTOM_END}")
                }
            };
            out.push_str(&marker);
            out.push_str(&content[span.text]);
            out.push(HL_CLOSE);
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
            heading: "#111111".into(),
            muted: "#6b7280".into(),
            link: "#0055aa".into(),
            border: "#d1d5db".into(),
            subtle: "#e5e7eb".into(),
            surface: "#f3f4f6".into(),
            surface_strong: "#e5e7eb".into(),
            surface_stripe: "#fafafa".into(),
            code_bg: "#eef2f7".into(),
            quote_border: "#1471eb".into(),
            highlight_default: "#ffea00".into(),
            highlight_red: "#ff3c29".into(),
            highlight_orange: "#ff8400".into(),
            highlight_yellow: "#ffea00".into(),
            highlight_blue: "#1471eb".into(),
            highlight_green: "#03c500".into(),
            highlight_purple: "#9333ea".into(),
        }
    }

    fn caption(_number: usize, text: &str) -> String {
        text.to_owned()
    }

    fn reference(_number: usize) -> String {
        String::new()
    }

    #[test]
    fn html_export_carries_theme_colors_and_polished_styles() {
        let labels = Labels { caption: &caption, reference: &reference, figures: "Figures" };
        let body = "# Heading\n\n> Quote\n\n| A | B |\n| - | - |\n| 1 | 2 |\n\n```rust\nfn main() {}\n```\n";
        let text = String::from_utf8(html("Title", body, &colors(), Path::new("note.md"), None, &labels).unwrap()).unwrap();
        assert!(text.contains("--bg: #ffffff"), "{text}");
        assert!(text.contains("--link: #0055aa"), "{text}");
        assert!(text.contains("--surface: #f3f4f6"), "{text}");
        assert!(text.contains("--quote-border: #1471eb"), "{text}");
        assert!(!text.contains("color-mix("), "export uses theme tokens, not derived mixes: {text}");
        assert!(text.contains("blockquote {") && text.contains("pre {"), "{text}");
    }

    #[test]
    fn export_metrics_drive_html_and_docx_dimensions() {
        let labels = Labels { caption: &caption, reference: &reference, figures: "Figures" };
        let metrics = Metrics { font_size: 20.0, line_height: 1.9, max_width: 900.0, radius: 14.0 };
        let body = "# Heading\n\nBody text.\n";
        let html = html_styled("Title", body, &colors(), &metrics, Path::new("note.md"), None, &labels).unwrap();
        let html = String::from_utf8(html).unwrap();
        assert!(html.contains("font-size: 20px") && html.contains("line-height: 1.9"), "{html}");
        assert!(html.contains("max-width: 900px") && html.contains("--radius: 14px"), "{html}");
        let bytes = docx_styled("Title", body, &colors(), &metrics, Path::new("note.md"), None, &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut styles = String::new();
        archive.by_name("word/styles.xml").unwrap().read_to_string(&mut styles).unwrap();
        assert!(styles.contains("w:sz w:val=\"30\""), "body 20px -> 30 half-points: {styles}");
        assert!(styles.contains("w:line=\"456\""), "line height 1.9 -> 456: {styles}");
        assert!(styles.contains("w:sz w:val=\"54\""), "heading scales to 54 half-points: {styles}");
    }

    #[test]
    fn html_renders_math_and_mermaid_as_svg() {
        let labels = Labels { caption: &caption, reference: &reference, figures: "Figures" };
        let body = "Inline $E = mc^2$ text.\n\n$$\na^2 + b^2 = c^2\n$$\n\n```math\n\\frac{1}{2}\n```\n\n```mermaid\ngraph TD\n  A[One] --> B[Two]\n```\n";
        let text = String::from_utf8(
            html("Title", body, &colors(), Path::new("note.md"), None, &labels).unwrap(),
        )
        .unwrap();
        assert_eq!(text.matches("<figure class=\"rich").count(), 3, "{text}");
        assert!(text.contains("figure class=\"rich math\""), "{text}");
        assert!(text.contains("figure class=\"rich mermaid\""), "{text}");
        assert!(text.contains("<span class=\"math inline\">"), "{text}");
        assert!(text.contains("<svg"), "{text}");
        assert!(!text.contains("language-math"), "math falls back to code: {text}");
        assert!(!text.contains("language-mermaid"), "mermaid falls back to code: {text}");
        assert!(!text.contains("$E = mc^2$"), "inline math keeps raw source: {text}");
    }

    #[test]
    fn html_uses_next_mermaid_svg_when_requested() {
        let labels = Labels { caption: &caption, reference: &reference, figures: "Figures" };
        let body = "```mermaid\nflowchart LR\n  A[One] --> B[Two]\n```\n";
        let render = |options| {
            String::from_utf8(
                html_with_style("Title", body, &colors(), &Metrics::default(), Path::new("note.md"), None, &labels, options)
                    .unwrap(),
            )
            .unwrap()
        };
        let classic = render(ExportOptions::default());
        let next = render(ExportOptions { mermaid_next: true, ..ExportOptions::default() });
        assert!(!classic.contains("marker-end=\"url(#arrow)\""), "default keeps Classic: {classic}");
        assert!(next.contains("One") && next.contains("linearGradient"), "Next Flowchart SVG: {next}");
    }

    #[test]
    fn docx_embeds_math_and_mermaid_as_png() {
        let labels = Labels { caption: &caption, reference: &reference, figures: "Figures" };
        let body = "Inline $E = mc^2$ text.\n\n$$\na^2 + b^2 = c^2\n$$\n\n```mermaid\ngraph TD\n  A[One] --> B[Two]\n```\n";
        let bytes = docx("Title", body, &colors(), Path::new("note.md"), None, &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let names: Vec<String> = (0..archive.len())
            .filter_map(|index| {
                let file = archive.by_index(index).ok()?;
                Some(file.name().ok()?.into_owned())
            })
            .collect();
        let media: Vec<&String> = names.iter().filter(|name| name.starts_with("word/media/")).collect();
        assert_eq!(media.len(), 3, "{names:?}");
        assert!(media.iter().any(|name| name.contains("rich")), "{names:?}");
        assert!(media.iter().any(|name| name.contains("math")), "{names:?}");
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert_eq!(document.matches("<w:drawing>").count(), 3, "{document}");
        assert!(!document.contains("$E = mc^2$"), "inline math keeps raw source: {document}");
        assert!(!document.contains("w:val=\"Code\""), "rich blocks should not fall back to code: {document}");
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
        assert!(text.contains("<figcaption>First</figcaption>"), "captions are not auto-numbered: {text}");
        assert!(text.contains("<figcaption>Second</figcaption>"), "{text}");
        assert!(!text.contains("Figure 1"), "no automatic figure numbers: {text}");
        assert!(text.contains("See First."), "the label becomes the caption text: {text}");
        assert!(!text.contains("{#fig:first}"), "the label never reaches the page");
        assert!(text.contains("data:image/png;base64,MTIz"));
        assert!(text.contains("<figure id=\"fig-first\">"), "the figure gets an anchor");
        assert!(!text.contains("section class=\"figures\""), "no numbered figure list is appended");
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
        assert!(text.contains("<figcaption>Pic</figcaption>"), "{text}");
        assert!(text.contains("See Pic."), "{text}");
        assert!(!text.contains("Figure 1"), "{text}");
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
        assert!(text.contains("<figcaption>Quoted</figcaption>"), "{text}");
        assert!(text.contains("<figcaption>After</figcaption>"), "{text}");
        assert!(text.contains("See Quoted."), "{text}");
        assert!(!text.contains("Figure 1") && !text.contains("Figure 2"), "{text}");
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
    fn docx_uses_polished_styles_for_quotes_code_and_tables() {
        let directory = tempfile::tempdir().unwrap();
        let note = directory.path().join("note.md");
        let labels = Labels { caption: &caption, reference: &reference, figures: "Figures" };
        let body = "## Section\n\n> Quote\n\n```rust\nlet x = 1;\n```\n\n| A | B |\n| - | - |\n| 1 | 2 |\n| 3 | 4 |\n";
        let mut palette = colors();
        palette.heading = "#123456".into();
        palette.quote_border = "#654321".into();
        palette.surface = "#abcdef".into();
        palette.surface_stripe = "#fedcba".into();
        let bytes = docx("Title", body, &palette, &note, None, &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut styles = String::new();
        archive.by_name("word/styles.xml").unwrap().read_to_string(&mut styles).unwrap();
        assert!(styles.contains("w:styleId=\"Quote\"") && styles.contains("w:styleId=\"Caption\""), "{styles}");
        assert!(styles.contains("w:fill=\"ABCDEF\"") && styles.contains("w:styleId=\"TableHeader\""), "{styles}");
        assert!(styles.contains("w:color w:val=\"123456\"") && styles.contains("w:color=\"654321\""), "{styles}");
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert!(document.contains("<w:pStyle w:val=\"Quote\"/>"), "{document}");
        assert!(document.contains("<w:pStyle w:val=\"TableHeader\"/>"), "{document}");
        assert!(document.contains("w:fill=\"FEDCBA\""), "{document}");
        assert!(document.contains("w:tblHeader"), "{document}");
    }

    #[test]
    fn docx_has_tables_links_images_and_captions() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("pic.png"), b"png-bytes").unwrap();
        let note = directory.path().join("note.md");
        let body = "# Heading\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n[site](https://example.com)\n\n![Pic {#fig:pic}](pic.png)\n\nSee [[#fig:pic]].\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let bytes = docx("Title", body, &colors(), &note, Some(directory.path()), &labels).unwrap();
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
        assert!(document.contains(">Pic</w:t>"), "plain caption under the image: {document}");
        assert!(document.contains("See Pic."), "the label becomes the caption text: {document}");
        assert!(!document.contains("Figure 1"), "captions are not auto-numbered: {document}");
        assert!(!document.contains("Figures"), "no figure list is appended");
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
        let bytes = docx("Title", body, &colors(), &note, Some(directory.path()), &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert!(document.contains(">Real</w:t>"), "caption is exported without a number: {document}");
        assert!(document.contains("See Real."), "{document}");
        assert!(!document.contains("Figure 1") && !document.contains("Figure 2"), "{document}");
    }

    #[test]
    fn docx_preserves_literal_wiki_links_and_page_embeds() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("pic.png"), b"png-bytes").unwrap();
        let note = directory.path().join("note.md");
        let body = "See [[Note]] and ![[Note|Alias]] brackets.\n\n![Real](pic.png)\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let bytes = docx("Title", body, &colors(), &note, Some(directory.path()), &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert!(document.contains("See [[Note]] and ![[Note|Alias]] brackets."), "{document}");
        assert!(document.contains(">Real</w:t>"), "a real caption still exports: {document}");
    }

    #[test]
    fn docx_renders_tilde_fences_as_code() {
        let directory = tempfile::tempdir().unwrap();
        let note = directory.path().join("note.md");
        let body = "~~~rust\nlet x = **not bold**;\n~~~\n\nAfter\n";
        let figures = "Figures";
        let labels = Labels { caption: &caption, reference: &reference, figures };
        let bytes = docx("Title", body, &colors(), &note, None, &labels).unwrap();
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
        let bytes = docx("Title", body, &colors(), &note, None, &labels).unwrap();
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
        let bytes = docx("Title", body, &colors(), &note, None, &labels).unwrap();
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
        let bytes = docx("Title", body, &colors(), &note, None, &labels).unwrap();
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
        let bytes = docx("Title", body, &colors(), &note, None, &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert!(document.contains("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"FFFAC7\"/>"), "{document}");
        assert!(document.contains("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"FFD4D0\"/>"), "{document}");
        assert!(document.contains("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"CBE0FB\"/>"), "{document}");
        assert!(document.contains(">plain</w:t>") && document.contains(">red</w:t>") && document.contains(">blue</w:t>"));
        assert!(!document.contains("=={") && !document.contains("==🔴"), "markers never reach the document");
    }

    #[test]
    fn html_offline_profile_filters_active_markup_links_and_external_images() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("vault");
        std::fs::create_dir(&root).unwrap();
        std::fs::write(directory.path().join("outside.png"), b"OUTSIDE").unwrap();
        std::fs::write(root.join("pic.png"), b"INSIDE").unwrap();
        let note = root.join("note.md");
        let body = "<img src=\"https://evil.example/a.png\" onerror=\"alert(1)\">\n\n<script>alert(2)</script>\n\n[js](javascript:alert(1)) [data](data:text/html,x) [proto](//evil.example/x) [local](docs/a.html) [web](https://example.com)\n\n![inside](pic.png)\n\n![outside](../outside.png)\n\n![remote](https://example.com/x.png)\n";
        let labels = Labels { caption: &caption, reference: &reference, figures: "Figures" };
        let text = String::from_utf8(
            html("Title", body, &colors(), &note, Some(&root), &labels).unwrap(),
        )
        .unwrap();
        assert!(text.contains("Content-Security-Policy"), "{text}");
        assert!(!text.contains("<script"), "{text}");
        assert!(!text.contains("<img src=\"https://"), "{text}");
        assert!(!text.contains("href=\"javascript:"), "{text}");
        assert!(!text.contains("href=\"data:"), "{text}");
        assert!(!text.contains("href=\"//evil"), "{text}");
        assert!(text.contains("href=\"docs/a.html\""), "{text}");
        assert!(text.contains("href=\"https://example.com\""), "{text}");
        assert!(text.contains(&base64::engine::general_purpose::STANDARD.encode(b"INSIDE")));
        assert!(!text.contains(&base64::engine::general_purpose::STANDARD.encode(b"OUTSIDE")));
        assert!(text.contains("remote"), "missing remote image falls back to alt text");

        let opted = String::from_utf8(
            html_with(
                "Title",
                body,
                &colors(),
                &note,
                Some(&root),
                &labels,
                ExportOptions { allow_external_images: true, ..ExportOptions::default() },
            )
            .unwrap(),
        )
        .unwrap();
        assert!(opted.contains(&base64::engine::general_purpose::STANDARD.encode(b"OUTSIDE")));
        assert!(!opted.contains("<img src=\"https://"), "opt-in never fetches remote images");
    }

    #[cfg(unix)]
    #[test]
    fn html_and_docx_skip_symlinks_escaping_the_vault_unless_explicitly_allowed() {
        use std::os::unix::fs::symlink;
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("vault");
        std::fs::create_dir(&root).unwrap();
        let secret = directory.path().join("secret.png");
        std::fs::write(&secret, b"SECRET").unwrap();
        symlink(&secret, root.join("link.png")).unwrap();
        let note = root.join("note.md");
        let labels = Labels { caption: &caption, reference: &reference, figures: "Figures" };

        let text = String::from_utf8(
            html("Title", "![link](link.png)", &colors(), &note, Some(&root), &labels).unwrap(),
        )
        .unwrap();
        assert!(!text.contains(&base64::engine::general_purpose::STANDARD.encode(b"SECRET")));

        let opted = String::from_utf8(
            html_with(
                "Title",
                "![link](link.png)",
                &colors(),
                &note,
                Some(&root),
                &labels,
                ExportOptions { allow_external_images: true, ..ExportOptions::default() },
            )
            .unwrap(),
        )
        .unwrap();
        assert!(opted.contains(&base64::engine::general_purpose::STANDARD.encode(b"SECRET")));

        let bytes = docx_with(
            "Title",
            "![link](link.png)",
            &colors(),
            &note,
            Some(&root),
            &labels,
            ExportOptions::default(),
        )
        .unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert!(!document.contains("<w:drawing>"), "symlink outside the vault is skipped: {document}");

        let bytes = docx_with(
            "Title",
            "![link](link.png)",
            &colors(),
            &note,
            Some(&root),
            &labels,
            ExportOptions { allow_external_images: true, ..ExportOptions::default() },
        )
        .unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert!(document.contains("<w:drawing>"), "explicit opt-in embeds the local file: {document}");
    }

    #[test]
    fn docx_filters_unsafe_links_and_external_images_unless_allowed() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("vault");
        std::fs::create_dir(&root).unwrap();
        std::fs::write(directory.path().join("outside.png"), b"OUTSIDE").unwrap();
        std::fs::write(root.join("inside.png"), b"INSIDE").unwrap();
        let note = root.join("note.md");
        let body = "<script>alert(1)</script>\n\n[bad](javascript:alert(1)) [ok](https://example.com)\n\n![inside](inside.png)\n\n![outside](../outside.png)\n\n![remote](https://example.com/remote.png)\n";
        let labels = Labels { caption: &caption, reference: &reference, figures: "Figures" };
        let bytes = docx("Title", body, &colors(), &note, Some(&root), &labels).unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        let mut rels = String::new();
        archive.by_name("word/_rels/document.xml.rels").unwrap().read_to_string(&mut rels).unwrap();
        assert_eq!(document.matches("<w:drawing>").count(), 1, "{document}");
        assert!(!document.contains("<script"), "raw HTML stays escaped text: {document}");
        assert!(!rels.contains("javascript:"), "{rels}");
        assert!(rels.contains("https://example.com"), "{rels}");
        assert!(!rels.contains("remote.png"), "{rels}");
        let mut media = 0;
        for index in 0..archive.len() {
            if archive
                .by_index(index)
                .unwrap()
                .name()
                .is_ok_and(|name| name.starts_with("word/media/"))
            {
                media += 1;
            }
        }
        assert_eq!(media, 1);

        let bytes = docx_with(
            "Title",
            body,
            &colors(),
            &note,
            Some(&root),
            &labels,
            ExportOptions { allow_external_images: true, ..ExportOptions::default() },
        )
        .unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive.by_name("word/document.xml").unwrap().read_to_string(&mut document).unwrap();
        assert_eq!(document.matches("<w:drawing>").count(), 2, "remote is still skipped: {document}");
        let mut found_outside = false;
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index).unwrap();
            if entry
                .name()
                .is_ok_and(|name| name.starts_with("word/media/"))
            {
                let mut bytes = Vec::new();
                entry.read_to_end(&mut bytes).unwrap();
                found_outside |= bytes == b"OUTSIDE";
            }
        }
        assert!(found_outside, "explicit opt-in includes the external local image");
    }
}
