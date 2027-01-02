//! Railroad grammar parsers (EBNF, ABNF, PEG and IR primitives).

use std::collections::BTreeMap;

use crate::{
    Direction, FamilyModel, Railroad, RailroadExpr, RailroadNotation, RailroadRule, Scene,
    SourceMap,
};

pub(crate) fn parse(source: &str) -> Option<Scene> {
    parse_map(source, &mut SourceMap::default())
}

pub(crate) fn parse_with_source(source: &str, map: &mut SourceMap) -> Option<Scene> {
    parse_map(source, map)
}

fn parse_map(source: &str, map: &mut SourceMap) -> Option<Scene> {
    let (mut metadata, lines) = split_frontmatter(source);
    let header_index = lines.iter().position(|line| {
        let trimmed = line.trim();
        !trimmed.is_empty() && !trimmed.starts_with("%%")
    })?;
    let header = lines[header_index].trim();
    let keyword = header.split_whitespace().next()?.to_ascii_lowercase();
    let notation = match keyword.as_str() {
        "railroad-ebnf" | "railroad-ebnf-beta" => RailroadNotation::Ebnf,
        "railroad-abnf" | "railroad-abnf-beta" => RailroadNotation::Abnf,
        "railroad-peg" | "railroad-peg-beta" => RailroadNotation::Peg,
        "railroad" | "railroad-beta" => RailroadNotation::Ir,
        _ => return None,
    };
    let raw = lines[header_index + 1..].join("\n");
    let stripped = strip_comments(&raw, notation);
    let chars: Vec<char> = stripped.chars().collect();
    let mut pos = 0;
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut rules = Vec::new();
    while pos < chars.len() {
        skip_ws(&chars, &mut pos);
        if pos >= chars.len() {
            break;
        }
        if starts_with(&chars, pos, "%%{") {
            let end = line_end(&chars, pos);
            directives.push(chars[pos..end].iter().collect::<String>().trim().to_owned());
            pos = end;
            continue;
        }
        if keyword_at(&chars, pos, "title") && !line_has_assignment(&chars, pos, notation) {
            let end = line_end(&chars, pos);
            let line: String = chars[pos..end].iter().collect();
            pos = end;
            let rest = line
                .trim_start()
                .strip_prefix("title")
                .unwrap_or_default()
                .trim();
            let value = unquote(rest);
            if !value.is_empty() {
                title = Some(value);
            }
            continue;
        }
        if starts_with(&chars, pos, "accTitle:") {
            let end = line_end(&chars, pos);
            let line: String = chars[pos..end].iter().collect();
            pos = end;
            metadata.insert(
                "accTitle".to_owned(),
                unquote(line.trim_start().trim_start_matches("accTitle:").trim()),
            );
            continue;
        }
        if starts_with(&chars, pos, "accDescr:") {
            let end = line_end(&chars, pos);
            let line: String = chars[pos..end].iter().collect();
            pos = end;
            metadata.insert(
                "accDescr".to_owned(),
                unquote(line.trim_start().trim_start_matches("accDescr:").trim()),
            );
            continue;
        }
        if keyword_at(&chars, pos, "accDescr") {
            let end = line_end(&chars, pos);
            let line: String = chars[pos..end].iter().collect();
            pos = end;
            if line.contains('{') && !line.contains('}') {
                let start = pos;
                while pos < chars.len() && chars[pos] != '}' {
                    pos += 1;
                }
                if pos < chars.len() {
                    pos += 1;
                }
                let mut body: String = chars[start..pos.saturating_sub(1)].iter().collect();
                if let Some(open) = line.find('{') {
                    let mut combined = line[open + 1..].trim().to_owned();
                    if !combined.is_empty() && !body.trim().is_empty() {
                        combined.push('\n');
                    }
                    combined.push_str(body.trim_end());
                    body = combined;
                }
                metadata.insert("accDescr".to_owned(), body.trim().to_owned());
            } else if let Some(open) = line.find('{') {
                let body = line[open + 1..]
                    .trim()
                    .trim_end_matches('}')
                    .trim()
                    .to_owned();
                metadata.insert("accDescr".to_owned(), body);
            }
            continue;
        }
        let start = pos;
        let mut quote = None;
        let mut end = chars.len();
        while pos < chars.len() {
            let ch = chars[pos];
            if let Some(q) = quote {
                if ch == '\\' {
                    pos += 2;
                    continue;
                }
                if ch == q {
                    quote = None;
                }
                pos += 1;
                continue;
            }
            if ch == '"' || ch == '\'' {
                quote = Some(ch);
                pos += 1;
                continue;
            }
            if ch == ';' {
                end = pos;
                pos += 1;
                break;
            }
            pos += 1;
        }
        let text: String = chars[start..end.min(chars.len())].iter().collect();
        let rule = parse_rule(text.trim(), notation)?;
        rules.push(rule);
    }
    let raw_lines: Vec<&str> = source.lines().collect();
    let mut cursor = 0usize;
    for rule in &rules {
        let mut found = None;
        for (index, raw) in raw_lines.iter().enumerate().skip(cursor) {
            let trimmed = raw.trim();
            if let Some(rest) = trimmed.strip_prefix(&rule.name)
                && (rest.is_empty()
                    || rest.starts_with(|ch: char| {
                        ch.is_whitespace() || matches!(ch, '=' | '<' | ':' | '-' | ';')
                    }))
            {
                found = Some(index);
                break;
            }
        }
        let line = found.unwrap_or(cursor);
        map.items.push(line);
        cursor = found.unwrap_or(cursor);
    }
    Some(Scene {
        family: "railroad".to_owned(),
        direction: Direction::TopDown,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Railroad(Railroad { notation, rules })),
    })
}

