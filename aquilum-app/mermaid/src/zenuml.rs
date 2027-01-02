//! ZenUML parser: translates ZenUML scripts into the shared Sequence model.

use std::collections::BTreeMap;

use crate::{Scene, SourceMap};

const STARTER: &str = "Client";

enum Open {
    Call {
        callee: String,
        caller: String,
        result: Option<String>,
    },
    Frame,
    Group,
}

#[derive(Default)]
struct Script {
    people: Vec<(String, bool, usize)>,
    out: Vec<String>,
    out_lines: Vec<usize>,
    stack: Vec<Open>,
    starter: Option<String>,
}

impl Script {
    fn person(&mut self, name: &str, actor: bool, line_no: usize) {
        if !name.is_empty() && !self.people.iter().any(|(person, _, _)| person == name) {
            self.people.push((name.to_owned(), actor, line_no));
        }
    }

    fn emit(&mut self, text: String, line_no: usize) {
        self.out.push(text);
        self.out_lines.push(line_no);
    }

    fn current(&mut self, line_no: usize) -> String {
        let caller = self
            .stack
            .iter()
            .rev()
            .find_map(|entry| match entry {
                Open::Call { callee, .. } => Some(callee.clone()),
                _ => None,
            })
            .or_else(|| self.starter.clone())
            .unwrap_or_else(|| STARTER.to_owned());
        if !self.people.iter().any(|(person, _, _)| *person == caller) {
            self.people.insert(0, (caller.clone(), true, line_no));
        }
        caller
    }

    fn close(&mut self, line_no: usize) {
        match self.stack.pop() {
            Some(Open::Call {
                callee,
                caller,
                result: Some(result),
            }) => self.emit(format!("{callee}-->>{caller}: {result}"), line_no),
            Some(Open::Frame) => self.emit("end".to_owned(), line_no),
            _ => {}
        }
    }

    fn call(&mut self, text: &str, opens: bool, line_no: usize) {
        let paren = text.find('(').unwrap_or(text.len());
        let (result, rhs) = match text[..paren].split_once('=') {
            Some((lhs, _)) => (
                lhs.split_whitespace().last().map(str::to_owned),
                text[text.find('=').unwrap_or(0) + 1..].trim(),
            ),
            None => (None, text),
        };
        let caller = self.current(line_no);
        let (callee, message) = match rhs.strip_prefix("new ") {
            Some(created) => (
                created[..created.find('(').unwrap_or(created.len())]
                    .trim()
                    .to_owned(),
                "<create>".to_owned(),
            ),
            None => match rhs[..rhs.find('(').unwrap_or(rhs.len())].rsplit_once('.') {
                Some((target, _)) => (
                    target.trim().to_owned(),
                    rhs[target.len() + 1..].trim().to_owned(),
                ),
                None => (caller.clone(), rhs.to_owned()),
            },
        };
        self.person(&callee, false, line_no);
        self.emit(format!("{caller}->>{callee}: {message}"), line_no);
        if opens {
            self.stack.push(Open::Call {
                callee,
                caller,
                result,
            });
        } else if let Some(result) = result {
            self.emit(format!("{callee}-->>{caller}: {result}"), line_no);
        }
    }

    fn line(&mut self, line: &str, line_no: usize) {
        let opens = line.ends_with('{');
        let line = line.trim_end_matches('{').trim();
        let condition = |line: &str| {
            line.find('(')
                .zip(line.rfind(')'))
                .map_or("", |(open, close)| line[open + 1..close].trim())
                .to_owned()
        };
        let word = line
            .split(|ch: char| !ch.is_alphanumeric() && ch != '@')
            .next()
            .unwrap_or_default();
        let frame = match word {
            "if" => Some(format!("alt {}", condition(line))),
            "else" if line.contains("if") => Some(format!("else {}", condition(line))),
            "else" => Some("else".to_owned()),
            "while" | "for" | "forEach" | "loop" => Some(format!("loop {}", condition(line))),
            "opt" | "par" => Some(word.to_owned()),
            "try" => Some("alt try".to_owned()),
            "catch" => Some(format!("else catch {}", condition(line))),
            "finally" => Some("else finally".to_owned()),
            "critical" => Some(format!("critical {}", condition(line))),
            _ => None,
        };
        if let Some(frame) = frame {
            self.emit(frame, line_no);
            if !frame_continues(word) {
                self.stack.push(Open::Frame);
            }
        } else if word == "group" || word == "section" {
            self.stack.push(Open::Group);
        } else if let Some(name) = line.strip_prefix("@Starter(") {
            let name = name.trim_end_matches(')').trim().to_owned();
            self.person(&name, true, line_no);
            self.starter = Some(name);
        } else if let Some(rest) = line.strip_prefix('@') {
            let words: Vec<&str> = rest
                .split_whitespace()
                .filter(|word| !word.starts_with('#') && !word.starts_with("<<"))
                .collect();
            if let (Some(kind), Some(name)) = (words.first(), words.last()) {
                self.person(name, *kind == "Actor", line_no);
            }
        } else if let Some(value) = line
            .strip_prefix("return ")
            .or_else(|| line.strip_prefix("@return "))
        {
            if let Some(Open::Call { callee, caller, .. }) = self
                .stack
                .iter()
                .rev()
                .find(|entry| matches!(entry, Open::Call { .. }))
            {
                let text = format!("{callee}-->>{caller}: {}", value.trim());
                self.emit(text, line_no);
            }
        } else if let Some((from, rest)) = line.split_once("->") {
            let (to, message) = rest.split_once(':').unwrap_or((rest, ""));
            let (from, to) = (from.trim(), to.trim());
            self.person(from, false, line_no);
            self.person(to, false, line_no);
            self.emit(format!("{from}->>{to}: {}", message.trim()), line_no);
        } else if !line.is_empty() && !line.starts_with("title") {
            self.call(line, opens, line_no);
        }
    }
}

