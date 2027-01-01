//! Use case diagram parser for the neutral Next scene.
//! Actors, use cases, system boundaries, notes, JSON tables and UML relations.

use std::collections::BTreeMap;

use crate::{
    Direction, Edge, EdgeStyle, End, Group, Node, Scene, Shape, SourceMap, Style, merge_style,
    style_hues,
};

pub(crate) fn parse(source: &str) -> Option<Scene> {
    parse_map(source, &mut SourceMap::default())
}

pub(crate) fn parse_with_source(source: &str, map: &mut SourceMap) -> Option<Scene> {
    parse_map(source, map)
}

fn parse_map(source: &str, map: &mut SourceMap) -> Option<Scene> {
    let lines: Vec<&str> = source.lines().collect();
    let mut metadata = BTreeMap::new();
    let mut start = 0;
    if lines.first().map(|line| line.trim()) == Some("---")
        && let Some(end) = lines
            .iter()
            .skip(1)
            .position(|line| line.trim() == "---")
            .map(|at| at + 1)
    {
        for line in &lines[1..end] {
            if let Some((key, value)) = line.trim().split_once(':') {
                metadata.insert(key.trim().to_owned(), unquote_label(value));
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
    let words: Vec<&str> = header.split_whitespace().collect();
    let key = words.first()?.to_ascii_lowercase();
    if !matches!(key.as_str(), "usecase" | "usecase-beta") {
        return None;
    }
    let mut direction = Direction::TopDown;
    let mut rest = words.iter().skip(1).copied();
    if let Some(word) = rest.next() {
        if word.eq_ignore_ascii_case("direction") {
            if let Some(dir) = rest.next().and_then(parse_direction) {
                direction = dir;
            }
        } else if let Some(dir) = parse_direction(word) {
            direction = dir;
        }
    }
    let mut scene = Scene {
        family: "usecase".to_owned(),
        direction,
        title: metadata.get("title").cloned(),
        metadata,
        directives: Vec::new(),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: None,
    };
    let mut open_boundary: Option<usize> = None;
    let mut class_assignments: Vec<(Vec<String>, Vec<String>)> = Vec::new();
    let mut in_accessibility_block = false;
    let body_lines = logical_lines(&body[header_index + 1..], start + header_index + 1);
    let mut index = 0;
    while index < body_lines.len() {
        let (line_no, line) = &body_lines[index];
        let line_no = *line_no;
        let line = line.trim();
        index += 1;
        if line.is_empty() {
            continue;
        }
        if in_accessibility_block {
            if line.ends_with('}') {
                in_accessibility_block = false;
            }
            continue;
        }
        if line.starts_with("%%{") {
            scene.directives.push(line.to_owned());
            continue;
        }
        if line.starts_with("%%") {
            continue;
        }
        if let Some(rest) = line.strip_prefix("accTitle:") {
            scene
                .metadata
                .insert("accTitle".to_owned(), unquote_label(rest));
            continue;
        }
        if let Some(rest) = line.strip_prefix("accDescr:") {
            scene
                .metadata
                .insert("accDescr".to_owned(), unquote_label(rest));
            continue;
        }
        if line == "accDescr" || line.starts_with("accDescr ") || line.starts_with("accDescr{") {
            if line.contains('{') && !line.contains('}') {
                in_accessibility_block = true;
            }
            continue;
        }
        if line == "end" {
            if let Some(group) = open_boundary.take() {
                map.groups
                    .entry(scene.groups[group].id.clone())
                    .or_default()
                    .push(line_no);
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("direction ")
            && let Some(dir) = parse_direction(rest.trim())
        {
            scene.direction = dir;
            continue;
        }
        if let Some(rest) = line.strip_prefix("title ") {
            let title = unquote_label(rest);
            if !title.is_empty() {
                scene.title = Some(title);
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("classDef ") {
            parse_class_def(rest, &mut scene.class_defs);
            continue;
        }
        if let Some(rest) = line.strip_prefix("class ") {
            parse_class_assignment(rest, &mut class_assignments);
            continue;
        }
        if let Some(rest) = line.strip_prefix("style ") {
            parse_style(rest, &mut scene.styles);
            continue;
        }
        if line.starts_with("linkStyle ") || line.starts_with("click ") {
            scene.directives.push(line.to_owned());
            continue;
        }
        if line.starts_with("json ") || line.starts_with("json\t") {
            parse_json_declaration(line, &mut scene, line_no, map);
            continue;
        }
        if let Some(rest) = line.strip_prefix("systemBoundary")
            && (rest.is_empty() || rest.starts_with(char::is_whitespace))
        {
            if let Some(group) = parse_boundary(rest.trim()) {
                let id = group.id.clone();
                scene.groups.push(group);
                map.groups.entry(id).or_default().push(line_no);
                open_boundary = Some(scene.groups.len() - 1);
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("actor ") {
            parse_actor(rest, &mut scene, open_boundary, line_no, map);
            continue;
        }
        if let Some(rest) = line.strip_prefix("note for ")
            && parse_note(rest, &mut scene, line_no, map)
        {
            continue;
        }
        if let Some(edge) = parse_relation(line) {
            ensure_placeholder(&mut scene, &edge.from, line_no, map);
            ensure_placeholder(&mut scene, &edge.to, line_no, map);
            scene.edges.push(edge);
            map.edges.push(line_no);
            continue;
        }
        parse_declaration(line, &mut scene, open_boundary, line_no, map);
    }
    for (ids, classes) in class_assignments {
        for id in ids {
            if let Some(node) = scene.nodes.iter_mut().find(|node| node.id == id) {
                for class in &classes {
                    if !node.classes.contains(class) {
                        node.classes.push(class.clone());
                    }
                }
            } else if let Some(group) = scene.groups.iter_mut().find(|group| group.id == id) {
                let entry = group.metadata.entry("classes".to_owned()).or_default();
                for class in &classes {
                    if !entry.split(',').any(|item| item == class) {
                        if !entry.is_empty() {
                            entry.push(',');
                        }
                        entry.push_str(class);
                    }
                }
            }
        }
    }
    let class_styles: BTreeMap<String, (Option<usize>, Option<usize>)> = scene
        .class_defs
        .iter()
        .map(|(name, declarations)| (name.clone(), style_hues(declarations)))
        .collect();
    let mut direct_styles: BTreeMap<String, (Option<usize>, Option<usize>)> = BTreeMap::new();
    for style in &scene.styles {
        let entry = direct_styles.entry(style.selector.clone()).or_default();
        merge_style(entry, style_hues(&style.declarations));
    }
    let default_style = class_styles.get("default").copied().unwrap_or_default();
    for node in &mut scene.nodes {
        let mut style = default_style;
        for class in &node.classes {
            if let Some(&class_style) = class_styles.get(class) {
                merge_style(&mut style, class_style);
            }
        }
        if let Some(&direct) = direct_styles.get(&node.id) {
            merge_style(&mut style, direct);
        }
        if let Some(hue) = style.0 {
            node.metadata.insert("uc_hue".to_owned(), hue.to_string());
        }
        if let Some(stroke) = style.1 {
            node.metadata
                .insert("uc_stroke_hue".to_owned(), stroke.to_string());
        }
    }
    for group in &mut scene.groups {
        let mut style = default_style;
        if let Some(classes) = group.metadata.get("classes") {
            for class in classes
                .split(',')
                .map(str::trim)
                .filter(|class| !class.is_empty())
            {
                if let Some(&class_style) = class_styles.get(class) {
                    merge_style(&mut style, class_style);
                }
            }
        }
        if let Some(&direct) = direct_styles.get(&group.id) {
            merge_style(&mut style, direct);
        }
        if let Some(hue) = style.0 {
            group
                .metadata
                .insert("style_hue".to_owned(), hue.to_string());
        }
        if let Some(stroke) = style.1 {
            group
                .metadata
                .insert("style_stroke_hue".to_owned(), stroke.to_string());
        }
    }
    Some(scene)
}

fn logical_lines(lines: &[&str], base: usize) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut current_line = base;
    let mut quoted = false;
    let mut escaped = false;
    let mut braces = 0i32;
    for (offset, raw) in lines.iter().enumerate() {
        if !quoted && braces <= 0 && raw.trim_start().starts_with("%%") {
            continue;
        }
        if current.is_empty() {
            current_line = base + offset;
        }
        if !current.is_empty() {
            current.push('\n');
        }
        current.push_str(raw);
        for ch in raw.chars() {
            if quoted {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    quoted = false;
                }
                continue;
            }
            match ch {
                '"' => quoted = true,
                '{' => braces += 1,
                '}' => braces -= 1,
                _ => {}
            }
        }
        if quoted || braces > 0 {
            continue;
        }
        out.push((current_line, std::mem::take(&mut current)));
    }
    if !current.trim().is_empty() {
        out.push((current_line, current));
    }
    out
}

fn parse_direction(word: &str) -> Option<Direction> {
    Some(match word.trim().to_ascii_uppercase().as_str() {
        "TD" | "TB" => Direction::TopDown,
        "BT" => Direction::BottomTop,
        "LR" => Direction::LeftRight,
        "RL" => Direction::RightLeft,
        _ => return None,
    })
}

fn unquote_label(text: &str) -> String {
    let text = text.trim();
    let (inner, markdown) = if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
        let inner = &text[1..text.len() - 1];
        if inner.len() >= 2 && inner.starts_with('`') && inner.ends_with('`') {
            (&inner[1..inner.len() - 1], true)
        } else {
            (inner, false)
        }
    } else {
        (text, false)
    };
    let decoded = decode_entities(&inner.replace("\\\"", "\""));
    if markdown {
        clean_markdown(&decoded)
    } else {
        decoded
    }
}

fn clean_markdown(text: &str) -> String {
    text.replace("**", "")
        .replace('*', "")
        .replace("<br/>", "\n")
        .replace("<br>", "\n")
}

fn decode_entities(text: &str) -> String {
    let mut out = text.to_owned();
    for (code, ch) in [
        ("#quot;", '"'),
        ("#39;", '\''),
        ("#40;", '('),
        ("#41;", ')'),
        ("#91;", '['),
        ("#93;", ']'),
        ("#96;", '`'),
        ("&quot;", '"'),
    ] {
        out = out.replace(code, &ch.to_string());
    }
    out
}

fn sanitize_id(label: &str) -> String {
    let id: String = label
        .chars()
        .map(|ch| {
            if ch.is_alphanumeric() || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    if id.is_empty() { "node".to_owned() } else { id }
}

fn top_level_find(text: &str, needle: &str) -> Option<usize> {
    let (mut quoted, mut depth) = (false, 0i32);
    for (at, ch) in text.char_indices() {
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if quoted {
            continue;
        }
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 && text[at..].starts_with(needle) {
            return Some(at);
        }
    }
    None
}

fn find_close_brace(text: &str) -> Option<usize> {
    let mut depth = 1i32;
    let mut quoted = false;
    let mut escaped = false;
    for (at, ch) in text.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if quoted && ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if quoted {
            continue;
        }
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(at);
                }
            }
            _ => {}
        }
    }
    None
}

fn split_top(text: &str, separator: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut start, mut depth, mut quoted) = (0usize, 0i32, false);
    for (at, ch) in text.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            '(' | '[' | '{' if !quoted => depth += 1,
            ')' | ']' | '}' if !quoted => depth -= 1,
            ch if ch == separator && depth == 0 && !quoted => {
                parts.push(text[start..at].trim());
                start = at + ch.len_utf8();
            }
            _ => {}
        }
    }
    parts.push(text[start..].trim());
    parts
}

fn parse_declarations(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for part in split_top(text, ',') {
        if let Some((key, value)) = part.split_once(':') {
            out.insert(key.trim().to_owned(), unquote_label(value));
        }
    }
    out
}

fn parse_annotations(
    text: &str,
) -> (
    String,
    BTreeMap<String, String>,
    Option<String>,
    Vec<String>,
) {
    let mut work = text.trim().to_owned();
    let mut metadata = BTreeMap::new();
    let mut stereotype = None;
    let mut classes = Vec::new();
    loop {
        if let Some(at) = top_level_find(&work, ":::") {
            classes.extend(
                work[at + 3..]
                    .trim()
                    .split(|ch: char| ch == ',' || ch.is_whitespace())
                    .filter(|class| !class.is_empty())
                    .map(str::to_owned),
            );
            work.truncate(at);
            continue;
        }
        if let Some(at) = top_level_find(&work, "@{") {
            let content_at = at + 2;
            let Some(close) = find_close_brace(&work[content_at..]) else {
                break;
            };
            metadata.extend(parse_declarations(&work[content_at..content_at + close]));
            work.replace_range(at..content_at + close + 1, " ");
            continue;
        }
        if let Some(at) = top_level_find(&work, "<<")
            && let Some(close) = work[at + 2..].find(">>")
        {
            if stereotype.is_none() {
                stereotype = Some(work[at + 2..at + 2 + close].trim().to_owned());
            }
            work.replace_range(at..at + 2 + close + 2, " ");
            continue;
        }
        break;
    }
    let _ = &mut work;
    (work.trim().to_owned(), metadata, stereotype, classes)
}

fn parse_named_decl(base: &str) -> (String, String, Shape) {
    let base = base.trim();
    if base.starts_with('"') {
        let label = unquote_label(base);
        let id = sanitize_id(&label);
        return (id, label, Shape::Ellipse);
    }
    let open = base.char_indices().find(|(_, ch)| matches!(ch, '(' | '['));
    if let Some((at, delimiter)) = open {
        let id = base[..at].trim();
        let close = if delimiter == '(' { ')' } else { ']' };
        let end = base.rfind(close).unwrap_or(base.len());
        let inner = base[at + 1..end.min(base.len())].trim();
        let label = unquote_label(inner);
        let shape = if delimiter == '(' {
            Shape::Ellipse
        } else {
            Shape::Rectangle
        };
        let id = if id.is_empty() {
            sanitize_id(&label)
        } else {
            id.to_owned()
        };
        let label = if label.is_empty() { id.clone() } else { label };
        return (id, label, shape);
    }
    let mut words = base.split_whitespace();
    let id = words.next().unwrap_or_default();
    let rest = words.collect::<Vec<_>>().join(" ");
    let label = unquote_label(&rest);
    (
        id.to_owned(),
        if label.is_empty() {
            id.to_owned()
        } else {
            label
        },
        Shape::Ellipse,
    )
}

struct NodeSpec<'a> {
    kind: &'a str,
    shape: Shape,
    label: Option<String>,
    metadata: &'a BTreeMap<String, String>,
    stereotype: Option<String>,
    classes: Vec<String>,
    boundary: Option<usize>,
    explicit: bool,
}

