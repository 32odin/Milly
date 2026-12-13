//! Filter expressions for Bases v1.
//!
//! Supports `and`/`or`/`not`, comparisons (`=`, `==`, `!=`, `>`, `>=`, `<`,
//! `<=`), `file.hasTag`, `file.inFolder`, `file.hasLink`, `contains` and
//! frontmatter or `file.*` values.

use std::cmp::Ordering;

use milly_api::{FieldValue, NoteEntry};

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Text(String),
    Number(f64),
    Bool(bool),
    List(Vec<String>),
    Missing,
}

impl Value {
    fn truthy(&self) -> bool {
        match self {
            Value::Text(text) => !text.trim().is_empty(),
            Value::Number(number) => *number != 0.0,
            Value::Bool(value) => *value,
            Value::List(items) => !items.is_empty(),
            Value::Missing => false,
        }
    }

    fn text(&self) -> Option<&str> {
        match self {
            Value::Text(text) => Some(text),
            _ => None,
        }
    }

    fn same(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Text(left), Value::Text(right)) => left == right,
            (Value::Number(left), Value::Number(right)) => left == right,
            (Value::Bool(left), Value::Bool(right)) => left == right,
            (Value::Text(text), Value::Number(number))
            | (Value::Number(number), Value::Text(text)) => {
                text.trim().parse::<f64>().ok() == Some(*number)
            }
            (Value::List(items), Value::Text(text)) => {
                items.iter().any(|item| item.eq_ignore_ascii_case(text))
            }
            (Value::List(left), Value::List(right)) => left == right,
            _ => false,
        }
    }

    pub(crate) fn compare(&self, other: &Value) -> Option<Ordering> {
        match (self, other) {
            (Value::Number(left), Value::Number(right)) => left.partial_cmp(right),
            (Value::Text(left), Value::Text(right)) => {
                Some(left.to_lowercase().cmp(&right.to_lowercase()))
            }
            (Value::Bool(left), Value::Bool(right)) => Some(left.cmp(right)),
            (Value::Text(text), Value::Number(number)) => {
                text.trim().parse::<f64>().ok()?.partial_cmp(number)
            }
            (Value::Number(number), Value::Text(text)) => {
                number.partial_cmp(&text.trim().parse::<f64>().ok()?)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum Filter {
    True,
    All(Vec<Filter>),
    Any(Vec<Filter>),
    Not(Box<Filter>),
    Expr(Expr),
}

impl Filter {
    pub(crate) fn matches(&self, note: &NoteEntry) -> bool {
        match self {
            Filter::True => true,
            Filter::All(items) => items.iter().all(|filter| filter.matches(note)),
            Filter::Any(items) => items.iter().any(|filter| filter.matches(note)),
            Filter::Not(filter) => !filter.matches(note),
            Filter::Expr(expr) => expr.eval(note).truthy(),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum Expr {
    Or(Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Cmp(Box<Expr>, Op, Box<Expr>),
    Value(ValueExpr),
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
}

#[derive(Clone, Debug)]
pub(crate) enum ValueExpr {
    Lit(Value),
    Field(String),
    Call(String, Vec<ValueExpr>),
    Expr(Box<Expr>),
}

impl Expr {
    fn eval(&self, note: &NoteEntry) -> Value {
        match self {
            Expr::Or(left, right) => {
                Value::Bool(left.eval(note).truthy() || right.eval(note).truthy())
            }
            Expr::And(left, right) => {
                Value::Bool(left.eval(note).truthy() && right.eval(note).truthy())
            }
            Expr::Not(inner) => Value::Bool(!inner.eval(note).truthy()),
            Expr::Cmp(left, op, right) => {
                let (left, right) = (left.eval(note), right.eval(note));
                let result = match op {
                    Op::Eq => left.same(&right),
                    Op::Ne => !left.same(&right),
                    Op::Gt => left.compare(&right) == Some(Ordering::Greater),
                    Op::Ge => matches!(
                        left.compare(&right),
                        Some(Ordering::Greater | Ordering::Equal)
                    ),
                    Op::Lt => left.compare(&right) == Some(Ordering::Less),
                    Op::Le => {
                        matches!(left.compare(&right), Some(Ordering::Less | Ordering::Equal))
                    }
                };
                Value::Bool(result)
            }
            Expr::Value(value) => value.eval(note),
        }
    }
}

impl ValueExpr {
    fn eval(&self, note: &NoteEntry) -> Value {
        match self {
            ValueExpr::Lit(value) => value.clone(),
            ValueExpr::Field(name) => value_of(note, name),
            ValueExpr::Call(name, args) => call(note, name, args),
            ValueExpr::Expr(expr) => expr.eval(note),
        }
    }
}

pub(crate) fn value_of(note: &NoteEntry, name: &str) -> Value {
    let name = name.strip_prefix("note.").unwrap_or(name);
    match name.to_ascii_lowercase().as_str() {
        "file.name" => Value::Text(note.title.clone()),
        "file.path" => Value::Text(note.path.clone()),
        "file.folder" => Value::Text(folder(&note.path)),
        "file.tags" | "tags" => tags(note),
        _ => note
            .fields
            .iter()
            .find(|field| field.key.eq_ignore_ascii_case(name))
            .map(|field| match &field.value {
                FieldValue::Text(text) => Value::Text(text.clone()),
                FieldValue::Number(number) => Value::Number(*number),
                FieldValue::Bool(value) => Value::Bool(*value),
                FieldValue::List(items) => Value::List(items.clone()),
            })
            .unwrap_or(Value::Missing),
    }
}

fn tags(note: &NoteEntry) -> Value {
    note.fields
        .iter()
        .find(|field| field.key.eq_ignore_ascii_case("tags"))
        .map(|field| match &field.value {
            FieldValue::List(items) => Value::List(items.clone()),
            FieldValue::Text(text) => Value::List(
                text.split([',', ' '])
                    .map(|tag| tag.trim().trim_start_matches('#'))
                    .filter(|tag| !tag.is_empty())
                    .map(str::to_owned)
                    .collect(),
            ),
            _ => Value::Missing,
        })
        .unwrap_or(Value::Missing)
}

fn call(note: &NoteEntry, name: &str, args: &[ValueExpr]) -> Value {
    let arg = |at: usize| {
        args.get(at)
            .map(|value| value.eval(note))
            .unwrap_or(Value::Missing)
    };
    match name.to_ascii_lowercase().as_str() {
        "file.hastag" => {
            let wanted = arg(0);
            let Some(wanted) = wanted.text() else {
                return Value::Bool(false);
            };
            match tags(note) {
                Value::List(items) => Value::Bool(items.iter().any(|tag| tag_matches(tag, wanted))),
                _ => Value::Bool(false),
            }
        }
        "file.infolder" => {
            let wanted = arg(0);
            let folder = folder(&note.path);
            Value::Bool(wanted.text().is_some_and(|wanted| {
                folder.eq_ignore_ascii_case(wanted.trim_matches('/'))
                    || folder
                        .to_lowercase()
                        .starts_with(&format!("{}/", wanted.trim_matches('/').to_lowercase()))
            }))
        }
        "file.haslink" => Value::Bool(false),
        "contains" => {
            let (haystack, needle) = (arg(0), arg(1));
            let result = match (&haystack, &needle) {
                (Value::List(items), Value::Text(needle)) => {
                    items.iter().any(|item| item.eq_ignore_ascii_case(needle))
                }
                (Value::Text(text), Value::Text(needle)) => {
                    text.to_lowercase().contains(&needle.to_lowercase())
                }
                _ => false,
            };
            Value::Bool(result)
        }
        "startswith" => {
            let (text, prefix) = (arg(0), arg(1));
            Value::Bool(
                matches!((text.text(), prefix.text()), (Some(text), Some(prefix)) if text.to_lowercase().starts_with(&prefix.to_lowercase())),
            )
        }
        "endswith" => {
            let (text, suffix) = (arg(0), arg(1));
            Value::Bool(
                matches!((text.text(), suffix.text()), (Some(text), Some(suffix)) if text.to_lowercase().ends_with(&suffix.to_lowercase())),
            )
        }
        _ => Value::Missing,
    }
}

fn tag_matches(tag: &str, wanted: &str) -> bool {
    let tag = tag.trim_start_matches('#').to_lowercase();
    let wanted = wanted.trim_start_matches('#').to_lowercase();
    tag == wanted || tag.starts_with(&format!("{wanted}/"))
}

pub(crate) fn folder(path: &str) -> String {
    path.rsplit_once('/')
        .map_or(String::new(), |(folder, _)| folder.to_owned())
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Ident(String),
    Str(String),
    Num(f64),
    Bool(bool),
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
    And,
    Or,
    Not,
    LParen,
    RParen,
    Comma,
}

pub(crate) fn parse(source: &str) -> Option<Filter> {
    let tokens = tokens(source)?;
    let mut parser = Parser { tokens, at: 0 };
    let expr = parser.or()?;
    (parser.at == parser.tokens.len()).then_some(Filter::Expr(expr))
}

fn tokens(source: &str) -> Option<Vec<Token>> {
    let mut tokens = Vec::new();
    let mut chars = source.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            ch if ch.is_whitespace() => {}
            '(' => tokens.push(Token::LParen),
            ')' => tokens.push(Token::RParen),
            ',' => tokens.push(Token::Comma),
            '"' | '\'' => {
                let quote = ch;
                let mut text = String::new();
                loop {
                    match chars.next()? {
                        '\\' => text.push(chars.next()?),
                        ch if ch == quote => break,
                        ch => text.push(ch),
                    }
                }
                tokens.push(Token::Str(text));
            }
            '=' => {
                if chars.peek() == Some(&'=') {
                    chars.next();
                }
                tokens.push(Token::Eq);
            }
            '!' => {
                if chars.next()? != '=' {
                    return None;
                }
                tokens.push(Token::Ne);
            }
            '>' => {
                if chars.peek() == Some(&'=') {
                    chars.next();
                    tokens.push(Token::Ge);
                } else {
                    tokens.push(Token::Gt);
                }
            }
            '<' => {
                if chars.peek() == Some(&'=') {
                    chars.next();
                    tokens.push(Token::Le);
                } else {
                    tokens.push(Token::Lt);
                }
            }
            '-' if chars.peek().is_some_and(|ch| ch.is_ascii_digit()) => {
                tokens.push(Token::Num(number(&mut chars, '-')?));
            }
            ch if ch.is_ascii_digit() => {
                tokens.push(Token::Num(number(&mut chars, ch)?));
            }
            ch if ch.is_alphanumeric() || ch == '_' || ch == '.' => {
                let mut word = ch.to_string();
                while let Some(ch) = chars
                    .peek()
                    .copied()
                    .filter(|ch| ch.is_alphanumeric() || *ch == '_' || *ch == '.' || *ch == '-')
                {
                    word.push(ch);
                    chars.next();
                }
                tokens.push(match word.to_ascii_lowercase().as_str() {
                    "and" => Token::And,
                    "or" => Token::Or,
                    "not" => Token::Not,
                    "true" => Token::Bool(true),
                    "false" => Token::Bool(false),
                    _ => Token::Ident(word),
                });
            }
            _ => return None,
        }
    }
    Some(tokens)
}

fn number(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, first: char) -> Option<f64> {
    let mut text = first.to_string();
    while let Some(ch) = chars
        .peek()
        .copied()
        .filter(|ch| ch.is_ascii_digit() || *ch == '.')
    {
        text.push(ch);
        chars.next();
    }
    text.parse().ok()
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.at).cloned();
        self.at += usize::from(token.is_some());
        token
    }

    fn or(&mut self) -> Option<Expr> {
        let mut left = self.and()?;
        while matches!(self.peek(), Some(Token::Or)) {
            self.next();
            left = Expr::Or(Box::new(left), Box::new(self.and()?));
        }
        Some(left)
    }

    fn and(&mut self) -> Option<Expr> {
        let mut left = self.unary()?;
        while matches!(self.peek(), Some(Token::And)) {
            self.next();
            left = Expr::And(Box::new(left), Box::new(self.unary()?));
        }
        Some(left)
    }

    fn unary(&mut self) -> Option<Expr> {
        if matches!(self.peek(), Some(Token::Not)) {
            self.next();
            return Some(Expr::Not(Box::new(self.unary()?)));
        }
        let left = self.primary()?;
        let op = match self.peek() {
            Some(Token::Eq) => Op::Eq,
            Some(Token::Ne) => Op::Ne,
            Some(Token::Gt) => Op::Gt,
            Some(Token::Ge) => Op::Ge,
            Some(Token::Lt) => Op::Lt,
            Some(Token::Le) => Op::Le,
            _ => return Some(Expr::Value(left)),
        };
        self.next();
        Some(Expr::Cmp(
            Box::new(Expr::Value(left)),
            op,
            Box::new(Expr::Value(self.primary()?)),
        ))
    }

    fn primary(&mut self) -> Option<ValueExpr> {
        match self.next()? {
            Token::Str(text) => Some(ValueExpr::Lit(Value::Text(text))),
            Token::Num(number) => Some(ValueExpr::Lit(Value::Number(number))),
            Token::Bool(value) => Some(ValueExpr::Lit(Value::Bool(value))),
            Token::Ident(name) => {
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.next();
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        loop {
                            args.push(self.primary()?);
                            if matches!(self.peek(), Some(Token::Comma)) {
                                self.next();
                            } else {
                                break;
                            }
                        }
                    }
                    (self.next() == Some(Token::RParen)).then_some(ValueExpr::Call(name, args))
                } else {
                    Some(ValueExpr::Field(name))
                }
            }
            Token::LParen => {
                let expr = self.or()?;
                (self.next() == Some(Token::RParen)).then(|| ValueExpr::Expr(Box::new(expr)))
            }
            _ => None,
        }
    }
}
