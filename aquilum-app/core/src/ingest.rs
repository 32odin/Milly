//! OCR and local transcription note builders (E9).
//!
//! OCR uses an optional, user-supplied glyph-template model pack stored in
//! device-local app data; no model is bundled and no network is used. Local
//! transcription uses the existing dictation models through
//! [`crate::speech::transcribe_wav`]. Source files are never modified.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::state_file;

pub const OCR_MODEL_FILE: &str = "model.json";

pub fn ocr_root(data_dir: &Path) -> PathBuf {
    data_dir.join("ocr")
}

pub fn ocr_model_path(data_dir: &Path) -> PathBuf {
    ocr_root(data_dir).join(OCR_MODEL_FILE)
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OcrModelInfo {
    pub name: String,
    pub width: usize,
    pub height: usize,
    pub glyphs: usize,
    pub bytes: u64,
}

#[derive(Clone, Debug)]
pub struct OcrModel {
    pub name: String,
    pub width: usize,
    pub height: usize,
    glyphs: BTreeMap<char, Vec<bool>>,
}

#[derive(Deserialize)]
struct RawOcrModel {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    width: Option<usize>,
    #[serde(default)]
    height: Option<usize>,
    glyphs: BTreeMap<String, Vec<String>>,
}

impl OcrModel {
    pub fn from_text(text: &str) -> Result<OcrModel, String> {
        let raw: RawOcrModel =
            serde_json::from_str(text).map_err(|error| format!("invalid OCR model: {error}"))?;
        if raw.glyphs.is_empty() {
            return Err("OCR model has no glyph templates".into());
        }
        let mut glyphs = BTreeMap::new();
        let mut dimensions: Option<(usize, usize)> = None;
        for (key, rows) in raw.glyphs {
            let mut chars = key.chars();
            let Some(glyph) = chars.next() else {
                return Err("OCR glyph key is empty".into());
            };
            if chars.next().is_some() {
                return Err(format!("OCR glyph key `{key}` must be one character"));
            }
            if rows.is_empty() {
                return Err(format!("OCR glyph `{key}` has no rows"));
            }
            let height = rows.len();
            let width = rows[0].chars().count();
            if width == 0 || width > 64 || height > 64 {
                return Err(format!("OCR glyph `{key}` is empty or too large"));
            }
            if let Some((expected_width, expected_height)) = dimensions {
                if (width, height) != (expected_width, expected_height) {
                    return Err("all OCR glyphs must have the same dimensions".into());
                }
            } else {
                dimensions = Some((width, height));
            }
            let mut bits = Vec::with_capacity(width * height);
            for row in &rows {
                if row.chars().count() != width {
                    return Err(format!("OCR glyph `{key}` rows have different widths"));
                }
                for ch in row.chars() {
                    match ch {
                        '1' | '#' | 'X' | 'x' => bits.push(true),
                        '0' | '.' | ' ' => bits.push(false),
                        _ => {
                            return Err(format!(
                                "OCR glyph `{key}` contains an invalid pixel `{ch}`"
                            ))
                        }
                    }
                }
            }
            glyphs.insert(glyph, bits);
        }
        let (width, height) = dimensions.expect("glyphs are not empty");
        if raw.width.is_some_and(|value| value != width)
            || raw.height.is_some_and(|value| value != height)
        {
            return Err("OCR model width/height does not match its glyph templates".into());
        }
        Ok(OcrModel {
            name: raw.name.unwrap_or_else(|| "local-ocr".into()),
            width,
            height,
            glyphs,
        })
    }

    pub fn load(path: &Path) -> Result<OcrModel, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        OcrModel::from_text(&text)
    }

    pub fn glyph_count(&self) -> usize {
        self.glyphs.len()
    }
}

pub fn ocr_info(model: &OcrModel, data_dir: &Path) -> OcrModelInfo {
    OcrModelInfo {
        name: model.name.clone(),
        width: model.width,
        height: model.height,
        glyphs: model.glyph_count(),
        bytes: std::fs::metadata(ocr_model_path(data_dir))
            .map(|meta| meta.len())
            .unwrap_or(0),
    }
}