fn merge_node(scene: &mut Scene, id: &str, spec: NodeSpec<'_>, line: usize, map: &mut SourceMap) {
    let NodeSpec {
        kind,
        shape,
        label,
        metadata,
        stereotype,
        classes,
        boundary,
        explicit,
    } = spec;
    let node = if let Some(index) = scene.nodes.iter().position(|node| node.id == id) {
        &mut scene.nodes[index]
    } else {
        scene.nodes.push(Node {
            id: id.to_owned(),
            label: id.to_owned(),
            shape,
            classes: Vec::new(),
            metadata: BTreeMap::new(),
        });
        scene.nodes.last_mut().unwrap()
    };
    if explicit {
        node.shape = shape;
        node.metadata.insert("uc_kind".to_owned(), kind.to_owned());
        if let Some(label) = label {
            node.label = label;
        }
    } else if !node.metadata.contains_key("uc_kind") {
        node.metadata.insert("uc_kind".to_owned(), kind.to_owned());
    }
    let mut normalized = metadata.clone();
    if kind == "actor" {
        if let Some(actor_type) = normalized.remove("type") {
            normalized.insert("uc_actor".to_owned(), actor_type);
        }
        if let Some(icon) = normalized.remove("icon") {
            normalized.insert("uc_icon".to_owned(), icon);
        }
    }
    if (kind == "actor" || kind == "usecase")
        && let Some(business) = normalized.remove("business")
    {
        normalized.insert("uc_business".to_owned(), business);
    }
    node.metadata.extend(normalized);
    if let Some(stereotype) = stereotype {
        node.metadata.insert("uc_stereotype".to_owned(), stereotype);
    }
    for class in classes {
        if !node.classes.contains(&class) {
            node.classes.push(class);
        }
    }
    if explicit
        && let Some(index) = boundary
        && let Some(group) = scene.groups.get_mut(index)
        && !group.members.iter().any(|member| member == id)
    {
        group.members.push(id.to_owned());
    }
    if explicit {
        map.nodes.insert(id.to_owned(), line);
    } else {
        map.nodes.entry(id.to_owned()).or_insert(line);
    }
}