fn split_frontmatter(source: &str) -> (BTreeMap<String, String>, Vec<&str>) {
    let lines: Vec<&str> = source.lines().collect();
    let mut metadata = BTreeMap::new();
    if lines.first().map(|line| line.trim()) == Some("---")
        && let Some(end) = lines
            .iter()
            .skip(1)
            .position(|line| line.trim() == "---")
            .map(|at| at + 1)
    {
        for line in &lines[1..end] {
            if let Some((key, value)) = line.trim().split_once(':') {
                metadata.insert(key.trim().to_owned(), unquote(value));
            }
        }
        return (metadata, lines[end + 1..].to_vec());
    }
    (metadata, lines)
}

fn strip_comments(text: &str, notation: RailroadNotation) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut pos = 0;
    let mut line_start = true;
    while pos < chars.len() {
        let ch = chars[pos];
        if ch == '\n' {
            out.push('\n');
            pos += 1;
            line_start = true;
            continue;
        }
        if ch.is_whitespace() {
            out.push(ch);
            pos += 1;
            continue;
        }
        if line_start && notation == RailroadNotation::Abnf && ch == ';' {
            while pos < chars.len() && chars[pos] != '\n' {
                pos += 1;
            }
            continue;
        }
        if line_start && ch == '%' && chars.get(pos + 1) == Some(&'%') {
            while pos < chars.len() && chars[pos] != '\n' {
                pos += 1;
            }
            continue;
        }
        if notation == RailroadNotation::Ebnf
            && ((ch == '/' && chars.get(pos + 1) == Some(&'*'))
                || (ch == '(' && chars.get(pos + 1) == Some(&'*')))
        {
            let close = if ch == '/' { ('*', '/') } else { ('*', ')') };
            pos += 2;
            while pos < chars.len() {
                if chars[pos] == '\n' {
                    out.push('\n');
                }
                if chars[pos] == close.0 && chars.get(pos + 1) == Some(&close.1) {
                    pos += 2;
                    break;
                }
                pos += 1;
            }
            line_start = false;
            continue;
        }
        if notation == RailroadNotation::Peg && ch == '#' {
            while pos < chars.len() && chars[pos] != '\n' {
                pos += 1;
            }
            continue;
        }
        if ch == '"' || ch == '\'' {
            let quote = ch;
            out.push(ch);
            pos += 1;
            while pos < chars.len() {
                let c = chars[pos];
                out.push(c);
                pos += 1;
                if c == '\\' && pos < chars.len() {
                    out.push(chars[pos]);
                    pos += 1;
                    continue;
                }
                if c == quote {
                    break;
                }
            }
            line_start = false;
            continue;
        }
        out.push(ch);
        pos += 1;
        line_start = false;
    }
    out
}

