use milly_content::markdown::fence::INDENT_LIMIT;
use milly_content::markdown::indent::Indent;
use milly_content::markdown::list as grammar;
use milly_content::markdown::quote as syntax;

use super::{Block, Callout, callout_kind};

pub fn heading(line: &str) -> Option<Block> {
    milly_content::markdown::line::heading(line).map(|(level, marker)| Block::Heading { level, marker })
}

pub fn rule(line: &str) -> bool {
    let indent = Indent::of(line);
    let body = line[indent.bytes..].trim_end();
    let Some(symbol) = body.bytes().next().filter(|c| matches!(c, b'-' | b'*' | b'_')) else { return false };
    indent.columns <= INDENT_LIMIT && body.bytes().filter(|b| *b != b' ').all(|b| b == symbol) && body.bytes().filter(|b| *b == symbol).count() >= 3
}

pub fn underline(line: &str) -> Option<u8> {
    let indent = Indent::of(line);
    let body = line[indent.bytes..].trim_end();
    if indent.columns > INDENT_LIMIT || body.len() < 2 {
        return None;
    }
    if body.bytes().all(|b| b == b'=') {
        Some(1)
    } else if body.bytes().all(|b| b == b'-') {
        Some(2)
    } else {
        None
    }
}

pub fn definition(line: &str) -> Option<Block> {
    line.starts_with(": ").then_some(Block::Definition { marker: 2 })
}

pub fn indented(line: &str) -> bool {
    Indent::of(line).columns > INDENT_LIMIT && !line.trim().is_empty() && grammar::item(line).is_none()
}

pub fn callout(line: &str, marker: usize) -> Option<Block> {
    let found = syntax::callout(line, marker)?;
    let kind = match found.name.as_str() {
        "quote" => Callout::Quote,
        "book" => Callout::Book,
        name => Callout::Typed(callout_kind(name)),
    };
    Some(Block::Callout { range: found.range, kind })
}
