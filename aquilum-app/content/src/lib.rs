//! Shared Markdown content primitives.
//!
//! The editor and exporters must agree on how an image line is parsed: alt/label
//! text is the caption, while size/alignment/crop tokens stay parameters.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImageSpec {
    pub src: String,
    pub wiki: bool,
    pub caption: Option<String>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub align: Align,
    pub crop: Option<[f64; 4]>,
    pub title: String,
}

impl Default for ImageSpec {
    fn default() -> Self {
        ImageSpec {
            src: String::new(),
            wiki: false,
            caption: None,
            width: None,
            height: None,
            align: Align::Center,
            crop: None,
            title: String::new(),
        }
    }
}

impl ImageSpec {
    pub fn resize(&mut self, width: f64) {
        self.height = self.height.zip(self.width).map(|(height, old)| height * width / old);
        self.width = Some(width);
    }
}

/// Parse standard `![...](...)`, wiki `![[...]]` or `<img>`.
pub fn parse_image(line: &str) -> ImageSpec {
    let line = line.trim();
    let wiki = line.starts_with("![[");
    let (src, parts, title, html_caption) = if is_html_image(line) {
        let size = [attribute(line, "width"), attribute(line, "height")]
            .map(|value| value.unwrap_or_default().trim_end_matches("px"));
        let parts = if size[0].is_empty() {
            Vec::new()
        } else {
            vec![if size[1].is_empty() {
                size[0].to_owned()
            } else {
                size.join("x")
            }]
        };
        (
            attribute(line, "src").unwrap_or_default().to_owned(),
            parts,
            attribute(line, "title").unwrap_or_default(),
            attribute(line, "alt")
                .filter(|alt| !alt.trim().is_empty())
                .map(str::to_owned),
        )
    } else if let Some(inner) = line.strip_prefix("![[").and_then(|line| line.strip_suffix("]]")) {
        let (target, label) = split_label(inner);
        (
            target.to_owned(),
            label.map_or_else(Vec::new, |label| label.split('|').map(str::to_owned).collect()),
            "",
            None,
        )
    } else {
        let close = line.find("](").unwrap_or(line.len());
        let alt = &line[2.min(line.len())..close.min(line.len())];
        let body = line[(close + 2).min(line.len())..].trim_end_matches(')').trim();
        let (url, title) = match body.strip_prefix('<') {
            Some(rest) => rest.split_once('>').unwrap_or((rest, "")),
            None => body.split_once(char::is_whitespace).unwrap_or((body, "")),
        };
        (
            url.to_owned(),
            alt.split('|').map(str::to_owned).collect(),
            title.trim(),
            None,
        )
    };
    let (width, height, align, crop, parsed_caption) = parse_parts(parts);
    ImageSpec {
        src,
        wiki,
        caption: html_caption.or(parsed_caption),
        width,
        height,
        align,
        crop,
        title: title.to_owned(),
    }
}

pub fn format_image(spec: &ImageSpec) -> String {
    let mut params = Vec::new();
    match (spec.width, spec.height) {
        (Some(width), Some(height)) => params.push(format!(
            "{}x{}",
            width.round() as i64,
            height.round() as i64
        )),
        (Some(width), None) => params.push(format!("{}", width.round() as i64)),
        _ => {}
    }
    match spec.align {
        Align::Start => params.push("left".into()),
        Align::End => params.push("right".into()),
        Align::Center => {}
    }
    if let Some([left, top, right, bottom]) = spec.crop.filter(|crop| *crop != [0.0, 0.0, 100.0, 100.0]) {
        params.push(format!(
            "crop={},{},{},{}",
            number(left),
            number(top),
            number(right),
            number(bottom)
        ));
    }
    if spec.wiki {
        let mut parts = vec![spec.src.clone()];
        parts.extend(params);
        if let Some(caption) = &spec.caption {
            parts.push(caption.clone());
        }
        format!("![[{}]]", parts.join("|"))
    } else {
        let src = if spec.src.chars().any(char::is_whitespace) {
            format!("<{}>", spec.src)
        } else {
            spec.src.clone()
        };
        let title = if spec.title.is_empty() {
            String::new()
        } else {
            format!(" {}", spec.title)
        };
        let mut parts = Vec::new();
        if let Some(caption) = &spec.caption {
            parts.push(caption.clone());
        }
        parts.extend(params);
        format!("![{}]({src}{title})", parts.join("|"))
    }
}