fn parse_rule(text: &str, notation: RailroadNotation) -> Option<RailroadRule> {
    let (name, expression) = split_assignment(text, notation)?;
    if name.split_whitespace().count() != 1 {
        return None;
    }
    let chars: Vec<char> = expression.chars().collect();
    let mut pos = 0;
    let expr = match notation {
        RailroadNotation::Ebnf => parse_ebnf_expr(&chars, &mut pos)?,
        RailroadNotation::Abnf => parse_abnf_expr(&chars, &mut pos)?,
        RailroadNotation::Peg => parse_peg_expr(&chars, &mut pos)?,
        RailroadNotation::Ir => parse_ir_expr(&chars, &mut pos)?,
    };
    skip_ws(&chars, &mut pos);
    if pos != chars.len() {
        return None;
    }
    Some(RailroadRule { name, expr })
}

fn split_assignment(text: &str, notation: RailroadNotation) -> Option<(String, String)> {
    let chars: Vec<char> = text.chars().collect();
    let mut quote = None;
    let mut at = 0;
    while at < chars.len() {
        let ch = chars[at];
        if let Some(q) = quote {
            if ch == '\\' {
                at += 2;
                continue;
            }
            if ch == q {
                quote = None;
            }
            at += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
            at += 1;
            continue;
        }
        let op = match notation {
            RailroadNotation::Ebnf => {
                if chars.get(at) == Some(&':')
                    && chars.get(at + 1) == Some(&':')
                    && chars.get(at + 2) == Some(&'=')
                {
                    Some(3)
                } else if ch == '=' {
                    Some(1)
                } else {
                    None
                }
            }
            RailroadNotation::Abnf | RailroadNotation::Ir => (ch == '=').then_some(1),
            RailroadNotation::Peg => (ch == '<' && chars.get(at + 1) == Some(&'-')).then_some(2),
        };
        if let Some(len) = op {
            let name: String = chars[..at].iter().collect();
            let right: String = chars[at + len..].iter().collect();
            let name = name.trim().to_owned();
            let right = right.trim().to_owned();
            return (!name.is_empty() && !right.is_empty()).then_some((name, right));
        }
        at += 1;
    }
    None
}

fn line_end(chars: &[char], pos: usize) -> usize {
    let mut at = pos;
    while at < chars.len() && chars[at] != '\n' {
        at += 1;
    }
    at
}

fn line_has_assignment(chars: &[char], pos: usize, notation: RailroadNotation) -> bool {
    let end = line_end(chars, pos);
    let mut quote = None;
    let mut at = pos;
    while at < end {
        let ch = chars[at];
        if let Some(q) = quote {
            if ch == '\\' {
                at += 2;
                continue;
            }
            if ch == q {
                quote = None;
            }
            at += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
            at += 1;
            continue;
        }
        if ch == '='
            || (notation == RailroadNotation::Peg && ch == '<' && chars.get(at + 1) == Some(&'-'))
        {
            return true;
        }
        at += 1;
    }
    false
}

fn starts_with(chars: &[char], pos: usize, text: &str) -> bool {
    let word: Vec<char> = text.chars().collect();
    pos + word.len() <= chars.len() && chars[pos..pos + word.len()] == word[..]
}

fn keyword_at(chars: &[char], pos: usize, word: &str) -> bool {
    if !starts_with(chars, pos, word) {
        return false;
    }
    let next = pos + word.chars().count();
    chars
        .get(next)
        .is_none_or(|ch| ch.is_whitespace() || matches!(ch, '"' | '\'' | '{' | ':'))
}

fn skip_ws(chars: &[char], pos: &mut usize) {
    while chars.get(*pos).is_some_and(|ch| ch.is_whitespace()) {
        *pos += 1;
    }
}

fn eat(chars: &[char], pos: &mut usize, expected: char) -> bool {
    if chars.get(*pos) == Some(&expected) {
        *pos += 1;
        true
    } else {
        false
    }
}

fn parse_quoted(chars: &[char], pos: &mut usize) -> Option<String> {
    let quote = chars.get(*pos).copied()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    *pos += 1;
    let mut out = String::new();
    while *pos < chars.len() {
        let ch = chars[*pos];
        *pos += 1;
        if ch == quote {
            return Some(out);
        }
        if ch == '\\' {
            let escaped = *chars.get(*pos)?;
            *pos += 1;
            out.push(match escaped {
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                other => other,
            });
        } else {
            out.push(ch);
        }
    }
    None
}

