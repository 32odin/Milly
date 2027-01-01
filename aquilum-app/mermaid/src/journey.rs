//! User Journey diagram parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{Direction, FamilyModel, Journey, JourneyStep, Scene, SourceMap};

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
    if keyword != "journey" {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut sections: Vec<String> = Vec::new();
    let mut actors: Vec<String> = Vec::new();
    let mut steps: Vec<JourneyStep> = Vec::new();
    let mut current_section: Option<usize> = None;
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
        if let Some(rest) = trimmed.strip_prefix("title ") {
            let value = unquote(rest.trim());
            if !value.is_empty() {
                title = Some(value);
            }
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("section ")
            .or_else(|| trimmed.strip_prefix("section:"))
        {
            let value = unquote(rest.trim());
            if !value.is_empty() {
                sections.push(value);
                map.sections.push(line_no);
                current_section = Some(sections.len() - 1);
            }
            continue;
        }
        let Some((name, rest)) = trimmed.split_once(':') else {
            continue;
        };
        let name = unquote(name.trim());
        let mut parts = rest.splitn(2, ':');
        let score = parts
            .next()
            .and_then(|raw| raw.trim().parse::<f64>().ok())
            .filter(|score| score.is_finite())
            .unwrap_or(3.0)
            .clamp(1.0, 5.0);
        let mut step_actors = Vec::new();
        if let Some(list) = parts.next() {
            for actor in list.split(',') {
                let actor = unquote(actor.trim());
                if actor.is_empty() {
                    continue;
                }
                let index = match actors.iter().position(|known| known == &actor) {
                    Some(index) => index,
                    None => {
                        actors.push(actor);
                        actors.len() - 1
                    }
                };
                if !step_actors.contains(&index) {
                    step_actors.push(index);
                }
            }
        }
        if !name.is_empty() {
            steps.push(JourneyStep {
                name,
                score,
                actors: step_actors,
                section: current_section,
            });
            map.items.push(line_no);
        }
    }
    Some(Scene {
        family: "journey".to_owned(),
        direction: Direction::LeftRight,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Journey(Journey {
            sections,
            actors,
            steps,
        })),
    })
}

fn unquote(text: &str) -> String {
    let text = text.trim();
    if text.len() >= 2
        && ((text.starts_with('"') && text.ends_with('"'))
            || (text.starts_with('\'') && text.ends_with('\'')))
    {
        text[1..text.len() - 1].to_owned()
    } else {
        text.to_owned()
    }
}