/// Per-document figure counter. Numbers are never stored in the source.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Figures {
    next: usize,
}

impl Figures {
    pub fn new() -> Self {
        Figures::default()
    }

    pub fn next_number(&mut self) -> usize {
        self.next += 1;
        self.next
    }

    pub fn count(&self) -> usize {
        self.next
    }
}

type ParsedParts = (Option<f64>, Option<f64>, Align, Option<[f64; 4]>, Option<String>);

fn parse_parts(parts: Vec<String>) -> ParsedParts {
    let mut width = None;
    let mut height = None;
    let mut align = Align::Center;
    let mut crop = None;
    let mut caption = Vec::new();
    let size = |part: &str| {
        part.parse::<f64>()
            .ok()
            .filter(|value| *value > 0.0 && part.bytes().all(|byte| byte.is_ascii_digit()))
    };
    for part in parts {
        match part.trim() {
            "left" => align = Align::Start,
            "right" => align = Align::End,
            "center" => align = Align::Center,
            part => {
                if let Some(value) = part.strip_prefix("crop=") {
                    let values: Vec<f64> = value
                        .split(',')
                        .filter_map(|number| number.trim().parse::<f64>().ok())
                        .map(|number| (number.clamp(0.0, 100.0) * 10.0).round() / 10.0)
                        .collect();
                    if let [left, top, right, bottom] = values[..]
                        && right > left
                        && bottom > top
                    {
                        crop = Some([left, top, right, bottom]);
                    }
                } else if let Some(value) = size(part) {
                    width = Some(value);
                } else if let Some((w, h)) = part
                    .split_once('x')
                    .and_then(|(w, h)| size(w).zip(size(h)))
                {
                    (width, height) = (Some(w), Some(h));
                } else if !part.trim().is_empty() {
                    caption.push(part.trim().to_owned());
                }
            }
        }
    }
    (width, height, align, crop, (!caption.is_empty()).then(|| caption.join(" | ")))
}

fn split_label(inner: &str) -> (&str, Option<&str>) {
    let (target, label) = match inner.split_once('|') {
        Some((target, label)) => (target, Some(label)),
        None => (inner, None),
    };
    let target = target.split_once('#').map_or(target, |(target, _)| target).trim();
    (target, label)
}

fn is_html_image(text: &str) -> bool {
    text.get(..4)
        .is_some_and(|start| start.eq_ignore_ascii_case("<img"))
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let at = tag
        .match_indices(name)
        .map(|(at, _)| at + name.len())
        .find(|&end| {
            let before = tag[..end - name.len()].chars().next_back();
            before.is_some_and(char::is_whitespace) && tag[end..].trim_start().starts_with('=')
        })?;
    let value = tag[at..].trim_start()[1..].trim_start();
    match value.chars().next()? {
        quote @ ('"' | '\'') => value[1..].split(quote).next(),
        _ => value
            .split(|c: char| c.is_whitespace() || c == '>' || c == '/')
            .next(),
    }
}

fn number(value: f64) -> String {
    let value = (value * 10.0).round() / 10.0;
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captions_and_parameters_round_trip() {
        for line in [
            "![Схема|300|right](a.png)",
            "![300|left](a.png)",
            "![[a.png|300|left|Подпись]]",
        ] {
            let spec = parse_image(line);
            assert_eq!(format_image(&spec), line);
        }
        let spec = parse_image("![Схема|300|right](a.png)");
        assert_eq!(spec.caption.as_deref(), Some("Схема"));
        assert_eq!((spec.width, spec.align), (Some(300.0), Align::End));
    }

    #[test]
    fn html_alt_is_a_caption_and_width_is_kept() {
        let spec = parse_image(
            r#"<img alt="Схема" src="Files/a b.png" width="150px" height="80" />"#,
        );
        assert_eq!(spec.src, "Files/a b.png");
        assert_eq!(spec.caption.as_deref(), Some("Схема"));
        assert_eq!((spec.width, spec.height), (Some(150.0), Some(80.0)));
    }

    #[test]
    fn figures_count_without_touching_the_source() {
        let mut figures = Figures::new();
        assert_eq!(figures.next_number(), 1);
        assert_eq!(figures.next_number(), 2);
        assert_eq!(figures.count(), 2);
    }
}