fn unquote(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
    {
        trimmed[1..trimmed.len() - 1].replace("\\\"", "\"")
    } else {
        trimmed.to_owned()
    }
}

fn collapse_sequence(mut items: Vec<RailroadExpr>) -> RailroadExpr {
    if items.len() == 1 {
        items.pop().unwrap()
    } else {
        RailroadExpr::Sequence(items)
    }
}

fn collapse_choice(mut items: Vec<RailroadExpr>) -> RailroadExpr {
    if items.len() == 1 {
        items.pop().unwrap()
    } else {
        RailroadExpr::Choice(items)
    }
}

fn is_ident_start(ch: char) -> bool {
    ch.is_alphabetic() || ch == '_'
}

fn ident_chars(chars: &[char], pos: &mut usize, allow_hyphen: bool) -> String {
    let start = *pos;
    while chars
        .get(*pos)
        .is_some_and(|ch| ch.is_alphanumeric() || *ch == '_' || (allow_hyphen && *ch == '-'))
    {
        *pos += 1;
    }
    chars[start..*pos].iter().collect()
}

// ---- EBNF ----

fn parse_ebnf_expr(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    parse_ebnf_choice(chars, pos)
}

fn parse_ebnf_choice(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    let mut alternatives = vec![parse_ebnf_sequence(chars, pos)?];
    loop {
        skip_ws(chars, pos);
        if eat(chars, pos, '|') {
            alternatives.push(parse_ebnf_sequence(chars, pos)?);
        } else {
            break;
        }
    }
    let mut expr = collapse_choice(alternatives);
    skip_ws(chars, pos);
    if eat(chars, pos, '-') {
        let right = parse_ebnf_choice(chars, pos)?;
        expr = RailroadExpr::Difference {
            left: Box::new(expr),
            right: Box::new(right),
        };
    }
    Some(expr)
}

fn parse_ebnf_sequence(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    let mut items = Vec::new();
    loop {
        skip_ws(chars, pos);
        let Some(ch) = chars.get(*pos).copied() else {
            break;
        };
        if matches!(ch, '|' | ')' | ']' | '}' | '-') {
            break;
        }
        if ch == ',' {
            *pos += 1;
            continue;
        }
        items.push(parse_ebnf_postfix(chars, pos)?);
    }
    (!items.is_empty()).then(|| collapse_sequence(items))
}

fn parse_ebnf_postfix(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    let mut expr = parse_ebnf_primary(chars, pos)?;
    loop {
        skip_ws(chars, pos);
        if eat(chars, pos, '?') {
            expr = RailroadExpr::Optional(Box::new(expr));
        } else if eat(chars, pos, '*') {
            expr = RailroadExpr::ZeroOrMore(Box::new(expr));
        } else if eat(chars, pos, '+') {
            expr = RailroadExpr::OneOrMore(Box::new(expr));
        } else {
            break;
        }
    }
    Some(expr)
}

fn parse_ebnf_primary(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    skip_ws(chars, pos);
    let ch = chars.get(*pos).copied()?;
    match ch {
        '"' | '\'' => Some(RailroadExpr::Terminal(parse_quoted(chars, pos)?)),
        '?' => {
            *pos += 1;
            let mut text = String::new();
            while let Some(&c) = chars.get(*pos) {
                *pos += 1;
                if c == '?' {
                    return Some(RailroadExpr::Special(text.trim().to_owned()));
                }
                text.push(c);
            }
            None
        }
        '(' => {
            *pos += 1;
            let expr = parse_ebnf_choice(chars, pos)?;
            skip_ws(chars, pos);
            eat(chars, pos, ')').then_some(expr)
        }
        '[' => {
            *pos += 1;
            let expr = parse_ebnf_choice(chars, pos)?;
            skip_ws(chars, pos);
            eat(chars, pos, ']').then(|| RailroadExpr::Optional(Box::new(expr)))
        }
        '{' => {
            *pos += 1;
            let expr = parse_ebnf_choice(chars, pos)?;
            skip_ws(chars, pos);
            eat(chars, pos, '}').then(|| RailroadExpr::ZeroOrMore(Box::new(expr)))
        }
        _ if is_ident_start(ch) => Some(RailroadExpr::Nonterminal(ident_chars(chars, pos, false))),
        _ => None,
    }
}

// ---- ABNF ----

