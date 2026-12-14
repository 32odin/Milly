use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use base64::Engine;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use aquilum_core::Core;
use masonry::app::{RenderRoot, RenderRootOptions, WindowSizePolicy};
use masonry::core::{NewWidget, WindowEvent};
use masonry::dpi::PhysicalSize;
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::Flex;
use pulldown_cmark::{Options, Parser, html};

use super::super::book::Picked;
use super::super::{App, jobs};
use super::super::embeds::Embeds;
use crate::native_dialog::Destination;
use crate::ui::editor::resolve::Resolver;
use crate::ui::editor::{Smart, TextEditor};
use crate::ui::tokens::size;
use crate::ui::{style, theme};
use crate::i18n::t;
use super::super::confirm::Confirmed;

const LOADING: Duration = Duration::from_secs(15);

pub(in crate::app) type Loading = (Embeds, Receiver<()>);

pub(in crate::app) fn loading(core: &Arc<Core>, root: &Path, note: PathBuf, data_dir: &Path, renderers: milly_kernel::RendererRegistry) -> Loading {
    let (changed, changes) = channel();
    let wake = move || {
        let _ = changed.send(());
    };
    (Embeds::new(Arc::clone(core), root.to_path_buf(), note, data_dir.join("remote"), Arc::new(wake), renderers), changes)
}

