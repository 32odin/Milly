use serde_json::Value;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldKind {
    Text,
    Number,
    Bool,
    List,
    Date,
    Link,
}

impl FieldKind {
    pub fn stored(self) -> i64 {
        match self {
            FieldKind::Text => 0,
            FieldKind::Number => 1,
            FieldKind::Bool => 2,
            FieldKind::List => 3,
            FieldKind::Date => 4,
            FieldKind::Link => 5,
        }
    }

    pub fn from_stored(stored: i64) -> Self {
        match stored {
            1 => FieldKind::Number,
            2 => FieldKind::Bool,
            3 => FieldKind::List,
            4 => FieldKind::Date,
            5 => FieldKind::Link,
            _ => FieldKind::Text,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Field {
    pub key: String,
    pub kind: FieldKind,
    pub text: String,
    pub items: Vec<String>,
}

impl Field {
    pub fn scalar(key: String, text: String) -> Self {
        let kind = scalar_kind(&text);
        Self {
            key,
            kind,
            text,
            items: Vec::new(),
        }
    }

    pub fn list(key: String, items: Vec<String>) -> Self {
        Self {
            key,
            kind: FieldKind::List,
            text: items.join(", "),
            items,
        }
    }

    pub fn stored(key: String, kind: FieldKind, text: String, items: Option<String>) -> Self {
        let items = items
            .and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok())
            .unwrap_or_default();
        Self {
            key,
            kind,
            text,
            items,
        }
    }

    pub fn push_item(&mut self, item: String) -> bool {
        if self.kind != FieldKind::List {
            if !self.text.trim().is_empty() {
                return false;
            }
            self.kind = FieldKind::List;
        }
        self.items.push(item);
        self.text = self.items.join(", ");
        true
    }

    pub fn json(&self) -> Value {
        match self.kind {
            FieldKind::List => Value::Array(
                self.items
                    .iter()
                    .cloned()
                    .map(Value::String)
                    .collect::<Vec<_>>(),
            ),
            _ => Value::String(self.text.clone()),
        }
    }
}

fn scalar_kind(text: &str) -> FieldKind {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return FieldKind::Text;
    }
    if trimmed.eq_ignore_ascii_case("true") || trimmed.eq_ignore_ascii_case("false") {
        return FieldKind::Bool;
    }
    if is_date(trimmed) {
        return FieldKind::Date;
    }
    if is_link(trimmed) {
        return FieldKind::Link;
    }
    if starts_like_number(trimmed) && trimmed.parse::<f64>().is_ok() {
        return FieldKind::Number;
    }
    FieldKind::Text
}

/// ISO date or date-time (`2026-08-31`, `2026-08-31T19:30`, `2026-08-31 19:30`).
fn is_date(text: &str) -> bool {
    let (date, rest) = text.split_at_checked(10).unwrap_or((text, ""));
    let bytes = date.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let number = |range: std::ops::Range<usize>| date[range].parse::<u32>().ok();
    let (Some(year), Some(month), Some(day)) = (number(0..4), number(5..7), number(8..10)) else {
        return false;
    };
    if year == 0 || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return false;
    }
    if rest.is_empty() {
        return true;
    }
    let time = rest
        .strip_prefix(['T', ' '])
        .unwrap_or(rest);
    let clock = time.split([':', '-', '+', '.']).collect::<Vec<_>>();
    clock.len() >= 2
        && clock[0].parse::<u32>().is_ok_and(|hour| hour < 24)
        && clock[1].parse::<u32>().is_ok_and(|minute| minute < 60)
}

fn is_link(text: &str) -> bool {
    text.starts_with("[[") && text.ends_with("]]") && text.len() > 4
}

fn starts_like_number(trimmed: &str) -> bool {
    trimmed
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_digit() || first == '-' || first == '+')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_kinds_round_trip() {
        for kind in [
            FieldKind::Text,
            FieldKind::Number,
            FieldKind::Bool,
            FieldKind::List,
            FieldKind::Date,
            FieldKind::Link,
        ] {
            assert_eq!(FieldKind::from_stored(kind.stored()), kind);
        }
    }
}

pub fn lower(text: &str) -> String {
    text.trim().to_lowercase()
}