fn ensure_placeholder(scene: &mut Scene, id: &str, line: usize, map: &mut SourceMap) {
    map.nodes.entry(id.to_owned()).or_insert(line);
    if scene.nodes.iter().any(|node| node.id == id) {
        return;
    }
    scene.nodes.push(Node {
        id: id.to_owned(),
        label: id.to_owned(),
        shape: Shape::Ellipse,
        classes: Vec::new(),
        metadata: BTreeMap::from([("uc_kind".to_owned(), "usecase".to_owned())]),
    });
}

fn parse_actor(
    rest: &str,
    scene: &mut Scene,
    boundary: Option<usize>,
    line: usize,
    map: &mut SourceMap,
) {
    let (base, metadata, stereotype, classes) = parse_annotations(rest);
    let (id, label, _) = parse_named_decl(&base);
    if id.is_empty() {
        return;
    }
    merge_node(
        scene,
        &id,
        NodeSpec {
            kind: "actor",
            shape: Shape::Rectangle,
            label: Some(label),
            metadata: &metadata,
            stereotype,
            classes,
            boundary,
            explicit: true,
        },
        line,
        map,
    );
}

fn parse_boundary(rest: &str) -> Option<Group> {
    if rest.is_empty() {
        return None;
    }
    let (base, metadata, _stereotype, classes) = parse_annotations(rest);
    let (id, label, _) = parse_named_decl(&base);
    if id.is_empty() {
        return None;
    }
    let mut metadata = metadata;
    if !classes.is_empty() {
        metadata.insert("classes".to_owned(), classes.join(","));
    }
    Some(Group {
        id,
        label,
        parent: None,
        members: Vec::new(),
        metadata,
    })
}

