//! Block diagram parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{
    BlockArrow, BlockDiagram, BlockEdge, BlockItem, Direction, FamilyModel, Scene, Shape,
    SourceMap, color_hue,
};

#[derive(Default, Clone, Copy)]
struct BlockStyle {
    hue: Option<usize>,
    stroke_hue: Option<usize>,
}

struct GridParser {
    lines: Vec<(usize, String)>,
    index: usize,
    edges: Vec<BlockEdge>,
    edge_lines: Vec<usize>,
    node_lines: BTreeMap<String, usize>,
    group_lines: BTreeMap<String, usize>,
    class_defs: BTreeMap<String, BlockStyle>,
    class_assignments: Vec<(Vec<String>, Vec<String>)>,
    direct_styles: BTreeMap<String, BlockStyle>,
}

impl GridParser {
    fn parse_grid(&mut self) -> (Option<usize>, Vec<BlockItem>) {
        let mut columns = None;
        let mut items = Vec::new();
        while self.index < self.lines.len() {
            let (line_no, raw_line) = &self.lines[self.index];
            let line_no = *line_no;
            let line = raw_line.trim().to_owned();
            self.index += 1;
            if line.is_empty() {
                continue;
            }
            if line == "end" {
                break;
            }
            if let Some(rest) = line.strip_prefix("columns ") {
                columns = rest.trim().parse::<usize>().ok();
                continue;
            }
            if let Some(rest) = line.strip_prefix("classDef ") {
                let mut parts = rest.splitn(2, char::is_whitespace);
                let name = parts.next().unwrap_or_default().trim();
                let body = parts.next().unwrap_or_default().trim_end_matches(';');
                if !name.is_empty() {
                    self.class_defs.insert(name.to_owned(), parse_style(body));
                }
                continue;
            }
            if let Some(rest) = line.strip_prefix("class ") {
                let rest = rest.trim();
                if let Some((names, classes)) = rest.rsplit_once(char::is_whitespace) {
                    let ids: Vec<String> = names
                        .split(',')
                        .map(|id| unquote(id.trim()))
                        .filter(|id| !id.is_empty())
                        .collect();
                    let class_names: Vec<String> = classes
                        .split(|ch: char| ch == ',' || ch.is_whitespace())
                        .filter(|class| !class.is_empty())
                        .map(str::to_owned)
                        .collect();
                    if !ids.is_empty() && !class_names.is_empty() {
                        self.class_assignments.push((ids, class_names));
                    }
                }
                continue;
            }
            if let Some(rest) = line.strip_prefix("style ") {
                let rest = rest.trim();
                let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
                let id = unquote(&rest[..end]);
                if !id.is_empty() {
                    self.direct_styles
                        .insert(id, parse_style(rest[end..].trim()));
                }
                continue;
            }
            if line.starts_with("linkStyle ")
                || line.starts_with("direction ")
                || line.starts_with("click ")
            {
                continue;
            }
            if let Some(edge) = parse_link(&line) {
                self.edges.push(edge);
                self.edge_lines.push(line_no);
                continue;
            }
            let line_tokens = tokens(&line);
            let mut token_index = 0;
            while token_index < line_tokens.len() {
                let token = line_tokens[token_index];
                token_index += 1;
                if token == "end" {
                    return (columns, items);
                }
                if let Some((id, title, span)) = block_token(token) {
                    let remaining = &line_tokens[token_index..];
                    if !remaining.is_empty() {
                        self.lines
                            .insert(self.index, (line_no, remaining.join(" ")));
                    }
                    self.group_lines.insert(id.clone(), line_no);
                    let (inner_columns, children) = self.parse_grid();
                    items.push(BlockItem::Group {
                        id,
                        title,
                        columns: inner_columns,
                        span,
                        children,
                    });
                    break;
                }
                if let Some(item) = leaf(token) {
                    if let BlockItem::Leaf { id, .. } = &item {
                        self.node_lines.insert(id.clone(), line_no);
                    }
                    items.push(item);
                }
            }
        }
        (columns, items)
    }

    fn finish_styles(&self) -> (BTreeMap<String, usize>, BTreeMap<String, usize>) {
        let mut hues = BTreeMap::new();
        let mut strokes = BTreeMap::new();
        for (ids, classes) in &self.class_assignments {
            for id in ids {
                let mut style = BlockStyle::default();
                for class in classes {
                    if let Some(defined) = self.class_defs.get(class) {
                        if defined.hue.is_some() {
                            style.hue = defined.hue;
                        }
                        if defined.stroke_hue.is_some() {
                            style.stroke_hue = defined.stroke_hue;
                        }
                    }
                }
                if let Some(hue) = style.hue {
                    hues.insert(id.clone(), hue);
                }
                if let Some(hue) = style.stroke_hue {
                    strokes.insert(id.clone(), hue);
                }
            }
        }
        for (id, style) in &self.direct_styles {
            if let Some(hue) = style.hue {
                hues.insert(id.clone(), hue);
            }
            if let Some(hue) = style.stroke_hue {
                strokes.insert(id.clone(), hue);
            }
        }
        (hues, strokes)
    }
}