fn parse_abnf_expr(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    parse_abnf_choice(chars, pos)
}

fn parse_abnf_choice(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    let mut alternatives = vec![parse_abnf_sequence(chars, pos)?];
    loop {
        skip_ws(chars, pos);
        if eat(chars, pos, '/') {
            alternatives.push(parse_abnf_sequence(chars, pos)?);
        } else {
            break;
        }
    }
    Some(collapse_choice(alternatives))
}

fn parse_abnf_sequence(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    let mut items = Vec::new();
    loop {
        skip_ws(chars, pos);
        match chars.get(*pos).copied() {
            None | Some('/') | Some(')') | Some(']') => break,
            _ => items.push(parse_abnf_primary(chars, pos)?),
        }
    }
    (!items.is_empty()).then(|| collapse_sequence(items))
}

fn parse_abnf_primary(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    skip_ws(chars, pos);
    match chars.get(*pos).copied()? {
        '*' => {
            *pos += 1;
            let max = read_number(chars, pos);
            let expr = parse_abnf_atom(chars, pos)?;
            Some(RailroadExpr::Repeat {
                expr: Box::new(expr),
                min: Some(0),
                max,
            })
        }
        ch if ch.is_ascii_digit() => {
            let min = read_number(chars, pos)?;
            if eat(chars, pos, '*') {
                let max = read_number(chars, pos);
                let expr = parse_abnf_atom(chars, pos)?;
                Some(RailroadExpr::Repeat {
                    expr: Box::new(expr),
                    min: Some(min),
                    max,
                })
            } else {
                let expr = parse_abnf_atom(chars, pos)?;
                Some(RailroadExpr::Repeat {
                    expr: Box::new(expr),
                    min: Some(min),
                    max: Some(min),
                })
            }
        }
        _ => parse_abnf_atom(chars, pos),
    }
}

fn read_number(chars: &[char], pos: &mut usize) -> Option<usize> {
    let start = *pos;
    while chars.get(*pos).is_some_and(char::is_ascii_digit) {
        *pos += 1;
    }
    if start == *pos {
        return None;
    }
    chars[start..*pos]
        .iter()
        .collect::<String>()
        .parse::<usize>()
        .ok()
}

fn parse_abnf_atom(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    skip_ws(chars, pos);
    match chars.get(*pos).copied()? {
        '"' | '\'' => Some(RailroadExpr::Terminal(parse_quoted(chars, pos)?)),
        '%' => {
            let start = *pos;
            *pos += 1;
            let base = chars.get(*pos)?.to_ascii_lowercase();
            if !matches!(base, 'x' | 'd' | 'b') {
                return None;
            }
            *pos += 1;
            let mut count = 0;
            while let Some(&ch) = chars.get(*pos) {
                let range_dash =
                    ch == '-' && chars.get(*pos + 1).is_some_and(char::is_ascii_alphanumeric);
                if ch.is_ascii_alphanumeric() || range_dash {
                    *pos += 1;
                    count += 1;
                } else {
                    break;
                }
            }
            (count > 0)
                .then(|| RailroadExpr::Terminal(chars[start..*pos].iter().collect::<String>()))
        }
        '(' => {
            *pos += 1;
            let expr = parse_abnf_choice(chars, pos)?;
            skip_ws(chars, pos);
            eat(chars, pos, ')').then_some(expr)
        }
        '[' => {
            *pos += 1;
            let expr = parse_abnf_choice(chars, pos)?;
            skip_ws(chars, pos);
            eat(chars, pos, ']').then(|| RailroadExpr::Optional(Box::new(expr)))
        }
        ch if is_ident_start(ch) => Some(RailroadExpr::Nonterminal(ident_chars(chars, pos, true))),
        _ => None,
    }
}

// ---- PEG ----

fn parse_peg_expr(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    parse_peg_choice(chars, pos)
}

fn parse_peg_choice(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    let mut alternatives = vec![parse_peg_sequence(chars, pos)?];
    loop {
        skip_ws(chars, pos);
        if eat(chars, pos, '/') {
            alternatives.push(parse_peg_sequence(chars, pos)?);
        } else {
            break;
        }
    }
    Some(collapse_choice(alternatives))
}