fn parse_note(rest: &str, scene: &mut Scene, line: usize, map: &mut SourceMap) -> bool {
    let rest = rest.trim();
    let Some((target, text)) = rest.split_once(char::is_whitespace) else {
        return false;
    };
    let target = target.trim();
    let label = unquote_label(text.trim());
    if target.is_empty() {
        return false;
    }
    ensure_placeholder(scene, target, line, map);
    let id = format!("note_{}", scene.nodes.len());
    scene.nodes.push(Node {
        id: id.clone(),
        label,
        shape: Shape::Rectangle,
        classes: Vec::new(),
        metadata: BTreeMap::from([("uc_kind".to_owned(), "note".to_owned())]),
    });
    map.nodes.insert(id.clone(), line);
    scene.edges.push(Edge {
        from: id,
        to: target.to_owned(),
        label: None,
        style: EdgeStyle::Dotted,
        start: End::None,
        end: End::None,
        metadata: std::collections::BTreeMap::new(),
    });
    map.edges.push(line);
    true
}

fn parse_declaration(
    line: &str,
    scene: &mut Scene,
    boundary: Option<usize>,
    line_no: usize,
    map: &mut SourceMap,
) {
    let (base, metadata, stereotype, classes) = parse_annotations(line);
    if base.is_empty() {
        return;
    }
    let has_shape = base.contains('(') || base.contains('[');
    if !has_shape
        && (metadata.contains_key("animation") || metadata.contains_key("animate"))
        && !scene.nodes.iter().any(|node| node.id == base)
        && !scene.groups.iter().any(|group| group.id == base)
    {
        return;
    }
    if let Some(group) = scene.groups.iter_mut().find(|group| group.id == base) {
        group.metadata.extend(metadata);
        if !classes.is_empty() {
            let entry = group.metadata.entry("classes".to_owned()).or_default();
            for class in classes {
                if !entry.split(',').any(|item| item == class) {
                    if !entry.is_empty() {
                        entry.push(',');
                    }
                    entry.push_str(&class);
                }
            }
        }
        return;
    }
    if !has_shape
        && (!metadata.is_empty() || stereotype.is_some() || !classes.is_empty())
        && let Some(node) = scene.nodes.iter_mut().find(|node| node.id == base)
    {
        node.metadata.extend(metadata);
        if let Some(stereotype) = stereotype {
            node.metadata.insert("uc_stereotype".to_owned(), stereotype);
        }
        for class in classes {
            if !node.classes.contains(&class) {
                node.classes.push(class);
            }
        }
        return;
    }
    let (id, label, shape) = parse_named_decl(&base);
    if id.is_empty() {
        return;
    }
    merge_node(
        scene,
        &id,
        NodeSpec {
            kind: "usecase",
            shape,
            label: Some(label),
            metadata: &metadata,
            stereotype,
            classes,
            boundary,
            explicit: true,
        },
        line_no,
        map,
    );
}