fn stem(note: &Path) -> String {
    note.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

impl App {
    pub(in crate::app) fn export_pdf(&mut self, _root: &mut RenderRoot) {
        let Some(note) = self.note.as_ref().map(|n| n.path.clone()) else { return };
        let name = format!("{}.pdf", stem(&note));
        self.pick(move || crate::native_dialog::save_file("PDF", &["pdf"], &name).map(|dest| Picked::Pdf(note, dest)));
    }

    /// Экспорт идёт в фоне под заставкой ожидания (та же, что у загрузки обновления); итог — `pdf_written`.
    pub(in crate::app) fn write_pdf(&mut self, root: &mut RenderRoot, dest: Destination) {
        let Some(note) = self.note.as_ref().map(|n| n.path.clone()) else { return };
        let (body, smart) = (self.body(), Smart::from_config(&self.workspace.core.settings.get_config()));
        let renderers = self.plugin_host.block_renderers().clone();
        let embeds = self.tree.root().map(|root| loading(&self.workspace.core, root, note.clone(), &self.workspace.data_dir, renderers));
        super::super::update::splash(root, &mut self.update.exporting, Some((t("pdfExport.saving"), dest.to_string(), None)));
        self.own(jobs::deliver("экспорт PDF", self.picked_tx.clone(), &self.workspace.wake, move || {
            let written = render(&stem(&note), body, smart, embeds).and_then(|pdf| dest.write(&pdf));
            Some(Picked::Exported(written.map_err(|error| format!("{dest}: {error}"))))
        }));
    }

    pub(in crate::app) fn export_html(&mut self, _root: &mut RenderRoot) {
        let Some(note) = self.note.as_ref().map(|n| n.path.clone()) else { return };
        let name = format!("{}.html", stem(&note));
        self.pick(move || crate::native_dialog::save_file("HTML", &["html"], &name).map(|dest| Picked::Html(note, dest)));
    }

    pub(in crate::app) fn write_html(&mut self, root: &mut RenderRoot, dest: Destination) {
        let Some(note) = self.note.as_ref().map(|n| n.path.clone()) else { return };
        let body = self.body().to_string();
        let title = stem(&note);
        let note_path = note.clone();
        let vault_root = self.tree.root().map(Path::to_path_buf);
        let body = html_figures(&body);
        let theme = theme::current();
        let (bg, fg, link, border) = (
            css(theme.bg_canvas),
            css(theme.text_primary),
            css(theme.text_link),
            css(theme.border_default),
        );
        super::super::update::splash(root, &mut self.update.exporting, Some((t("editor.exportHtml"), dest.to_string(), None)));
        self.own(jobs::deliver("Экспорт HTML", self.picked_tx.clone(), &self.workspace.wake, move || {
            let written = render_html(&title, &body, &bg, &fg, &link, &border).and_then(|html| {
                let html = String::from_utf8_lossy(&html);
                dest.write(embed_images(&html, &note_path, vault_root.as_deref()).as_bytes())
            });
            Some(Picked::HtmlExported(written.map_err(|error| format!("{dest}: {error}"))))
        }));
    }

    pub(in crate::app) fn html_written(&mut self, root: &mut RenderRoot, written: Result<(), String>) {
        super::super::update::splash(root, &mut self.update.exporting, None);
        if let Err(error) = written {
            report!("не экспортирован в HTML: {error}");
            self.ask(root, Confirmed::ExportHtml, &t("editor.exportHtml"), &error, &t("common.close"), &t("editor.exportHtml"));
        }
    }

    /// Заставка уходит; если PDF не записан — окно с ошибкой и повтором, а не только строка в журнале (issue #75).
    pub(in crate::app) fn export_docx(&mut self, _root: &mut RenderRoot) {
        let Some(note) = self.note.as_ref().map(|n| n.path.clone()) else { return };
        let name = format!("{}.docx", stem(&note));
        self.pick(move || crate::native_dialog::save_file("DOCX", &["docx"], &name).map(|dest| Picked::Docx(note, dest)));
    }

    pub(in crate::app) fn write_docx(&mut self, root: &mut RenderRoot, dest: Destination) {
        let Some(note) = self.note.as_ref().map(|n| n.path.clone()) else { return };
        let body = self.body().to_string();
        let title = stem(&note);
        let vault_root = self.tree.root().map(Path::to_path_buf);
        let note_path = note.clone();
        super::super::update::splash(root, &mut self.update.exporting, Some((t("editor.exportDocx"), dest.to_string(), None)));
        self.own(jobs::deliver("Экспорт DOCX", self.picked_tx.clone(), &self.workspace.wake, move || {
            let written = render_docx(&title, &body, &note_path, vault_root.as_deref())
                .and_then(|docx| dest.write(&docx));
            Some(Picked::DocxExported(written.map_err(|error| format!("{dest}: {error}"))))
        }));
    }

    pub(in crate::app) fn docx_written(&mut self, root: &mut RenderRoot, written: Result<(), String>) {
        super::super::update::splash(root, &mut self.update.exporting, None);
        if let Err(error) = written {
            report!("не экспортирован в DOCX: {error}");
            self.ask(root, Confirmed::ExportDocx, &t("editor.exportDocx"), &error, &t("common.close"), &t("editor.exportDocx"));
        }
    }

    pub(in crate::app) fn pdf_written(&mut self, root: &mut RenderRoot, written: Result<(), String>) {
        super::super::update::splash(root, &mut self.update.exporting, None);
        if let Err(error) = written {
            report!("не экспортирован в PDF: {error}");
            self.ask(root, Confirmed::ExportPdf, &t("pdfExport.failed"), &error, &t("common.close"), &t("pdfExport.retry"));
        }
    }
}

pub(in crate::app) fn render(title: &str, body: crop::Rope, smart: Smart, embeds: Option<Loading>) -> Result<Vec<u8>, String> {
    theme::printing(|| paper(title, body, smart, embeds))
}

struct Media {
    id: usize,
    name: String,
    bytes: Vec<u8>,
}

fn render_docx(
    title: &str,
    body: &str,
    note: &Path,
    root: Option<&Path>,
) -> Result<Vec<u8>, String> {
    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Default Extension="jpg" ContentType="image/jpeg"/><Default Extension="jpeg" ContentType="image/jpeg"/><Default Extension="gif" ContentType="image/gif"/><Default Extension="webp" ContentType="image/webp"/><Default Extension="bmp" ContentType="image/bmp"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/></Types>"#;
    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
    let mut media = Vec::new();
    let mut links = Vec::new();
    let mut next_link = 2;
    let mut figure = 0;
    let document = document_xml(
        title,
        body,
        note,
        root,
        &mut media,
        &mut links,
        &mut next_link,
        &mut figure,
    );
    let document_rels = document_rels(&media, &links);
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
    for image in &media {
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        writer
            .start_file(format!("word/media/{}", image.name), options)
            .map_err(|error| error.to_string())?;
        writer.write_all(&image.bytes).map_err(|error| error.to_string())?;
    }
    let cursor = writer.finish().map_err(|error| error.to_string())?;
    Ok(cursor.into_inner())
}

fn document_xml(
    title: &str,
    body: &str,
    note: &Path,
    root: Option<&Path>,
    media: &mut Vec<Media>,
    links: &mut Vec<Link>,
    next: &mut usize,
    figure: &mut usize,
) -> String {
    let mut xml = String::from(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"><w:body>"#);
    xml.push_str(&paragraph_runs("Heading1", &text_run(title)));
    let lines: Vec<&str> = body.lines().collect();
    let mut code = false;
    let mut index = 0;
    while index < lines.len() {
        let trimmed = lines[index].trim_end();
        if trimmed.starts_with("```") {
            code = !code;
            index += 1;
            continue;
        }
        if code {
            xml.push_str(&paragraph_runs("Code", &text_run(trimmed)));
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
        let runs = inline_xml(&text, note, root, media, links, next, figure);
        xml.push_str(&paragraph_runs(style, &runs));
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
            xml.push_str("<w:tc><w:p><w:r><w:t xml:space=\"preserve\">");
            xml.push_str(&xml_escape(cell));
            xml.push_str("</w:t></w:r></w:p></w:tc>");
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

fn inline_xml(
    text: &str,
    note: &Path,
    root: Option<&Path>,
    media: &mut Vec<Media>,
    links: &mut Vec<Link>,
    next: &mut usize,
    figure: &mut usize,
) -> String {
    let mut out = String::new();
    let mut cursor = 0;
    loop {
        let image = text[cursor..].find("![").map(|offset| cursor + offset);
        let link = link_open(text, cursor);
        let open = match (image, link) {
            (Some(image), Some(link)) => image.min(link),
            (Some(image), None) => image,
            (None, Some(link)) => link,
            (None, None) => break,
        };
        if image == Some(open) {
            if let Some((alt, source, end)) = image_at(text, open) {
                out.push_str(&text_run(&text[cursor..open]));
                if let Some((data, name, cx, cy)) = image_media(note, root, source, *next) {
                    let id = *next;
                    *next += 1;
                    media.push(Media {
                        id,
                        name: name.clone(),
                        bytes: data,
                    });
                    out.push_str(&image_xml(id, &name, cx, cy));
                    if let Some(caption) = crate::ui::editor::media_parse(&format!(
                        "![{alt}]({source})"
                    ))
                    .caption
                    {
                        *figure += 1;
                        let number = figure.to_string();
                        let label = crate::i18n::t_with(
                            "editor.figureCaption",
                            &[("number", &number), ("caption", &caption)],
                        );
                        out.push_str("<w:r><w:br/></w:r>");
                        out.push_str(&text_run(&label));
                    }
                } else {
                    out.push_str(&text_run(alt));
                }
                cursor = end;
                continue;
            }
        } else if let Some((label, url, end)) = link_at(text, open) {
            out.push_str(&text_run(&text[cursor..open]));
            let id = *next;
            *next += 1;
            links.push(Link {
                id,
                url: url.to_owned(),
            });
            out.push_str(&format!(
                "<w:hyperlink r:id=\"rId{id}\"><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:hyperlink>",
                xml_escape(label)
            ));
            cursor = end;
            continue;
        }
        cursor = open + 1;
    }
    out.push_str(&text_run(&text[cursor..]));
    out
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

fn html_figures(body: &str) -> String {
    let mut out = String::new();
    let mut figure = 0;
    for line in body.lines() {
        let trimmed = line.trim();
        let image = (trimmed.starts_with("![") && trimmed.ends_with(')'))
            || (trimmed.starts_with("![[") && trimmed.ends_with("]]"));
        if image {
            let parsed = crate::ui::editor::media_parse(trimmed);
            if let Some(caption) = parsed.caption.as_deref().filter(|caption| !caption.trim().is_empty()) {
                figure += 1;
                let number = figure.to_string();
                let label = crate::i18n::t_with(
                    "editor.figureCaption",
                    &[("number", &number), ("caption", caption)],
                );
                let width = parsed
                    .params
                    .width
                    .map(|width| format!(" width=\"{width:.0}\""))
                    .unwrap_or_default();
                out.push_str(&format!(
                    "<figure><img src=\"{}\" alt=\"{}\"{width}><figcaption>{}</figcaption></figure>\n",
                    xml_escape(&parsed.src),
                    xml_escape(caption),
                    xml_escape(&label)
                ));
                continue;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

fn embed_images(html: &str, note: &Path, root: Option<&Path>) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("src=\"") {
        let after = start + 5;
        let Some(end) = rest[after..].find('"').map(|end| after + end) else {
            break;
        };
        let source = &rest[after..end];
        out.push_str(&rest[..after]);
        if let Some(uri) = resolve_image(note, root, source).and_then(|path| data_uri(&path)) {
            out.push_str(&uri);
        } else {
            out.push_str(source);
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
    {
        return None;
    }
    let path = Path::new(source);
    if path.is_absolute() {
        return path.is_file().then(|| path.to_path_buf());
    }
    let mut candidates = Vec::new();
    if let Some(parent) = note.parent() {
        candidates.push(parent.join(path));
        candidates.push(parent.join("attachments").join(path));
    }
    if let Some(root) = root {
        candidates.push(root.join(path));
        candidates.push(root.join("attachments").join(path));
    }
    candidates.into_iter().find(|path| path.is_file())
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

fn render_html(
    title: &str,
    body: &str,
    bg: &str,
    fg: &str,
    link: &str,
    border: &str,
) -> Result<Vec<u8>, String> {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_FOOTNOTES);
    let mut content = String::new();
    html::push_html(&mut content, Parser::new_ext(body, options));
    let title = escape(title);
    let page = format!(
        "<!doctype html>\n<html><head><meta charset=\"utf-8\"><title>{title}</title><style>\n\
body{{background:{bg};color:{fg};font-family:system-ui,-apple-system,'Segoe UI',sans-serif;line-height:1.65;max-width:820px;margin:48px auto;padding:0 24px}}\n\
a{{color:{link}}}pre,code{{background:{border};border-radius:6px}}pre{{padding:14px;overflow:auto}}code{{padding:2px 4px}}table{{border-collapse:collapse;width:100%}}th,td{{border:1px solid {border};padding:6px 10px;text-align:left}}blockquote{{border-left:3px solid {border};margin:0;padding-left:16px;color:{fg};opacity:.85}}figure{{margin:24px 0;text-align:center}}figcaption{{margin-top:8px;font-size:.9em;opacity:.7}}\n\
</style></head><body><article>{content}</article></body></html>\n"
    );
    Ok(page.into_bytes())
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn css(color: masonry::peniko::Color) -> String {
    let [r, g, b, _] = color.to_rgba8().to_u8_array();
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn paper(title: &str, body: crop::Rope, smart: Smart, embeds: Option<Loading>) -> Result<Vec<u8>, String> {
    let width = crate::pdf::content_width().floor();
    let resolver = embeds.as_ref().map(|(e, _)| Arc::new(e.clone()) as Arc<dyn Resolver>);
    let heading = NewWidget::new(TextEditor::single_line(title).styled(style::editor_title)).with_class(style::EDITOR_TEXT);
    let text = NewWidget::new(TextEditor::entire(body).printed().styled(style::editor_text).markdown().with_resolver(resolver).with_smart(smart)).with_class(style::EDITOR_TEXT);
    let id = text.id();
    let column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(heading).with_fixed_spacer(masonry::layout::Length::px(size::SPACE_16)).with_fixed(text);
    let options = RenderRootOptions {
        default_properties: Arc::new(theme::default_properties()),
        use_system_fonts: true,
        size_policy: WindowSizePolicy::User,
        size: PhysicalSize::new(width as u32, crate::pdf::page_height() as u32),
        scale_factor: 1.0,
        test_font: None,
    };
    let mut root = RenderRoot::new(NewWidget::new(column).with_class(style::EDITOR).erased(), |_| {}, options);
    theme::register_fonts(&mut root);
    let _ = root.redraw();
    if let Some((embeds, changes)) = &embeds {
        let until = Instant::now() + LOADING;
        while let Some(left) = until.checked_duration_since(Instant::now()) {
            if embeds.take_changed() {
                root.edit_widget(id, |mut w| TextEditor::refresh_embeds(&mut w.downcast()));
                let _ = root.redraw();
            } else if !embeds.busy() || changes.recv_timeout(left).is_err() {
                break;
            }
        }
    }
    let frame = |root: &RenderRoot| root.get_widget(id).map(|w| w.ctx().bounding_box());
    let height = frame(&root).map_or(0.0, |b| b.y1).ceil();
    root.handle_window_event(WindowEvent::Resize(PhysicalSize::new(width as u32, height as u32 + 1)));
    let _ = root.redraw();
    root.edit_widget(id, |mut w| w.ctx.request_paint_only());
    let (layers, _) = root.redraw();
    let top = frame(&root).map_or(0.0, |b| b.y0);
    let breaks: Vec<f64> = root.get_widget(id).and_then(|w| w.downcast::<TextEditor>().map(|e| e.inner().breaks())).unwrap_or_default().into_iter().map(|b| top + b).collect();
    crate::pdf::write(&layers, &crate::pdf::pages(&breaks, height), theme::current().editor_bg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docx_export_embeds_local_images() {
        use std::io::Read;

        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("pic.png"), b"png-bytes").unwrap();
        let note = directory.path().join("note.md");
        let bytes = render_docx(
            "Title",
            "Before\n\n![pic](pic.png)\n\nAfter\n",
            &note,
            Some(directory.path()),
        )
        .unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        assert!(archive.by_name("word/media/image2.png").is_ok());
        let mut document = String::new();
        archive
            .by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut document)
            .unwrap();
        assert!(document.contains("<w:drawing>"));
        assert!(document.contains("r:embed=\"rId2\""));
        assert!(document.contains("<w:br/>"));
        assert!(document.contains("pic"));
    }

    #[test]
    fn html_captions_are_numbered_without_touching_the_source() {
        let body = "![First](a.png)\n\n![300](b.png)\n\n![Second|200](c.png)\n";
        let html = html_figures(body);
        assert_eq!(html.matches("<figure>").count(), 2);
        assert!(html.contains("First"));
        assert!(html.contains("Second"));
        assert!(!html.contains("Figure 1. 300"));
    }

    #[test]
    fn html_export_embeds_local_images() {
        let directory = tempfile::tempdir().unwrap();
        let note = directory.path().join("note.md");
        std::fs::write(directory.path().join("pic.png"), b"123").unwrap();
        let html = embed_images(
            "<p><img src=\"pic.png\" alt=\"pic\"></p>",
            &note,
            Some(directory.path()),
        );
        assert!(html.contains("src=\"data:image/png;base64,MTIz\""));
    }

    #[test]
    fn docx_export_is_a_zip_with_word_document() {
        use std::io::Read;

        let bytes = render_docx(
            "Title",
            "# Heading\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\nBody & more [site](https://example.com)\n",
            Path::new("note.md"),
            None,
        )
        .unwrap();
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut document = String::new();
        archive
            .by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut document)
            .unwrap();
        assert!(document.contains("Title"));
        assert!(document.contains("Heading"));
        assert!(document.contains("Body &amp; more"));
        assert!(document.contains("Heading1"));
        assert!(document.contains("<w:tbl>"));
        assert!(document.contains("<w:t xml:space=\"preserve\">b</w:t>"));
        assert!(document.contains("<w:hyperlink r:id=\"rId2\">"));
        let mut rels = String::new();
        archive
            .by_name("word/_rels/document.xml.rels")
            .unwrap()
            .read_to_string(&mut rels)
            .unwrap();
        assert!(rels.contains("https://example.com"));
        assert!(rels.contains("TargetMode=\"External\""));
    }

    #[test]
    fn html_export_contains_markdown_tables_and_links() {
        let html = render_html(
            "A & B",
            "# Title\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n[link](https://example.com)\n",
            "#ffffff",
            "#111111",
            "#0055aa",
            "#dddddd",
        )
        .unwrap();
        let text = String::from_utf8(html).unwrap();
        assert!(text.contains("<title>A &amp; B</title>"));
        assert!(text.contains("<table>"));
        assert!(text.contains("<a href=\"https://example.com\">link</a>"));
        assert!(text.contains("background:#ffffff"));
    }
}