fn parse_peg_sequence(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    let mut items = Vec::new();
    loop {
        skip_ws(chars, pos);
        match chars.get(*pos).copied() {
            None | Some('/') | Some(')') => break,
            _ => items.push(parse_peg_prefix(chars, pos)?),
        }
    }
    (!items.is_empty()).then(|| collapse_sequence(items))
}

fn parse_peg_prefix(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    skip_ws(chars, pos);
    if eat(chars, pos, '&') {
        let expr = parse_peg_prefix(chars, pos)?;
        return Some(RailroadExpr::Predicate {
            positive: true,
            expr: Box::new(expr),
        });
    }
    if eat(chars, pos, '!') {
        let expr = parse_peg_prefix(chars, pos)?;
        return Some(RailroadExpr::Predicate {
            positive: false,
            expr: Box::new(expr),
        });
    }
    parse_peg_suffix(chars, pos)
}

fn parse_peg_suffix(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    let mut expr = parse_peg_primary(chars, pos)?;
    loop {
        skip_ws(chars, pos);
        if eat(chars, pos, '?') {
            expr = RailroadExpr::Optional(Box::new(expr));
        } else if eat(chars, pos, '*') {
            expr = RailroadExpr::ZeroOrMore(Box::new(expr));
        } else if eat(chars, pos, '+') {
            expr = RailroadExpr::OneOrMore(Box::new(expr));
        } else {
            break;
        }
    }
    Some(expr)
}

fn parse_peg_primary(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    skip_ws(chars, pos);
    match chars.get(*pos).copied()? {
        '"' | '\'' => Some(RailroadExpr::Terminal(parse_quoted(chars, pos)?)),
        '(' => {
            *pos += 1;
            let expr = parse_peg_choice(chars, pos)?;
            skip_ws(chars, pos);
            eat(chars, pos, ')').then_some(expr)
        }
        '.' => {
            *pos += 1;
            Some(RailroadExpr::Terminal(".".to_owned()))
        }
        ch if is_ident_start(ch) => Some(RailroadExpr::Nonterminal(ident_chars(chars, pos, false))),
        _ => None,
    }
}

// ---- IR primitives ----

fn parse_ir_expr(chars: &[char], pos: &mut usize) -> Option<RailroadExpr> {
    skip_ws(chars, pos);
    let ch = chars.get(*pos).copied()?;
    if ch == '"' || ch == '\'' {
        return Some(RailroadExpr::Terminal(parse_quoted(chars, pos)?));
    }
    if !is_ident_start(ch) {
        return None;
    }
    let name = ident_chars(chars, pos, true);
    skip_ws(chars, pos);
    if !eat(chars, pos, '(') {
        return Some(RailroadExpr::Nonterminal(name));
    }
    let mut args = Vec::new();
    skip_ws(chars, pos);
    if eat(chars, pos, ')') {
        return ir_call(&name, args);
    }
    loop {
        args.push(parse_ir_expr(chars, pos)?);
        skip_ws(chars, pos);
        if eat(chars, pos, ',') {
            continue;
        }
        if eat(chars, pos, ')') {
            break;
        }
        return None;
    }
    ir_call(&name, args)
}

fn ir_name(expr: RailroadExpr) -> Option<String> {
    match expr {
        RailroadExpr::Terminal(text) | RailroadExpr::Nonterminal(text) => Some(text),
        _ => None,
    }
}

fn ir_call(name: &str, mut args: Vec<RailroadExpr>) -> Option<RailroadExpr> {
    match name {
        "terminal" if args.len() == 1 => {
            Some(RailroadExpr::Terminal(ir_name(args.pop().unwrap())?))
        }
        "nonterminal" if args.len() == 1 => {
            Some(RailroadExpr::Nonterminal(ir_name(args.pop().unwrap())?))
        }
        "special" if args.len() == 1 => Some(RailroadExpr::Special(ir_name(args.pop().unwrap())?)),
        "sequence" => Some(collapse_sequence(args)),
        "choice" => Some(collapse_choice(args)),
        "optional" if args.len() == 1 => {
            Some(RailroadExpr::Optional(Box::new(args.pop().unwrap())))
        }
        "zeroOrMore" if args.len() == 1 => {
            Some(RailroadExpr::ZeroOrMore(Box::new(args.pop().unwrap())))
        }
        "oneOrMore" if args.len() == 1 => {
            Some(RailroadExpr::OneOrMore(Box::new(args.pop().unwrap())))
        }
        _ => None,
    }
}