fn parse_relation(line: &str) -> Option<Edge> {
    let mut quoted = false;
    let mut depth = 0i32;
    for (at, ch) in line.char_indices() {
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if quoted {
            continue;
        }
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if depth != 0 {
            continue;
        }
        let rest = &line[at..];
        let parsed = if let Some(rest) = rest.strip_prefix("--|>") {
            Some((EdgeStyle::Solid, End::None, End::Triangle, None, rest))
        } else if let Some(rest) = rest.strip_prefix("..>") {
            let trim = rest.trim_start();
            if let Some(annotation) = trim.strip_prefix(':') {
                let annotation = annotation.trim_start();
                let mut words = annotation.splitn(2, char::is_whitespace);
                let kind = words.next().unwrap_or_default().to_ascii_lowercase();
                let target = words.next().unwrap_or_default();
                let label = match kind.as_str() {
                    "include" => Some("«include»".to_owned()),
                    "extend" => Some("«extend»".to_owned()),
                    _ => None,
                };
                Some((EdgeStyle::Dotted, End::None, End::Arrow, label, target))
            } else {
                Some((EdgeStyle::Dotted, End::None, End::Arrow, None, trim))
            }
        } else if let Some(rest) = rest.strip_prefix("<--") {
            Some((EdgeStyle::Solid, End::Arrow, End::None, None, rest))
        } else if let Some(rest) = rest.strip_prefix("o--") {
            Some((EdgeStyle::Solid, End::Circle, End::None, None, rest))
        } else if let Some(rest) = rest.strip_prefix("x--") {
            Some((EdgeStyle::Solid, End::Cross, End::None, None, rest))
        } else {
            parse_dash_relation(rest)
        };
        if let Some((style, start, end, label, right)) = parsed {
            let left = line[..at].trim();
            if left.is_empty() {
                continue;
            }
            let (from, _edge_id) = if let Some(without_at) = left.strip_suffix('@') {
                let (from, id) = without_at
                    .rsplit_once(char::is_whitespace)
                    .unwrap_or((without_at, ""));
                (from.trim(), Some(id.trim()))
            } else {
                (left, None)
            };
            let to = right.trim();
            if from.is_empty() || to.is_empty() {
                continue;
            }
            return Some(Edge {
                from: from.to_owned(),
                to: to.to_owned(),
                label,
                style,
                start,
                end,
                metadata: std::collections::BTreeMap::new(),
            });
        }
    }
    None
}

