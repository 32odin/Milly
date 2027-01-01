//! C4 diagram parser for the neutral Next scene (shared graph layout).

use std::collections::BTreeMap;

use crate::{Direction, Edge, EdgeStyle, End, Group, Node, Scene, Shape, SourceMap, color_hue};

fn unquote(text: &str) -> String {
    let text = text.trim();
    if text.len() >= 2
        && ((text.starts_with('"') && text.ends_with('"'))
            || (text.starts_with('\'') && text.ends_with('\'')))
    {
        text[1..text.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\'", "'")
    } else {
        text.to_owned()
    }
}

fn split_args(text: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    for ch in text.chars() {
        match ch {
            '\'' | '"' if quote == Some(ch) => {
                quote = None;
                current.push(ch);
            }
            '\'' | '"' if quote.is_none() => {
                quote = Some(ch);
                current.push(ch);
            }
            '(' | '[' | '{' if quote.is_none() => {
                depth += 1;
                current.push(ch);
            }
            ')' | ']' | '}' if quote.is_none() => {
                depth -= 1;
                current.push(ch);
            }
            ',' if quote.is_none() && depth == 0 => {
                args.push(current.trim().to_owned());
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    args.push(current.trim().to_owned());
    args
}

fn call(line: &str) -> Option<(&str, Vec<String>)> {
    let open = line.find('(')?;
    let close = line.rfind(')')?;
    if close <= open {
        return None;
    }
    Some((
        line[..open].trim(),
        split_args(&line[open + 1..close])
            .into_iter()
            .map(|arg| unquote(&arg))
            .collect(),
    ))
}

fn style_values(args: &[String]) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for arg in args {
        let Some((key, value)) = arg.split_once('=') else {
            continue;
        };
        let key = key.trim().trim_start_matches('$').to_ascii_lowercase();
        if !key.is_empty() {
            map.insert(key, unquote(value));
        }
    }
    map
}

fn stereotype(word: &str) -> String {
    let (base, external) = word
        .strip_suffix("_Ext")
        .map_or((word, false), |base| (base, true));
    let mut snake = String::new();
    for (index, ch) in base.chars().enumerate() {
        if ch.is_uppercase() && index > 0 {
            snake.push('_');
        }
        snake.extend(ch.to_lowercase());
    }
    if external {
        format!("<external_{snake}>")
    } else {
        format!("<{snake}>")
    }
}

fn element(word: &str) -> Option<(String, bool, bool)> {
    let (base, external) = word
        .strip_suffix("_Ext")
        .map_or((word, false), |base| (base, true));
    let kind = base.trim_end_matches("Db").trim_end_matches("Queue");
    let technical = match kind {
        "Person" | "System" => false,
        "Container" | "Component" => true,
        _ => return None,
    };
    Some((kind.to_owned(), technical, external))
}

fn element_hue(kind: &str, external: bool) -> usize {
    if external {
        return 2;
    }
    match kind {
        "Person" => 0,
        "System" => 1,
        "Container" => 3,
        "Component" => 4,
        _ => 0,
    }
}

fn boundary_word(word: &str) -> bool {
    word.contains("Boundary")
        || word.starts_with("Deployment_Node")
        || matches!(word, "Node" | "Node_L" | "Node_R")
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
    let header = body[header_index]
        .split_whitespace()
        .next()?
        .to_ascii_lowercase();
    if !matches!(
        header.as_str(),
        "c4context" | "c4container" | "c4component" | "c4dynamic" | "c4deployment"
    ) {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut nodes: Vec<Node> = Vec::new();
    let mut node_index: BTreeMap<String, usize> = BTreeMap::new();
    let mut edges: Vec<Edge> = Vec::new();
    let mut groups: Vec<Group> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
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
        if trimmed.starts_with('}') {
            if let Some(group) = stack.pop() {
                map.groups
                    .entry(groups[group].id.clone())
                    .or_default()
                    .push(line_no);
            }
            continue;
        }
        let Some((word, args)) = call(trimmed) else {
            continue;
        };
        let arg = |index: usize| {
            args.get(index)
                .map(String::as_str)
                .filter(|value| !value.is_empty())
        };
        let Some(id) = arg(0) else {
            continue;
        };
        if boundary_word(word) {
            let label = arg(1).unwrap_or(id);
            let label = arg(2).map_or_else(|| label.to_owned(), |kind| format!("{label} [{kind}]"));
            groups.push(Group {
                id: id.to_owned(),
                label,
                parent: stack.last().map(|&index| groups[index].id.clone()),
                members: Vec::new(),
                metadata: BTreeMap::new(),
            });
            map.groups.entry(id.to_owned()).or_default().push(line_no);
            if trimmed.ends_with('{') {
                stack.push(groups.len() - 1);
            }
            continue;
        }
        if word.starts_with("Rel") || word.starts_with("BiRel") {
            let mut args = args.clone();
            if word == "RelIndex" && !args.is_empty() {
                args.remove(0);
            }
            let arg = |index: usize| {
                args.get(index)
                    .map(String::as_str)
                    .filter(|value| !value.is_empty())
            };
            let Some(from) = arg(0) else {
                continue;
            };
            let Some(to) = arg(1) else {
                continue;
            };
            if !node_index.contains_key(from) || !node_index.contains_key(to) {
                continue;
            }
            let label = match (arg(2), arg(3)) {
                (Some(text), Some(tech)) => Some(format!("{text} [{tech}]")),
                (text, _) => text.map(str::to_owned),
            };
            let original_from = from.to_owned();
            let original_to = to.to_owned();
            let (from, to) = if word == "Rel_Back" {
                (to, from)
            } else {
                (from, to)
            };
            let bidirectional = word.starts_with("BiRel");
            let mut metadata = BTreeMap::new();
            metadata.insert("c4_from".to_owned(), original_from);
            metadata.insert("c4_to".to_owned(), original_to);
            edges.push(Edge {
                from: from.to_owned(),
                to: to.to_owned(),
                label,
                style: EdgeStyle::Solid,
                start: if bidirectional { End::Arrow } else { End::None },
                end: End::Arrow,
                metadata,
            });
            map.edges.push(line_no);
            continue;
        }
        if word == "UpdateElementStyle" {
            if let Some(&index) = node_index.get(id) {
                let styles = style_values(&args[1..]);
                if let Some(hue) = styles
                    .get("bgcolor")
                    .or_else(|| styles.get("fill"))
                    .and_then(|value| color_hue(value))
                {
                    nodes[index]
                        .metadata
                        .insert("c4_hue".to_owned(), hue.to_string());
                }
                if let Some(hue) = styles
                    .get("bordercolor")
                    .or_else(|| styles.get("stroke"))
                    .and_then(|value| color_hue(value))
                {
                    nodes[index]
                        .metadata
                        .insert("c4_stroke_hue".to_owned(), hue.to_string());
                }
            }
            continue;
        }
        if word.starts_with("UpdateRelStyle") {
            let Some(from) = args.first() else {
                continue;
            };
            let Some(to) = args.get(1) else {
                continue;
            };
            let mut styles = BTreeMap::new();
            let mut positional = 0usize;
            for arg in args.iter().skip(2) {
                if let Some((key, value)) = arg.split_once('=') {
                    let key = key.trim().trim_start_matches('$').to_ascii_lowercase();
                    if !key.is_empty() {
                        styles.insert(key, unquote(value));
                    }
                } else {
                    let key = match positional {
                        0 => "textcolor",
                        1 => "linecolor",
                        2 => "offsetx",
                        3 => "offsety",
                        _ => continue,
                    };
                    styles.insert(key.to_owned(), unquote(arg));
                    positional += 1;
                }
            }
            for edge in &mut edges {
                let original_match = edge.metadata.get("c4_from") == Some(from)
                    && edge.metadata.get("c4_to") == Some(to);
                if !original_match && !(edge.from == *from && edge.to == *to) {
                    continue;
                }
                if let Some(hue) = styles
                    .get("textcolor")
                    .or_else(|| styles.get("text"))
                    .and_then(|value| color_hue(value))
                {
                    edge.metadata
                        .insert("c4_text_hue".to_owned(), hue.to_string());
                }
                if let Some(hue) = styles
                    .get("linecolor")
                    .or_else(|| styles.get("line"))
                    .and_then(|value| color_hue(value))
                {
                    edge.metadata
                        .insert("c4_line_hue".to_owned(), hue.to_string());
                }
                if let Some(value) = styles
                    .get("offsetx")
                    .and_then(|value| value.trim().parse::<f64>().ok())
                    .filter(|value| value.is_finite())
                {
                    edge.metadata
                        .insert("c4_offset_x".to_owned(), value.to_string());
                }
                if let Some(value) = styles
                    .get("offsety")
                    .and_then(|value| value.trim().parse::<f64>().ok())
                    .filter(|value| value.is_finite())
                {
                    edge.metadata
                        .insert("c4_offset_y".to_owned(), value.to_string());
                }
            }
            continue;
        }
        if word.starts_with("UpdateLayoutConfig") {
            let mut config = BTreeMap::new();
            let mut positional = 0usize;
            for arg in &args {
                if let Some((key, value)) = arg.split_once('=') {
                    let key = key.trim().trim_start_matches('$').to_ascii_lowercase();
                    if !key.is_empty() {
                        config.insert(key, unquote(value));
                    }
                } else {
                    let key = match positional {
                        0 => "c4shapeinrow",
                        1 => "c4boundaryinrow",
                        _ => continue,
                    };
                    config.insert(key.to_owned(), unquote(arg));
                    positional += 1;
                }
            }
            for (key, metadata_key) in [
                ("c4shapeinrow", "c4_shape_in_row"),
                ("c4boundaryinrow", "c4_boundary_in_row"),
            ] {
                if let Some(value) = config
                    .get(key)
                    .and_then(|value| value.trim().parse::<f64>().ok())
                    .filter(|value| value.is_finite() && *value >= 1.0)
                {
                    metadata.insert(metadata_key.to_owned(), value.to_string());
                }
            }
            continue;
        }
        if let Some((kind, technical, external)) = element(word) {
            let name = arg(1).unwrap_or(id);
            let (tech, descr) = if technical {
                (arg(2), arg(3))
            } else {
                (None, arg(2))
            };
            let mut node_metadata = BTreeMap::new();
            node_metadata.insert("c4_stereotype".to_owned(), stereotype(word));
            node_metadata.insert("c4_name".to_owned(), name.to_owned());
            node_metadata.insert(
                "c4_hue".to_owned(),
                element_hue(&kind, external).to_string(),
            );
            node_metadata.insert("c4_kind".to_owned(), word.to_owned());
            if let Some(tech) = tech {
                node_metadata.insert("c4_tech".to_owned(), tech.to_owned());
            }
            if let Some(descr) = descr {
                node_metadata.insert("c4_descr".to_owned(), descr.to_owned());
            }
            let index = nodes.len();
            nodes.push(Node {
                id: id.to_owned(),
                label: name.to_owned(),
                shape: Shape::Rectangle,
                classes: Vec::new(),
                metadata: node_metadata,
            });
            node_index.insert(id.to_owned(), index);
            map.nodes.entry(id.to_owned()).or_insert(line_no);
            for &group in &stack {
                groups[group].members.push(id.to_owned());
            }
        }
    }
    Some(Scene {
        family: "c4".to_owned(),
        direction: Direction::TopDown,
        title,
        metadata,
        directives,
        nodes,
        edges,
        groups,
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: None,
    })
}