fn frame_continues(word: &str) -> bool {
    matches!(word, "else" | "catch" | "finally")
}

fn script(lines: &[(usize, &str)]) -> Script {
    let mut script = Script::default();
    let mut last_line = 0;
    for &(line_no, raw) in lines {
        last_line = line_no;
        let line = raw.trim().trim_end_matches(';');
        if line.starts_with("//") {
            continue;
        }
        let rest = match line.strip_prefix('}') {
            Some(rest) => {
                let rest = rest.trim();
                if !frame_continues(
                    rest.split(|ch: char| !ch.is_alphanumeric())
                        .next()
                        .unwrap_or_default(),
                ) {
                    script.close(line_no);
                }
                rest
            }
            None => line,
        };
        if !rest.is_empty() {
            script.line(rest, line_no);
        }
    }
    while !script.stack.is_empty() {
        script.close(last_line);
    }
    script
}

pub(crate) fn parse(source: &str) -> Option<Scene> {
    parse_map(source, None)
}

pub(crate) fn parse_with_source(source: &str, map: &mut SourceMap) -> Option<Scene> {
    parse_map(source, Some(map))
}

fn parse_map(source: &str, map: Option<&mut SourceMap>) -> Option<Scene> {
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
                let value = value.trim().trim_matches(['"', '\'']);
                if !key.is_empty() && !value.is_empty() && key != "config" {
                    metadata.insert(key.to_owned(), value.to_owned());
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
    let keyword = body[header_index]
        .split_whitespace()
        .next()?
        .to_ascii_lowercase();
    if !matches!(keyword.as_str(), "zenuml" | "zenuml-beta") {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut script_lines: Vec<(usize, &str)> = Vec::new();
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
            metadata.insert(
                "accTitle".to_owned(),
                rest.trim().trim_matches('"').to_owned(),
            );
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("accDescr:") {
            metadata.insert(
                "accDescr".to_owned(),
                rest.trim().trim_matches('"').to_owned(),
            );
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
            let value = rest.trim().trim_matches('"');
            if !value.is_empty() {
                title = Some(value.to_owned());
            }
            continue;
        }
        script_lines.push((line_no, trimmed));
    }
    let script = script(&script_lines);
    let mut sequence_text = vec!["sequenceDiagram".to_owned()];
    let mut synthetic_lines = vec![start + header_index];
    for (name, actor, line_no) in &script.people {
        sequence_text.push(format!(
            "{} {name}",
            if *actor { "actor" } else { "participant" }
        ));
        synthetic_lines.push(*line_no);
    }
    for (out, line_no) in script.out.iter().zip(&script.out_lines) {
        sequence_text.push(out.clone());
        synthetic_lines.push(*line_no);
    }
    let joined = sequence_text.join("\n");
    let mut synthetic_map = SourceMap::default();
    let mut scene = crate::sequence::parse_with_source(&joined, &mut synthetic_map)?;
    if let Some(map) = map {
        let translate = |line: usize| synthetic_lines.get(line).copied().unwrap_or(line);
        for (id, line) in synthetic_map.nodes {
            map.nodes.insert(id, translate(line));
        }
        map.edges = synthetic_map.edges.into_iter().map(translate).collect();
        map.notes = synthetic_map.notes.into_iter().map(translate).collect();
        map.boxes = synthetic_map.boxes.into_iter().map(translate).collect();
        map.frame_tabs = synthetic_map
            .frame_tabs
            .into_iter()
            .map(|lines| lines.into_iter().map(translate).collect())
            .collect();
        map.activations = synthetic_map
            .activations
            .into_iter()
            .map(|lines| lines.into_iter().map(translate).collect())
            .collect();
    }
    scene.family = "zenuml".to_owned();
    scene.title = title;
    scene.metadata = metadata;
    scene.directives = directives;
    Some(scene)
}