fn parse_dash_relation(rest: &str) -> Option<(EdgeStyle, End, End, Option<String>, &str)> {
    let after = rest.strip_prefix("--")?;
    let bytes = after.as_bytes();
    if after.starts_with(|ch: char| ch.is_whitespace() || ch == '"' || ch == '`')
        && let Some((close_at, close_len, end)) = find_closing_relation(after)
    {
        let label = unquote_label(after[..close_at].trim());
        let right = &after[close_at + close_len..];
        return Some((
            EdgeStyle::Solid,
            End::None,
            end,
            (!label.is_empty()).then_some(label),
            right,
        ));
    }
    let mut dashes = 0usize;
    while dashes < bytes.len() && bytes[dashes] == b'-' {
        dashes += 1;
    }
    let tail = &after[dashes..];
    let (end, extra) = if tail.starts_with('>') {
        (End::Arrow, 1)
    } else if tail.starts_with('o') {
        (End::Circle, 1)
    } else if tail.starts_with('x') {
        (End::Cross, 1)
    } else {
        (End::None, 0)
    };
    Some((
        EdgeStyle::Solid,
        End::None,
        end,
        None,
        &after[dashes + extra..],
    ))
}

fn find_closing_relation(text: &str) -> Option<(usize, usize, End)> {
    let mut quoted = false;
    for (at, ch) in text.char_indices() {
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if quoted {
            continue;
        }
        let rest = &text[at..];
        if let Some(rest) = rest.strip_prefix("--") {
            let bytes = rest.as_bytes();
            let mut dashes = 0usize;
            while dashes < bytes.len() && bytes[dashes] == b'-' {
                dashes += 1;
            }
            let tail = &rest[dashes..];
            let (end, extra, matched) = if tail.starts_with('>') {
                (End::Arrow, 1, true)
            } else if tail.starts_with('o') && dashes == 0 {
                (End::Circle, 1, true)
            } else if tail.starts_with('x') && dashes == 0 {
                (End::Cross, 1, true)
            } else if dashes > 0 {
                (End::None, 0, true)
            } else {
                (End::None, 0, false)
            };
            if matched {
                return Some((at, 2 + dashes + extra, end));
            }
        }
    }
    None
}