pub fn load_ocr_model(data_dir: &Path) -> Result<Option<OcrModel>, String> {
    let path = ocr_model_path(data_dir);
    if !path.is_file() {
        return Ok(None);
    }
    OcrModel::load(&path).map(Some)
}

pub fn install_ocr_model(data_dir: &Path, source: &Path) -> Result<OcrModelInfo, String> {
    let text = std::fs::read_to_string(source)
        .map_err(|error| format!("{}: {error}", source.display()))?;
    let model = OcrModel::from_text(&text)?;
    let dir = ocr_root(data_dir);
    std::fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let path = ocr_model_path(data_dir);
    crate::files::document::write_content_atomic(&path, &text, None)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(ocr_info(&model, data_dir))
}

pub fn remove_ocr_model(data_dir: &Path) -> Result<bool, String> {
    let removed = state_file::remove_optional(&ocr_model_path(data_dir))?;
    if removed {
        let _ = std::fs::remove_dir(ocr_root(data_dir));
    }
    Ok(removed)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bitmap {
    pub width: usize,
    pub height: usize,
    /// Grayscale pixels, row-major; 0 is black/ink and 255 is white.
    pub pixels: Vec<u8>,
}

impl Bitmap {
    pub fn new(width: usize, height: usize, pixels: Vec<u8>) -> Result<Bitmap, String> {
        if width == 0 || height == 0 || width > 8192 || height > 8192 {
            return Err("bitmap dimensions must be in 1..=8192".into());
        }
        if pixels.len() != width * height {
            return Err("bitmap pixel count does not match its dimensions".into());
        }
        Ok(Bitmap {
            width,
            height,
            pixels,
        })
    }

    /// Parse ASCII/binary PBM or PGM (`P1`, `P2`, `P4`, `P5`).
    pub fn from_pnm(bytes: &[u8]) -> Result<Bitmap, String> {
        let mut reader = PnmReader { bytes, at: 0 };
        let magic = reader.token().ok_or("empty PNM image")?;
        let width: usize = reader
            .token()
            .ok_or("PNM width is missing")?
            .parse()
            .map_err(|_| "invalid PNM width")?;
        let height: usize = reader
            .token()
            .ok_or("PNM height is missing")?
            .parse()
            .map_err(|_| "invalid PNM height")?;
        if width == 0 || height == 0 || width > 8192 || height > 8192 {
            return Err("PNM dimensions must be in 1..=8192".into());
        }
        let count = width.checked_mul(height).ok_or("PNM image is too large")?;
        match magic.as_str() {
            "P1" => {
                let mut pixels = Vec::with_capacity(count);
                while pixels.len() < count {
                    let Some(&byte) = reader.bytes.get(reader.at) else {
                        return Err("PNM pixel data is truncated".into());
                    };
                    reader.at += 1;
                    match byte {
                        b'0' => pixels.push(255),
                        b'1' => pixels.push(0),
                        b'#' => {
                            while reader.at < reader.bytes.len() && reader.bytes[reader.at] != b'\n'
                            {
                                reader.at += 1;
                            }
                        }
                        byte if byte.is_ascii_whitespace() => {}
                        _ => return Err("invalid PNM pixel".into()),
                    }
                }
                Bitmap::new(width, height, pixels)
            }
            "P2" => {
                let max = reader
                    .token()
                    .ok_or("PNM max value is missing")?
                    .parse::<u32>()
                    .map_err(|_| "invalid PNM max value")?;
                if max == 0 {
                    return Err("PNM max value must be positive".into());
                }
                let mut pixels = Vec::with_capacity(count);
                for _ in 0..count {
                    let raw: u32 = reader
                        .token()
                        .ok_or("PNM pixel data is truncated")?
                        .parse()
                        .map_err(|_| "invalid PNM pixel")?;
                    if raw > max {
                        return Err("PNM pixel exceeds max value".into());
                    }
                    pixels.push(((raw * 255) / max) as u8);
                }
                Bitmap::new(width, height, pixels)
            }
            "P4" => {
                reader.skip_byte_whitespace();
                let row_bytes = width.div_ceil(8);
                let data = reader
                    .bytes
                    .get(reader.at..reader.at + row_bytes * height)
                    .ok_or("PNM bitmap data is truncated")?;
                let mut pixels = vec![255u8; count];
                for y in 0..height {
                    for x in 0..width {
                        let byte = data[y * row_bytes + x / 8];
                        if byte & (0x80 >> (x % 8)) != 0 {
                            pixels[y * width + x] = 0;
                        }
                    }
                }
                Bitmap::new(width, height, pixels)
            }
            "P5" => {
                let max: u32 = reader
                    .token()
                    .ok_or("PNM max value is missing")?
                    .parse()
                    .map_err(|_| "invalid PNM max value")?;
                if max == 0 || max > 255 {
                    return Err("P5 max value must be in 1..=255".into());
                }
                reader.skip_byte_whitespace();
                let data = reader
                    .bytes
                    .get(reader.at..reader.at + count)
                    .ok_or("PNM grayscale data is truncated")?;
                let pixels = data
                    .iter()
                    .map(|value| ((u32::from(*value) * 255) / max) as u8)
                    .collect();
                Bitmap::new(width, height, pixels)
            }
            other => Err(format!("unsupported PNM format: {other}")),
        }
    }
}

struct PnmReader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl PnmReader<'_> {
    fn token(&mut self) -> Option<String> {
        loop {
            while self.at < self.bytes.len() && self.bytes[self.at].is_ascii_whitespace() {
                self.at += 1;
            }
            if self.bytes.get(self.at) != Some(&b'#') {
                break;
            }
            while self.at < self.bytes.len() && self.bytes[self.at] != b'\n' {
                self.at += 1;
            }
        }
        let start = self.at;
        while self.at < self.bytes.len()
            && !self.bytes[self.at].is_ascii_whitespace()
            && self.bytes[self.at] != b'#'
        {
            self.at += 1;
        }
        (self.at > start).then(|| String::from_utf8_lossy(&self.bytes[start..self.at]).into_owned())
    }

    fn skip_byte_whitespace(&mut self) {
        if self.at < self.bytes.len() && self.bytes[self.at].is_ascii_whitespace() {
            if self.bytes[self.at] == b'\r' && self.bytes.get(self.at + 1) == Some(&b'\n') {
                self.at += 1;
            }
            self.at += 1;
        }
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OcrResult {
    pub text: String,
    pub confidence: f32,
    pub lines: usize,
}

/// Match segmented ink cells against a local glyph-template model.
pub fn recognize(model: &OcrModel, bitmap: &Bitmap) -> Result<OcrResult, String> {
    let ink = |x: usize, y: usize| bitmap.pixels[y * bitmap.width + x] < 160;
    let mut rows = vec![false; bitmap.height];
    for (y, row) in rows.iter_mut().enumerate() {
        *row = (0..bitmap.width).any(|x| ink(x, y));
    }
    let mut bands = Vec::new();
    let mut y = 0;
    while y < bitmap.height {
        while y < bitmap.height && !rows[y] {
            y += 1;
        }
        let start = y;
        while y < bitmap.height && rows[y] {
            y += 1;
        }
        if start < y {
            bands.push((start, y));
        }
    }
    if bands.is_empty() {
        return Err("image has no ink to recognise".into());
    }
    let space_gap = model.width.div_ceil(2).max(2);
    let mut lines = Vec::new();
    let mut total_score = 0.0_f64;
    let mut glyph_count = 0usize;
    for (y0, y1) in bands {
        let mut columns = vec![false; bitmap.width];
        for (x, column) in columns.iter_mut().enumerate() {
            *column = (y0..y1).any(|y| ink(x, y));
        }
        let mut cells = Vec::new();
        let mut x = 0;
        while x < bitmap.width {
            while x < bitmap.width && !columns[x] {
                x += 1;
            }
            let start = x;
            while x < bitmap.width && columns[x] {
                x += 1;
            }
            if start < x {
                cells.push((start, x));
            }
        }
        let mut line = String::new();
        let mut previous: Option<usize> = None;
        for (x0, x1) in cells {
            if previous.is_some_and(|previous_end| x0.saturating_sub(previous_end) >= space_gap) {
                line.push(' ');
            }
            let cell_width = x1 - x0;
            let cell_height = y1 - y0;
            let mut best: Option<(char, f64)> = None;
            for (&glyph, template) in &model.glyphs {
                let mut matches = 0usize;
                for ty in 0..model.height {
                    let sy = y0 + ty * cell_height / model.height;
                    for tx in 0..model.width {
                        let sx = x0 + tx * cell_width / model.width;
                        if ink(sx, sy) == template[ty * model.width + tx] {
                            matches += 1;
                        }
                    }
                }
                let score = matches as f64 / (model.width * model.height) as f64;
                if best.is_none_or(|(_, current)| score > current) {
                    best = Some((glyph, score));
                }
            }
            if let Some((glyph, score)) = best {
                line.push(if score >= 0.55 { glyph } else { '?' });
                total_score += score;
                glyph_count += 1;
            }
            previous = Some(x1);
        }
        let line = line.trim_end().to_owned();
        if !line.is_empty() {
            lines.push(line);
        }
    }
    Ok(OcrResult {
        text: lines.join("\n"),
        confidence: if glyph_count == 0 {
            0.0
        } else {
            (total_score / glyph_count as f64) as f32
        },
        lines: lines.len(),
    })
}

/// OCR an image with the optional model pack, returning an explicit hint when
/// the model is missing.
pub fn ocr_bitmap(data_dir: &Path, bitmap: &Bitmap) -> Result<OcrResult, String> {
    let Some(model) = load_ocr_model(data_dir)? else {
        return Err(format!(
            "OCR model is not installed; put a glyph template model at {} or run `milly-cli ingest ocr-model install <file>`",
            ocr_model_path(data_dir).display()
        ));
    };
    recognize(&model, bitmap)
}

fn yaml_string(value: &str) -> String {
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', " ")
    )
}

fn title_of(source: &str, title: Option<&str>, fallback: &str) -> String {
    if let Some(title) = title.map(str::trim).filter(|title| !title.is_empty()) {
        return title.to_owned();
    }
    Path::new(source)
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| fallback.to_owned())
}

