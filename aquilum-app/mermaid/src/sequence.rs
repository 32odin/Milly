//! Sequence diagram parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{
    Direction, FamilyModel, Scene, Sequence, SequenceArrow, SequenceBox, SequenceEvent,
    SequenceNotePlacement, SequenceParticipant, SourceMap,
};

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

fn box_hue(name: &str) -> Option<usize> {
    Some(match name.to_ascii_lowercase().as_str() {
        "aqua" | "cyan" | "teal" | "turquoise" => 1,
        "purple" | "violet" | "magenta" => 4,
        "green" | "lime" => 3,
        "red" | "crimson" | "pink" => 5,
        "orange" | "yellow" | "gold" | "amber" => 2,
        "blue" | "navy" => 0,
        _ => return None,
    })
}

fn fmt_number(value: f64) -> String {
    if (value - value.round()).abs() < 1e-9 {
        format!("{value:.0}")
    } else {
        let text = format!("{value:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

fn ensure_participant(
    participants: &mut Vec<SequenceParticipant>,
    ids: &mut BTreeMap<String, usize>,
    raw: &str,
    actor: bool,
    boxes: &mut [SequenceBox],
    active_box: Option<usize>,
) -> usize {
    let id = unquote(raw.trim());
    if let Some(&index) = ids.get(&id) {
        if active_box.is_some() && participants[index].box_index.is_none() {
            participants[index].box_index = active_box;
        }
        if let Some(box_index) = participants[index].box_index
            && !boxes[box_index].participants.contains(&index)
        {
            boxes[box_index].participants.push(index);
        }
        return index;
    }
    let index = participants.len();
    participants.push(SequenceParticipant {
        id: id.clone(),
        label: id.clone(),
        actor,
        box_index: active_box,
    });
    ids.insert(id, index);
    if let Some(box_index) = active_box {
        boxes[box_index].participants.push(index);
    }
    index
}

struct SourceLine<'a> {
    line: usize,
    map: &'a mut SourceMap,
}

fn declare_participant(
    rest: &str,
    actor: bool,
    participants: &mut Vec<SequenceParticipant>,
    ids: &mut BTreeMap<String, usize>,
    boxes: &mut [SequenceBox],
    active_box: Option<usize>,
    source: &mut SourceLine<'_>,
) {
    let rest = rest.trim();
    if rest.is_empty() {
        return;
    }
    let (id_part, label) = if let Some((id, label)) = rest.rsplit_once(" as ") {
        (id.trim(), unquote(label.trim()))
    } else {
        let id = unquote(rest);
        (rest, id.clone())
    };
    let id = unquote(id_part);
    let index = ensure_participant(participants, ids, &id, actor, boxes, active_box);
    participants[index].label = label;
    participants[index].actor = actor;
    source
        .map
        .nodes
        .insert(participants[index].id.clone(), source.line);
}

fn parse_message(
    line: &str,
    participants: &mut Vec<SequenceParticipant>,
    ids: &mut BTreeMap<String, usize>,
    boxes: &mut [SequenceBox],
    active_box: Option<usize>,
    source: &mut SourceLine<'_>,
) -> Option<SequenceEvent> {
    const OPS: [(&str, bool, SequenceArrow); 11] = [
        ("<<-->>", true, SequenceArrow::Arrow),
        ("<<->>", false, SequenceArrow::Arrow),
        ("-->>", true, SequenceArrow::Arrow),
        ("->>", false, SequenceArrow::Arrow),
        ("-->", true, SequenceArrow::Arrow),
        ("->", false, SequenceArrow::Arrow),
        ("--x", true, SequenceArrow::Cross),
        ("-x", false, SequenceArrow::Cross),
        ("--)", true, SequenceArrow::Open),
        ("-)", false, SequenceArrow::Open),
        ("--", true, SequenceArrow::Arrow),
    ];
    let mut best: Option<(usize, &str, bool, SequenceArrow)> = None;
    for (op, dotted, arrow) in OPS {
        if let Some(at) = line.find(op) {
            let better = match best {
                None => true,
                Some((old_at, old_op, _, _)) => {
                    at < old_at || (at == old_at && op.len() > old_op.len())
                }
            };
            if better {
                best = Some((at, op, dotted, arrow));
            }
        }
    }
    let (at, _, dotted, arrow) = best?;
    let left = line[..at].trim();
    let right = line[at..].trim_start();
    let right = right
        .strip_prefix("<<-->>")
        .or_else(|| right.strip_prefix("<<->>"))
        .or_else(|| right.strip_prefix("-->>"))
        .or_else(|| right.strip_prefix("->>"))
        .or_else(|| right.strip_prefix("-->"))
        .or_else(|| right.strip_prefix("->"))
        .or_else(|| right.strip_prefix("--x"))
        .or_else(|| right.strip_prefix("-x"))
        .or_else(|| right.strip_prefix("--)"))
        .or_else(|| right.strip_prefix("-)"))
        .or_else(|| right.strip_prefix("--"))
        .unwrap_or(right)
        .trim_start();
    let (target, text) = right
        .split_once(':')
        .map_or((right.trim(), ""), |(target, text)| {
            (target.trim(), text.trim())
        });
    let mut target = target.trim();
    let mut activate = None;
    if let Some(rest) = target.strip_prefix('+') {
        activate = Some(true);
        target = rest.trim();
    } else if let Some(rest) = target.strip_prefix('-') {
        activate = Some(false);
        target = rest.trim();
    }
    let from_id = unquote(left);
    let to_id = unquote(target);
    if from_id.is_empty() || to_id.is_empty() {
        return None;
    }
    let from = ensure_participant(participants, ids, &from_id, false, boxes, active_box);
    let to = ensure_participant(participants, ids, &to_id, false, boxes, active_box);
    source
        .map
        .nodes
        .entry(participants[from].id.clone())
        .or_insert(source.line);
    source
        .map
        .nodes
        .entry(participants[to].id.clone())
        .or_insert(source.line);
    Some(SequenceEvent::Message {
        from,
        to,
        text: text.to_owned(),
        dotted,
        arrow,
        activate,
        number: None,
    })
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
    let keyword = body[header_index]
        .split_whitespace()
        .next()?
        .to_ascii_lowercase();
    if !matches!(keyword.as_str(), "sequencediagram" | "sequencediagram-v2") {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut participants: Vec<SequenceParticipant> = Vec::new();
    let mut ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut boxes: Vec<SequenceBox> = Vec::new();
    let mut events: Vec<SequenceEvent> = Vec::new();
    let mut active_box: Option<usize> = None;
    let mut autonumber: Option<(f64, f64)> = None;
    let mut next_number = 1.0f64;
    let mut frame_stack: Vec<String> = Vec::new();
    let mut frame_lines: Vec<(usize, Vec<usize>)> = Vec::new();
    let mut active_lines: Vec<Vec<usize>> = Vec::new();
    for (offset, line) in body[header_index + 1..].iter().enumerate() {
        let line_no = start + header_index + 1 + offset;
        let mut source = SourceLine {
            line: line_no,
            map: &mut *map,
        };
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("%%") {
            if trimmed.starts_with("%%{") {
                directives.push(trimmed.to_owned());
            }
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
        if trimmed == "autonumber" || trimmed.starts_with("autonumber ") {
            let rest = trimmed["autonumber".len()..].trim();
            if rest.eq_ignore_ascii_case("off") {
                autonumber = None;
            } else {
                let mut parts = rest.split_whitespace();
                let first = parts
                    .next()
                    .and_then(|value| value.parse::<f64>().ok())
                    .unwrap_or(1.0);
                let step = parts
                    .next()
                    .and_then(|value| value.parse::<f64>().ok())
                    .filter(|value| *value != 0.0)
                    .unwrap_or(1.0);
                autonumber = Some((first, step));
                next_number = first;
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("box ") {
            let rest = rest.trim();
            let (hue, title) = match rest.split_once(char::is_whitespace) {
                Some((first, title)) if !title.trim().is_empty() => {
                    if let Some(hue) = box_hue(first) {
                        (hue, unquote(title.trim()))
                    } else {
                        (boxes.len() % 6, unquote(rest))
                    }
                }
                _ => (boxes.len() % 6, unquote(rest)),
            };
            boxes.push(SequenceBox {
                title,
                hue,
                participants: Vec::new(),
            });
            source.map.boxes.push(line_no);
            active_box = Some(boxes.len() - 1);
            continue;
        }
        if trimmed == "end" {
            if active_box.is_some() && frame_stack.is_empty() {
                active_box = None;
            } else if frame_stack.pop().is_some() {
                events.push(SequenceEvent::FrameEnd);
                if let Some((_, lines)) = frame_lines.pop() {
                    source.map.frame_tabs.push(lines);
                }
            }
            continue;
        }
        let declaration = trimmed
            .strip_prefix("create participant ")
            .or_else(|| trimmed.strip_prefix("create actor "))
            .or_else(|| trimmed.strip_prefix("participant "))
            .or_else(|| trimmed.strip_prefix("actor "))
            .map(|rest| {
                (
                    rest,
                    trimmed.starts_with("actor ") || trimmed.starts_with("create actor "),
                )
            });
        if let Some((rest, actor)) = declaration {
            declare_participant(
                rest,
                actor,
                &mut participants,
                &mut ids,
                &mut boxes,
                active_box,
                &mut source,
            );
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("activate ")
            .or_else(|| trimmed.strip_prefix("deactivate "))
        {
            let activate = trimmed.starts_with("activate ");
            let index = ensure_participant(
                &mut participants,
                &mut ids,
                rest.trim(),
                false,
                &mut boxes,
                active_box,
            );
            if active_lines.len() < participants.len() {
                active_lines.resize_with(participants.len(), Vec::new);
            }
            if activate {
                active_lines[index].push(line_no);
            } else if let Some(start) = active_lines[index].pop() {
                source.map.activations.push(vec![start, line_no]);
            }
            events.push(SequenceEvent::Activation {
                participant: index,
                activate,
            });
            continue;
        }
        if trimmed.to_ascii_lowercase().starts_with("note ") {
            let rest = trimmed[5..].trim();
            let lower = rest.to_ascii_lowercase();
            let (placement, tail) = if lower.starts_with("right of ") {
                (SequenceNotePlacement::Right, &rest[9..])
            } else if lower.starts_with("left of ") {
                (SequenceNotePlacement::Left, &rest[8..])
            } else if lower.starts_with("over ") {
                (SequenceNotePlacement::Over, &rest[5..])
            } else {
                continue;
            };
            let Some((anchors, text)) = tail.split_once(':') else {
                continue;
            };
            let text = unquote(text.trim());
            let mut note_participants = Vec::new();
            for anchor in anchors.split(',') {
                let id = unquote(anchor.trim());
                if id.is_empty() {
                    continue;
                }
                let index = ids.get(&id).copied().unwrap_or_else(|| {
                    ensure_participant(
                        &mut participants,
                        &mut ids,
                        &id,
                        false,
                        &mut boxes,
                        active_box,
                    )
                });
                note_participants.push(index);
            }
            if note_participants.is_empty() || text.is_empty() {
                continue;
            }
            events.push(SequenceEvent::Note {
                placement,
                participants: note_participants,
                text,
            });
            source.map.notes.push(line_no);
            continue;
        }
        let frame_kind = ["loop", "alt", "opt", "par", "critical", "break", "rect"]
            .into_iter()
            .find(|kind| {
                trimmed == *kind
                    || trimmed
                        .strip_prefix(kind)
                        .is_some_and(|rest| rest.starts_with(char::is_whitespace))
            });
        if let Some(kind) = frame_kind {
            let label = trimmed[kind.len()..].trim();
            frame_stack.push(kind.to_owned());
            frame_lines.push((line_no, vec![line_no]));
            events.push(SequenceEvent::FrameStart {
                kind: kind.to_owned(),
                label: unquote(label),
            });
            continue;
        }
        let divider = ["else", "and", "option"].into_iter().find(|word| {
            trimmed == *word
                || trimmed
                    .strip_prefix(word)
                    .is_some_and(|rest| rest.starts_with(char::is_whitespace))
        });
        if let Some(word) = divider
            && !frame_stack.is_empty()
        {
            let label = trimmed[word.len()..].trim();
            if let Some((_, lines)) = frame_lines.last_mut() {
                lines.push(line_no);
            }
            events.push(SequenceEvent::FrameDivider {
                word: word.to_owned(),
                label: unquote(label),
            });
            continue;
        }
        if let Some(mut message) = parse_message(
            trimmed,
            &mut participants,
            &mut ids,
            &mut boxes,
            active_box,
            &mut source,
        ) {
            if let SequenceEvent::Message { number, .. } = &mut message
                && let Some((_, step)) = autonumber
            {
                *number = Some(fmt_number(next_number));
                next_number += step;
            }
            if let SequenceEvent::Message {
                to,
                activate: Some(flag),
                ..
            } = &message
            {
                if active_lines.len() < participants.len() {
                    active_lines.resize_with(participants.len(), Vec::new);
                }
                if *flag {
                    active_lines[*to].push(line_no);
                } else if let Some(start) = active_lines[*to].pop() {
                    source.map.activations.push(vec![start, line_no]);
                }
            }
            events.push(message);
            source.map.edges.push(line_no);
        }
    }
    while let Some((_, lines)) = frame_lines.pop() {
        map.frame_tabs.push(lines);
    }
    if active_lines.len() < participants.len() {
        active_lines.resize_with(participants.len(), Vec::new);
    }
    for stack in &active_lines {
        for &start in stack {
            map.activations.push(vec![start]);
        }
    }
    Some(Scene {
        family: "sequence".to_owned(),
        direction: Direction::TopDown,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Sequence(Sequence {
            participants,
            boxes,
            events,
        })),
    })
}