fn parse_class_def(rest: &str, defs: &mut BTreeMap<String, Vec<(String, String)>>) {
    let rest = rest.trim();
    let name_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let parsed = declarations(&rest[name_end..]);
    for name in rest[..name_end]
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        defs.insert(name.to_owned(), parsed.clone());
    }
}

fn parse_class_assignment(rest: &str, assignments: &mut Vec<(Vec<String>, Vec<String>)>) {
    let rest = rest.trim();
    let words: Vec<&str> = rest.split_whitespace().collect();
    if words.len() < 2 {
        return;
    }
    let ids = words[..words.len() - 1]
        .join(" ")
        .split(',')
        .map(|id| id.trim().to_owned())
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>();
    let classes = words[words.len() - 1]
        .split(',')
        .map(|class| class.trim().to_owned())
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>();
    if !ids.is_empty() && !classes.is_empty() {
        assignments.push((ids, classes));
    }
}

fn parse_style(rest: &str, styles: &mut Vec<Style>) {
    let rest = rest.trim();
    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    styles.push(Style {
        selector: rest[..end].to_owned(),
        declarations: declarations(&rest[end..]),
    });
}

fn declarations(text: &str) -> Vec<(String, String)> {
    split_top(text, ',')
        .into_iter()
        .filter_map(|part| {
            part.split_once(':')
                .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
        })
        .collect()
}

fn parse_json_declaration(line: &str, scene: &mut Scene, line_no: usize, map: &mut SourceMap) {
    let Some(open) = line.find("@{") else { return };
    let prefix = line[..open].trim();
    let id = prefix.strip_prefix("json").map(str::trim).unwrap_or(prefix);
    if id.is_empty() {
        return;
    }
    let rest = &line[open + 2..];
    let Some(close) = find_close_brace(rest) else {
        return;
    };
    let json_text = format!("{{{}}}", &rest[..close]);
    let Some(rows) = flatten_json(&json_text) else {
        return;
    };
    let (_, _, _, classes) = parse_annotations(&rest[close + 1..]);
    let encoded = rows
        .iter()
        .map(|(key, value)| format!("{key}\t{value}"))
        .collect::<Vec<_>>()
        .join("\n");
    let metadata = BTreeMap::from([
        ("uc_kind".to_owned(), "json".to_owned()),
        ("uc_rows".to_owned(), encoded),
    ]);
    merge_node(
        scene,
        id,
        NodeSpec {
            kind: "json",
            shape: Shape::Rectangle,
            label: Some(id.to_owned()),
            metadata: &metadata,
            stereotype: None,
            classes,
            boundary: None,
            explicit: true,
        },
        line_no,
        map,
    );
}

fn flatten_json(text: &str) -> Option<Vec<(String, String)>> {
    let mut parser = JsonParser {
        chars: text.chars().collect(),
        pos: 0,
    };
    let root = parser.parse_value()?;
    parser.skip_ws();
    if parser.pos != parser.chars.len() {
        return None;
    }
    let JsonNode::Object(entries) = root else {
        return None;
    };
    let mut rows = Vec::new();
    if entries.is_empty() {
        rows.push((String::new(), "{}".to_owned()));
    }
    for (key, value) in entries {
        flatten_node(&key, &value, &mut rows);
    }
    Some(rows)
}

enum JsonNode {
    Object(Vec<(String, JsonNode)>),
    Array(Vec<JsonNode>),
    Scalar(String),
}

fn flatten_node(path: &str, node: &JsonNode, rows: &mut Vec<(String, String)>) {
    match node {
        JsonNode::Object(entries) => {
            if entries.is_empty() {
                rows.push((path.to_owned(), "{}".to_owned()));
            }
            for (key, value) in entries {
                let child = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                flatten_node(&child, value, rows);
            }
        }
        JsonNode::Array(items) => {
            if items.is_empty() {
                rows.push((path.to_owned(), "[]".to_owned()));
            }
            for (index, item) in items.iter().enumerate() {
                flatten_node(&format!("{path}[{index}]"), item, rows);
            }
        }
        JsonNode::Scalar(value) => rows.push((path.to_owned(), value.clone())),
    }
}

struct JsonParser {
    chars: Vec<char>,
    pos: usize,
}