pub(crate) fn parse(source: &str) -> Option<Scene> {
    parse_map(source, &mut SourceMap::default())
}

pub(crate) fn parse_with_source(source: &str, map: &mut SourceMap) -> Option<Scene> {
    parse_map(source, map)
}

fn parse_map(source: &str, map: &mut SourceMap) -> Option<Scene> {
    let lines: Vec<&str> = source.lines().collect();
    let mut metadata = BTreeMap::new();
    let mut start = 0usize;
    if lines.first().map(|line| line.trim()) == Some("---")
        && let Some(end) = lines
            .iter()
            .skip(1)
            .position(|line| line.trim() == "---")
            .map(|at| at + 1)
    {
        for line in &lines[1..end] {
            if let Some((key, value)) = line.trim().split_once(':') {
                let key = key.trim();
                let value = unquote(value.trim());
                if !key.is_empty() && !value.is_empty() && key != "config" {
                    metadata.insert(key.to_owned(), value);
                }
            }
        }
        start = end + 1;
    }
    let body = &lines[start..];
    let header_index = body.iter().position(|line| {
        let trimmed = line.trim();
        !trimmed.is_empty() && !trimmed.starts_with("%%")
    })?;
    let header = body[header_index].trim();
    let keyword = header.split_whitespace().next()?.to_ascii_lowercase();
    if !matches!(keyword.as_str(), "block" | "block-beta") {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut clean = Vec::new();
    let mut in_accessibility_block = false;
    for (offset, line) in body[header_index + 1..].iter().enumerate() {
        let line_no = start + header_index + 1 + offset;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if in_accessibility_block {
            if trimmed.ends_with('}') {
                in_accessibility_block = false;
            }
            continue;
        }
        if trimmed.starts_with("%%{") {
            directives.push(trimmed.to_owned());
            continue;
        }
        if trimmed.starts_with("%%") {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("accTitle:") {
            metadata.insert("accTitle".to_owned(), unquote(rest.trim()));
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("accDescr:") {
            metadata.insert("accDescr".to_owned(), unquote(rest.trim()));
            continue;
        }
        if trimmed == "accDescr"
            || trimmed.starts_with("accDescr ")
            || trimmed.starts_with("accDescr{")
        {
            if trimmed.contains('{') && !trimmed.contains('}') {
                in_accessibility_block = true;
            }
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("title ")
            .or_else(|| trimmed.strip_prefix("title\t"))
        {
            let value = unquote(rest.trim());
            if !value.is_empty() {
                title = Some(value);
            }
            continue;
        }
        clean.push((line_no, trimmed.to_owned()));
    }
    let mut parser = GridParser {
        lines: clean,
        index: 0,
        edges: Vec::new(),
        edge_lines: Vec::new(),
        node_lines: BTreeMap::new(),
        group_lines: BTreeMap::new(),
        class_defs: BTreeMap::new(),
        class_assignments: Vec::new(),
        direct_styles: BTreeMap::new(),
    };
    let (columns, items) = parser.parse_grid();
    let (hues, stroke_hues) = parser.finish_styles();
    map.nodes = parser.node_lines;
    map.edges = parser.edge_lines;
    for (id, line) in parser.group_lines {
        map.groups.insert(id, vec![line]);
    }
    Some(Scene {
        family: "block".to_owned(),
        direction: Direction::TopDown,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Block(BlockDiagram {
            columns,
            items,
            edges: parser.edges,
            hues,
            stroke_hues,
        })),
    })
}

fn tokens(line: &str) -> Vec<&str> {
    let (mut out, mut depth, mut quoted, mut start) = (Vec::new(), 0i32, false, None);
    for (index, ch) in line.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            '[' | '(' | '{' if !quoted => depth += 1,
            ']' | ')' | '}' if !quoted => depth -= 1,
            _ => {}
        }
        if ch.is_whitespace() && depth <= 0 && !quoted {
            out.extend(start.take().map(|at| &line[at..index]));
        } else if start.is_none() {
            start = Some(index);
        }
    }
    out.extend(start.map(|at| &line[at..]));
    out
}

fn split_span(token: &str) -> (&str, usize) {
    let spanned = token
        .rsplit_once(':')
        .filter(|(_, span)| !span.is_empty() && span.chars().all(|ch| ch.is_ascii_digit()));
    spanned.map_or((token, 1), |(body, span)| {
        (body, span.parse::<usize>().unwrap_or(1).max(1))
    })
}

fn id_of(body: &str) -> &str {
    let cut = body.find(['[', '(', '{', '>', '<']).unwrap_or(body.len());
    body[..cut].trim()
}

fn label_of(rest: &str) -> String {
    let Some(start) = rest.find(['[', '(', '{']) else {
        return unquote(rest).replace("&nbsp;", " ");
    };
    let open = rest[start..].chars().next().unwrap_or('[');
    let close = match open {
        '(' => ')',
        '{' => '}',
        _ => ']',
    };
    let (mut depth, mut quoted, mut end) = (0i32, false, None);
    for (offset, ch) in rest[start..].char_indices() {
        match ch {
            '"' => quoted = !quoted,
            c if !quoted && (c == open || (open == '[' && c == '[')) => depth += 1,
            c if !quoted && c == close => {
                depth -= 1;
                if depth == 0 {
                    end = Some(start + offset);
                    break;
                }
            }
            _ => {}
        }
    }
    let inner = end.map_or(&rest[start + 1..], |at| &rest[start + 1..at]);
    let cleaned = inner.trim().trim_matches(|ch| "[](){}<>/\\\"".contains(ch));
    unquote(cleaned).replace("&nbsp;", " ")
}

fn opening_shape(rest: &str) -> Shape {
    if rest.starts_with("((") {
        Shape::Circle
    } else if rest.starts_with("([") {
        Shape::Stadium
    } else if rest.starts_with("[(") {
        Shape::Cylinder
    } else if rest.starts_with("{{") {
        Shape::Hexagon
    } else if rest.starts_with('{') {
        Shape::Diamond
    } else if rest.starts_with("[/") {
        Shape::Parallelogram
    } else if rest.starts_with("[\\") {
        Shape::ParallelogramAlt
    } else if rest.starts_with('(') {
        Shape::RoundRect
    } else {
        Shape::Rectangle
    }
}

fn arrow_dir(rest: &str) -> Option<BlockArrow> {
    let lower = rest.to_ascii_lowercase();
    [
        ("(right)", BlockArrow::Right),
        ("(left)", BlockArrow::Left),
        ("(up)", BlockArrow::Up),
        ("(down)", BlockArrow::Down),
    ]
    .into_iter()
    .find_map(|(token, direction)| lower.ends_with(token).then_some(direction))
}

fn leaf(token: &str) -> Option<BlockItem> {
    let (body, span) = split_span(token);
    if body == "space" {
        return Some(BlockItem::Space { span });
    }
    let id = id_of(body);
    if id.is_empty() {
        return None;
    }
    let rest = &body[id.len()..];
    if rest.is_empty() {
        return Some(BlockItem::Leaf {
            id: id.to_owned(),
            label: id.to_owned(),
            shape: Shape::Rectangle,
            span,
            arrow: None,
        });
    }
    let hidden_arrow = rest.starts_with('<') && arrow_dir(rest).is_some();
    let arrow = arrow_dir(rest);
    let label = if arrow.is_some() {
        let without_suffix = rest.rfind('(').map_or(rest, |at| &rest[..at]);
        label_of(without_suffix)
    } else {
        label_of(rest)
    };
    let shape = if hidden_arrow || rest.starts_with('<') {
        Shape::Asymmetric
    } else {
        opening_shape(rest)
    };
    Some(BlockItem::Leaf {
        id: id.to_owned(),
        label,
        shape,
        span,
        arrow,
    })
}

fn block_token(token: &str) -> Option<(String, Option<String>, usize)> {
    let rest = token.strip_prefix("block:")?;
    let (body, span) = split_span(rest);
    let id = id_of(body);
    if id.is_empty() {
        return None;
    }
    let label = &body[id.len()..];
    let title = (!label.is_empty()).then(|| label_of(label));
    Some((unquote(id), title, span))
}

fn parse_link(line: &str) -> Option<BlockEdge> {
    let (at, len, arrow, thick, dashed) = [
        ("-.->", true, false, true),
        ("-->", true, false, false),
        ("==>", true, true, false),
        ("---", false, false, false),
    ]
    .into_iter()
    .find_map(|(token, arrow, thick, dashed)| {
        line.find(token)
            .map(|at| (at, token.len(), arrow, thick, dashed))
    })?;
    let left = &line[..at];
    let right = line[at + len..].trim();
    let (from, label_left) = left
        .split_once("--")
        .map_or((left.trim(), None), |(from, label)| {
            (from.trim(), Some(unquote(label)))
        });
    let (label_right, to) = right
        .strip_prefix('|')
        .and_then(|rest| rest.split_once('|'))
        .map_or((None, right), |(label, to)| {
            (Some(unquote(label)), to.trim())
        });
    let from = unquote(from);
    let to = unquote(to);
    if from.is_empty() || to.is_empty() {
        return None;
    }
    let label = label_right
        .or(label_left)
        .filter(|label| !label.trim().is_empty());
    Some(BlockEdge {
        from,
        to,
        label,
        arrow,
        thick,
        dashed,
    })
}

fn parse_style(body: &str) -> BlockStyle {
    let mut style = BlockStyle::default();
    for part in body.split([',', ';']) {
        let Some((key, value)) = part.split_once(':') else {
            continue;
        };
        match key.trim().to_ascii_lowercase().as_str() {
            "fill" | "color" => {
                if style.hue.is_none() {
                    style.hue = color_hue(value);
                }
            }
            "stroke" => style.stroke_hue = color_hue(value),
            _ => {}
        }
    }
    style
}

fn unquote(text: &str) -> String {
    let text = text.trim();
    if text.len() >= 2
        && ((text.starts_with('"') && text.ends_with('"'))
            || (text.starts_with('\'') && text.ends_with('\'')))
    {
        text[1..text.len() - 1].replace("\\\"", "\"")
    } else {
        text.to_owned()
    }
}