pub fn format_timestamp(seconds: u64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, (seconds % 3600) / 60, seconds % 60);
    if hours > 0 {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

/// Build a Markdown note from OCR text with a link back to the scanned page.
/// The source file is referenced only; it is never edited.
pub fn ocr_note(source: &str, page: u32, text: &str, title: Option<&str>) -> String {
    let page = page.max(1);
    let title = title_of(source, title, "Scanned page");
    let body = text.trim();
    format!(
        "---\ntitle: {}\nsource: {}\nocr: true\npage: {}\n---\n\n# {}\n\n[p. {}](<{}#page={}>)\n\n{}\n",
        yaml_string(&title),
        yaml_string(source),
        page,
        title.replace('\n', " "),
        page,
        source,
        page,
        body
    )
}

/// Build a Markdown transcription note with a source/timecode link. Audio is
/// referenced only; the source file is never edited.
pub fn transcript_note(source: &str, text: &str, duration_ms: u64, title: Option<&str>) -> String {
    let title = title_of(source, title, "Audio transcript");
    let body = text.trim();
    format!(
        "---\ntitle: {}\nsource: {}\ntranscribed: true\nduration_ms: {}\n---\n\n# {}\n\n[{}](<{}#t=0>) {}\n",
        yaml_string(&title),
        yaml_string(source),
        duration_ms,
        title.replace('\n', " "),
        format_timestamp(0),
        source,
        body
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODEL: &str = r#"{
        "name": "fixture",
        "glyphs": {
            "H": ["101", "101", "111", "101", "101"],
            "I": ["111", "010", "010", "010", "111"],
            "A": ["010", "101", "111", "101", "101"]
        }
    }"#;

    fn rendered(text: &str, model: &OcrModel) -> Bitmap {
        let mut columns: Vec<Vec<bool>> = Vec::new();
        for ch in text.chars() {
            if ch == ' ' {
                for _ in 0..model.width {
                    columns.push(vec![false; model.height]);
                }
                continue;
            }
            if !columns.is_empty() {
                columns.push(vec![false; model.height]);
            }
            if let Some(glyph) = model.glyphs.get(&ch) {
                for x in 0..model.width {
                    let mut column = vec![false; model.height];
                    for y in 0..model.height {
                        column[y] = glyph[y * model.width + x];
                    }
                    columns.push(column);
                }
            }
        }
        let width = columns.len();
        let mut pixels = vec![255u8; width * model.height];
        for (x, column) in columns.iter().enumerate() {
            for (y, ink) in column.iter().enumerate() {
                if *ink {
                    pixels[y * width + x] = 0;
                }
            }
        }
        Bitmap::new(width, model.height, pixels).unwrap()
    }

    #[test]
    fn ocr_model_validates_templates_and_recognizes_rendered_glyphs() {
        let model = OcrModel::from_text(MODEL).unwrap();
        assert_eq!((model.width, model.height), (3, 5));
        let bitmap = rendered("HI A", &model);
        let result = recognize(&model, &bitmap).unwrap();
        assert_eq!(result.text, "HI A");
        assert!(result.confidence > 0.95, "{}", result.confidence);
        assert_eq!(result.lines, 1);
        assert!(OcrModel::from_text(r#"{"glyphs":{"A":["10","1"]}}"#).is_err());
        assert!(OcrModel::from_text(r#"{"glyphs":{}}"#).is_err());
        assert!(OcrModel::from_text(r#"{"glyphs":{"AB":["1"]}}"#).is_err());
        let blank = Bitmap::new(4, 4, vec![255; 16]).unwrap();
        assert!(recognize(&model, &blank).is_err());
    }

    #[test]
    fn pnm_formats_decode_and_models_install_remove_with_hints() {
        let ascii = Bitmap::from_pnm(b"P2\n# comment\n3 2\n255\n255 0 255\n0 255 0\n").unwrap();
        assert_eq!((ascii.width, ascii.height), (3, 2));
        assert_eq!(ascii.pixels, [255, 0, 255, 0, 255, 0]);
        let binary = Bitmap::from_pnm(b"P5\n2 1\n255\n\x00\xff").unwrap();
        assert_eq!(binary.pixels, [0, 255]);
        let packed = Bitmap::from_pnm(b"P4\n8 1\n\x80").unwrap();
        assert_eq!(packed.pixels, [0, 255, 255, 255, 255, 255, 255, 255]);
        assert!(Bitmap::from_pnm(b"P7\n").is_err());
        let data = tempfile::tempdir().unwrap();
        let error = ocr_bitmap(data.path(), &binary).unwrap_err();
        assert!(error.contains("OCR model is not installed"), "{error}");
        let source = data.path().join("model.json");
        std::fs::write(&source, MODEL).unwrap();
        let info = install_ocr_model(data.path(), &source).unwrap();
        assert_eq!(info.glyphs, 3);
        assert!(load_ocr_model(data.path()).unwrap().is_some());
        assert!(remove_ocr_model(data.path()).unwrap());
        assert!(!remove_ocr_model(data.path()).unwrap());
    }

    #[test]
    fn notes_reference_the_source_page_and_timecode_without_editing_it() {
        let source = "Files/Scan 1.pdf";
        let note = ocr_note(source, 2, "Hello\nworld", Some("Scan"));
        assert!(note.contains("title: \"Scan\""), "{note}");
        assert!(note.contains("ocr: true\npage: 2"), "{note}");
        assert!(note.contains("[p. 2](<Files/Scan 1.pdf#page=2>)"), "{note}");
        assert!(note.ends_with("Hello\nworld\n"), "{note}");
        let audio = "Files/Record 1.wav";
        let note = transcript_note(audio, "spoken words", 65_000, None);
        assert!(note.contains("title: \"Record 1\""), "{note}");
        assert!(
            note.contains("transcribed: true\nduration_ms: 65000"),
            "{note}"
        );
        assert!(
            note.contains("[00:00](<Files/Record 1.wav#t=0>) spoken words"),
            "{note}"
        );
        assert_eq!(format_timestamp(65), "01:05");
        assert_eq!(format_timestamp(3_661), "01:01:01");
    }
}