impl JsonParser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        Some(ch)
    }

    fn skip_ws(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, expected: char) -> Option<()> {
        self.skip_ws();
        (self.next()? == expected).then_some(())
    }

    fn parse_hex4(&mut self) -> Option<u16> {
        let hex: String = (0..4).filter_map(|_| self.next()).collect();
        u16::from_str_radix(&hex, 16).ok()
    }

    fn parse_string(&mut self) -> Option<String> {
        self.skip_ws();
        if self.next()? != '"' {
            return None;
        }
        let mut out = String::new();
        loop {
            let ch = self.next()?;
            match ch {
                '"' => break,
                '\\' => {
                    let escaped = self.next()?;
                    match escaped {
                        '"' | '\\' | '/' => out.push(escaped),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'b' => out.push('\u{0008}'),
                        'f' => out.push('\u{000c}'),
                        'u' => {
                            let high = self.parse_hex4()?;
                            let code = if (0xd800..=0xdbff).contains(&high) {
                                if self.next()? != '\\' || self.next()? != 'u' {
                                    return None;
                                }
                                let low = self.parse_hex4()?;
                                if !(0xdc00..=0xdfff).contains(&low) {
                                    return None;
                                }
                                0x10000
                                    + ((u32::from(high) - 0xd800) << 10)
                                    + (u32::from(low) - 0xdc00)
                            } else {
                                u32::from(high)
                            };
                            out.push(char::from_u32(code)?);
                        }
                        other => out.push(other),
                    }
                }
                other => out.push(other),
            }
        }
        Some(out)
    }

    fn parse_value(&mut self) -> Option<JsonNode> {
        self.skip_ws();
        match self.peek()? {
            '{' => {
                self.expect('{')?;
                self.skip_ws();
                let mut entries: Vec<(String, JsonNode)> = Vec::new();
                if self.peek() == Some('}') {
                    self.pos += 1;
                    return Some(JsonNode::Object(entries));
                }
                loop {
                    self.skip_ws();
                    let key = self.parse_string()?;
                    self.expect(':')?;
                    let value = self.parse_value()?;
                    if let Some(existing) = entries.iter_mut().find(|(name, _)| *name == key) {
                        existing.1 = value;
                    } else {
                        entries.push((key, value));
                    }
                    self.skip_ws();
                    match self.next()? {
                        ',' => continue,
                        '}' => break,
                        _ => return None,
                    }
                }
                Some(JsonNode::Object(entries))
            }
            '[' => {
                self.expect('[')?;
                self.skip_ws();
                let mut items = Vec::new();
                if self.peek() == Some(']') {
                    self.pos += 1;
                    return Some(JsonNode::Array(items));
                }
                loop {
                    items.push(self.parse_value()?);
                    self.skip_ws();
                    match self.next()? {
                        ',' => continue,
                        ']' => break,
                        _ => return None,
                    }
                }
                Some(JsonNode::Array(items))
            }
            '"' => Some(JsonNode::Scalar(self.parse_string()?)),
            _ => {
                let mut literal = String::new();
                while let Some(ch) = self.peek() {
                    if ch.is_whitespace() || matches!(ch, ',' | '}' | ']') {
                        break;
                    }
                    literal.push(ch);
                    self.pos += 1;
                }
                let valid = matches!(literal.as_str(), "true" | "false" | "null")
                    || (!literal.is_empty() && literal.parse::<f64>().is_ok());
                valid.then_some(JsonNode::Scalar(literal))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flattens_json_objects_in_source_order() {
        let rows = flatten_json(
            r#"{"status":"pending","items":[{"name":"Book","quantity":1}],"total":29.95}"#,
        )
        .unwrap();
        assert_eq!(
            rows,
            vec![
                ("status".to_owned(), "pending".to_owned()),
                ("items[0].name".to_owned(), "Book".to_owned()),
                ("items[0].quantity".to_owned(), "1".to_owned()),
                ("total".to_owned(), "29.95".to_owned()),
            ]
        );
    }

    #[test]
    fn parses_json_table_node() {
        let scene = parse(
            "usecase\njson OrderData@{\n  \"status\": \"pending\",\n  \"total\": 29.95\n}:::data\n",
        )
        .unwrap();
        assert_eq!(
            scene.nodes[0].metadata.get("uc_kind").map(String::as_str),
            Some("json"),
            "{:?}",
            scene.nodes
        );
    }
}
