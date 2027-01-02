//! Filter and formula expressions for Bases.
//!
//! Supports `and`/`or`/`not`, comparisons (`=`, `==`, `!=`, `>`, `>=`, `<`,
//! `<=`), arithmetic (`+`, `-`, `*`, `/`, `%`), `if`, string helpers,
//! `file.hasTag`, `file.inFolder`, `file.hasLink`, date helpers and frontmatter,
//! `file.*` and `formula.*` values.

use std::cmp::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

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
    pub(crate) fn truthy(&self) -> bool {
        match self {
            Value::Text(text) => !text.trim().is_empty(),
            Value::Number(number) => *number != 0.0,
            Value::Bool(value) => *value,
            Value::List(items) => !items.is_empty(),
            Value::Missing => false,
        }
    }

    pub(crate) fn text(&self) -> Option<&str> {
        match self {
            Value::Text(text) => Some(text),
            _ => None,
        }
    }

    pub(crate) fn is_missing(&self) -> bool {
        matches!(self, Value::Missing)
    }

    pub(crate) fn as_number(&self) -> Option<f64> {
        match self {
            Value::Number(number) if number.is_finite() => Some(*number),
            Value::Text(text) => text
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|number| number.is_finite()),
            _ => None,
        }
    }

    pub(crate) fn display(&self) -> String {
        match self {
            Value::Text(text) => text.clone(),
            Value::Number(number) => format_number(*number),
            Value::Bool(value) => value.to_string(),
            Value::List(items) => items.join(", "),
            Value::Missing => String::new(),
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
        if let (Value::Text(left), Value::Text(right)) = (self, other)
            && let (Some(left), Some(right)) = (parse_date(left), parse_date(right))
        {
            return Some(left.cmp(&right));
        }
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

pub(crate) fn format_number(number: f64) -> String {
    if !number.is_finite() {
        return String::new();
    }
    let rounded = if number == 0.0 {
        0.0
    } else {
        (number * 1e10).round() / 1e10
    };
    if rounded.fract() == 0.0 && rounded.abs() < 1e15 {
        format!("{rounded:.0}")
    } else {
        format!("{rounded}")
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
    pub(crate) fn matches(&self, note: &NoteEntry, formulas: &[(String, Expr)]) -> bool {
        let context = EvalContext::new(note, formulas);
        match self {
            Filter::True => true,
            Filter::All(items) => items.iter().all(|filter| filter.matches_in(&context)),
            Filter::Any(items) => items.iter().any(|filter| filter.matches_in(&context)),
            Filter::Not(filter) => !filter.matches_in(&context),
            Filter::Expr(expr) => expr.eval(&context).truthy(),
        }
    }

    fn matches_in(&self, context: &EvalContext<'_>) -> bool {
        match self {
            Filter::True => true,
            Filter::All(items) => items.iter().all(|filter| filter.matches_in(context)),
            Filter::Any(items) => items.iter().any(|filter| filter.matches_in(context)),
            Filter::Not(filter) => !filter.matches_in(context),
            Filter::Expr(expr) => expr.eval(context).truthy(),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum Expr {
    Or(Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Cmp(Box<Expr>, Op, Box<Expr>),
    Arith(Box<Expr>, ArithOp, Box<Expr>),
    Neg(Box<Expr>),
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

#[derive(Clone, Copy, Debug)]
pub(crate) enum ArithOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

#[derive(Clone, Debug)]
pub(crate) enum ValueExpr {
    Lit(Value),
    Field(String),
    Call(String, Vec<Expr>),
    Expr(Box<Expr>),
}

/// Evaluation environment shared by filters and formulas. Formulas can refer
/// to other formulas through `formula.<name>`; cycles resolve to `Missing`.
#[derive(Clone)]
pub(crate) struct EvalContext<'a> {
    pub(crate) note: &'a NoteEntry,
    pub(crate) formulas: &'a [(String, Expr)],
    resolving: Vec<String>,
}

impl<'a> EvalContext<'a> {
    pub(crate) fn new(note: &'a NoteEntry, formulas: &'a [(String, Expr)]) -> Self {
        EvalContext {
            note,
            formulas,
            resolving: Vec::new(),
        }
    }

    pub(crate) fn resolve(&self, name: &str) -> Value {
        if let Some(formula_name) = strip_prefix_ci(name, "formula.") {
            let Some((key, expr)) = self
                .formulas
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(formula_name))
            else {
                return Value::Missing;
            };
            if self
                .resolving
                .iter()
                .any(|active| active.eq_ignore_ascii_case(key))
            {
                return Value::Missing;
            }
            let mut child = self.clone();
            child.resolving.push(key.clone());
            return expr.eval(&child);
        }
        value_of(self.note, name)
    }
}

impl Expr {
    fn eval(&self, context: &EvalContext<'_>) -> Value {
        match self {
            Expr::Or(left, right) => {
                Value::Bool(left.eval(context).truthy() || right.eval(context).truthy())
            }
            Expr::And(left, right) => {
                Value::Bool(left.eval(context).truthy() && right.eval(context).truthy())
            }
            Expr::Not(inner) => Value::Bool(!inner.eval(context).truthy()),
            Expr::Cmp(left, op, right) => {
                let (left, right) = (left.eval(context), right.eval(context));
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
            Expr::Arith(left, op, right) => {
                arithmetic(left.eval(context), *op, right.eval(context))
            }
            Expr::Neg(inner) => negate(inner.eval(context)),
            Expr::Value(value) => value.eval(context),
        }
    }
}

impl ValueExpr {
    fn eval(&self, context: &EvalContext<'_>) -> Value {
        match self {
            ValueExpr::Lit(value) => value.clone(),
            ValueExpr::Field(name) => context.resolve(name),
            ValueExpr::Call(name, args) => call(context, name, args),
            ValueExpr::Expr(expr) => expr.eval(context),
        }
    }
}

fn arithmetic(left: Value, op: ArithOp, right: Value) -> Value {
    match op {
        ArithOp::Add => add_values(left, right),
        ArithOp::Sub => subtract_values(left, right),
        ArithOp::Mul => numeric_binary(left, right, |left, right| left * right),
        ArithOp::Div => numeric_binary(left, right, |left, right| {
            if right == 0.0 { f64::NAN } else { left / right }
        }),
        ArithOp::Rem => numeric_binary(left, right, |left, right| {
            if right == 0.0 { f64::NAN } else { left % right }
        }),
    }
}

fn numeric_binary(left: Value, right: Value, op: impl FnOnce(f64, f64) -> f64) -> Value {
    let (Some(left), Some(right)) = (left.as_number(), right.as_number()) else {
        return Value::Missing;
    };
    let result = op(left, right);
    if result.is_finite() {
        Value::Number(result)
    } else {
        Value::Missing
    }
}

fn add_values(left: Value, right: Value) -> Value {
    if let (Some(left), Some(right)) = (left.as_number(), right.as_number()) {
        return Value::Number(left + right);
    }
    if let (Some(date), Some(days)) = (date_of(&left), right.as_number()) {
        return shift_date(date, days.round() as i64)
            .map(Value::Text)
            .unwrap_or(Value::Missing);
    }
    if let (Some(days), Some(date)) = (left.as_number(), date_of(&right)) {
        return shift_date(date, days.round() as i64)
            .map(Value::Text)
            .unwrap_or(Value::Missing);
    }
    match (&left, &right) {
        (Value::Text(left), Value::Text(right)) => Value::Text(format!("{left}{right}")),
        (Value::Text(left), _) if !right.is_missing() => {
            Value::Text(format!("{left}{}", right.display()))
        }
        (_, Value::Text(right)) if !left.is_missing() => {
            Value::Text(format!("{}{right}", left.display()))
        }
        _ => Value::Missing,
    }
}

fn subtract_values(left: Value, right: Value) -> Value {
    if let (Some(left), Some(right)) = (left.as_number(), right.as_number()) {
        return Value::Number(left - right);
    }
    if let (Some(left), Some(right)) = (date_of(&left), date_of(&right)) {
        return Value::Number((days_from_civil(left) - days_from_civil(right)) as f64);
    }
    if let (Some(date), Some(days)) = (date_of(&left), right.as_number()) {
        return shift_date(date, -(days.round() as i64))
            .map(Value::Text)
            .unwrap_or(Value::Missing);
    }
    Value::Missing
}

fn negate(value: Value) -> Value {
    match value.as_number() {
        Some(number) => Value::Number(-number),
        None => Value::Missing,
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

fn call(context: &EvalContext<'_>, name: &str, args: &[Expr]) -> Value {
    let arg = |at: usize| {
        args.get(at)
            .map(|expr| expr.eval(context))
            .unwrap_or(Value::Missing)
    };
    match name.to_ascii_lowercase().as_str() {
        "if" => {
            let condition = arg(0).truthy();
            arg(if condition { 1 } else { 2 })
        }
        "file.hastag" => {
            let wanted = arg(0);
            let Some(wanted) = wanted.text() else {
                return Value::Bool(false);
            };
            match tags(context.note) {
                Value::List(items) => Value::Bool(items.iter().any(|tag| tag_matches(tag, wanted))),
                _ => Value::Bool(false),
            }
        }
        "file.infolder" => {
            let wanted = arg(0);
            let folder = folder(&context.note.path);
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
        "lower" | "lowercase" => text_value(arg(0).text().map(str::to_lowercase)),
        "upper" | "uppercase" => text_value(arg(0).text().map(str::to_uppercase)),
        "trim" => text_value(arg(0).text().map(|text| text.trim().to_owned())),
        "replace" => match (arg(0), arg(1), arg(2)) {
            (Value::Text(text), Value::Text(from), Value::Text(to)) => {
                Value::Text(text.replace(&from, &to))
            }
            _ => Value::Missing,
        },
        "concat" => {
            let mut text = String::new();
            for index in 0..args.len() {
                let value = arg(index);
                if !value.is_missing() {
                    text.push_str(&value.display());
                }
            }
            Value::Text(text)
        }
        "join" => match (arg(0), arg(1)) {
            (Value::List(items), Value::Text(separator)) => Value::Text(items.join(&separator)),
            _ => Value::Missing,
        },
        "length" | "len" => match arg(0) {
            Value::Text(text) => Value::Number(text.chars().count() as f64),
            Value::List(items) => Value::Number(items.len() as f64),
            Value::Missing => Value::Number(0.0),
            other => Value::Number(other.display().chars().count() as f64),
        },
        "slice" => {
            let Value::Text(text) = arg(0) else {
                return Value::Missing;
            };
            let chars: Vec<char> = text.chars().collect();
            let len = chars.len() as i64;
            let Some(start) = arg(1).as_number() else {
                return Value::Missing;
            };
            let start = start.round() as i64;
            let start = if start < 0 {
                (len + start).max(0)
            } else {
                start.min(len)
            } as usize;
            let end = match arg(2).as_number() {
                Some(length) => {
                    let length = (length.round() as i64).max(0) as usize;
                    (start + length).min(chars.len())
                }
                None => chars.len(),
            };
            Value::Text(chars[start..end].iter().collect())
        }
        "number" => arg(0).as_number().map_or(Value::Missing, Value::Number),
        "string" => {
            let value = arg(0);
            if value.is_missing() {
                Value::Missing
            } else {
                Value::Text(value.display())
            }
        }
        "date" => date_call(args.len(), &arg),
        "today" => Value::Text(today_text()),
        "now" => Value::Text(now_text()),
        "format" => match (arg(0), arg(1)) {
            (Value::Text(date), Value::Text(pattern)) => match parse_date(&date) {
                Some(date) => Value::Text(format_date_pattern(date, &pattern)),
                None => Value::Missing,
            },
            _ => Value::Missing,
        },
        "year" | "month" | "day" => {
            let Value::Text(raw) = arg(0) else {
                return Value::Missing;
            };
            let Some((year, month, day)) = parse_date(&raw) else {
                return Value::Missing;
            };
            let number = match name.to_ascii_lowercase().as_str() {
                "year" => year as f64,
                "month" => month as f64,
                _ => day as f64,
            };
            Value::Number(number)
        }
        _ => Value::Missing,
    }
}

fn date_call(count: usize, arg: &impl Fn(usize) -> Value) -> Value {
    if count == 0 {
        return Value::Text(today_text());
    }
    if count >= 3 {
        let (Some(year), Some(month), Some(day)) =
            (arg(0).as_number(), arg(1).as_number(), arg(2).as_number())
        else {
            return Value::Missing;
        };
        let date = (
            year.round() as i32,
            month.round() as u32,
            day.round() as u32,
        );
        return if valid_date(date) {
            Value::Text(format_date(date))
        } else {
            Value::Missing
        };
    }
    let Value::Text(raw) = arg(0) else {
        return Value::Missing;
    };
    parse_date(&raw)
        .map(|date| Value::Text(format_date(date)))
        .unwrap_or(Value::Missing)
}

fn text_value(value: Option<String>) -> Value {
    value.map_or(Value::Missing, Value::Text)
}

fn strip_prefix_ci<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    text.get(..prefix.len())
        .filter(|head| head.eq_ignore_ascii_case(prefix))
        .map(|_| &text[prefix.len()..])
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

fn date_of(value: &Value) -> Option<(i32, u32, u32)> {
    value.text().and_then(parse_date)
}

fn parse_date(raw: &str) -> Option<(i32, u32, u32)> {
    let text = raw.trim();
    if text.len() < 10 {
        return None;
    }
    if text.len() > 10 && !matches!(text.as_bytes()[10], b'T' | b' ') {
        return None;
    }
    let bytes = text.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let year = text[0..4].parse::<i32>().ok()?;
    let month = text[5..7].parse::<u32>().ok()?;
    let day = text[8..10].parse::<u32>().ok()?;
    let date = (year, month, day);
    valid_date(date).then_some(date)
}

fn valid_date((year, month, day): (i32, u32, u32)) -> bool {
    (1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

fn format_date((year, month, day): (i32, u32, u32)) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

fn days_from_civil((year, month, day): (i32, u32, u32)) -> i64 {
    let year = i64::from(year) - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let yoe = year.rem_euclid(400);
    let month = i64::from(month);
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = year + i64::from(month <= 2);
    (year as i32, month as u32, day as u32)
}

fn shift_date(date: (i32, u32, u32), days: i64) -> Option<String> {
    Some(format_date(civil_from_days(
        days_from_civil(date).checked_add(days)?,
    )))
}

fn format_date_pattern(date: (i32, u32, u32), pattern: &str) -> String {
    let (year, month, day) = date;
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    while at < chars.len() {
        let ch = chars[at];
        match ch {
            'Y' | 'y'
                if at + 3 < chars.len()
                    && chars[at + 1] == ch
                    && chars[at + 2] == ch
                    && chars[at + 3] == ch =>
            {
                out.push_str(&format!("{year:04}"));
                at += 4;
            }
            'M' if at + 1 < chars.len() && chars[at + 1] == 'M' => {
                out.push_str(&format!("{month:02}"));
                at += 2;
            }
            'M' => {
                out.push_str(&month.to_string());
                at += 1;
            }
            'D' | 'd' if at + 1 < chars.len() && chars[at + 1] == ch => {
                out.push_str(&format!("{day:02}"));
                at += 2;
            }
            'D' | 'd' => {
                out.push_str(&day.to_string());
                at += 1;
            }
            _ => {
                out.push(ch);
                at += 1;
            }
        }
    }
    out
}

fn now_utc() -> (i64, u32, u32) {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0);
    (
        seconds.div_euclid(86_400),
        (seconds.rem_euclid(86_400) / 3600) as u32,
        (seconds.rem_euclid(3600) / 60) as u32,
    )
}

fn today_text() -> String {
    format_date(civil_from_days(now_utc().0))
}

fn now_text() -> String {
    let (days, hour, minute) = now_utc();
    format!(
        "{} {hour:02}:{minute:02}",
        format_date(civil_from_days(days))
    )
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
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    And,
    Or,
    Not,
    LParen,
    RParen,
    Comma,
}

pub(crate) fn parse(source: &str) -> Option<Filter> {
    parse_expr(source).map(Filter::Expr)
}

pub(crate) fn parse_expr(source: &str) -> Option<Expr> {
    let tokens = tokens(source)?;
    let mut parser = Parser { tokens, at: 0, nesting: 0, operators: 0 };
    let expr = parser.or()?;
    (parser.at == parser.tokens.len()).then_some(expr)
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
            '+' => tokens.push(Token::Plus),
            '-' => tokens.push(Token::Minus),
            '*' => tokens.push(Token::Star),
            '/' => tokens.push(Token::Slash),
            '%' => tokens.push(Token::Percent),
            ch if ch.is_ascii_digit() => {
                tokens.push(Token::Num(number(&mut chars, ch)?));
            }
            ch if ch.is_alphanumeric() || ch == '_' || ch == '.' => {
                let mut word = ch.to_string();
                while let Some(&next) = chars.peek() {
                    if next.is_alphanumeric() || next == '_' || next == '.' {
                        word.push(next);
                        chars.next();
                    } else if next == '-' {
                        let mut look = chars.clone();
                        look.next();
                        if look.peek().is_some_and(|after| {
                            after.is_alphabetic() || *after == '_' || *after == '.'
                        }) {
                            word.push(next);
                            chars.next();
                        } else {
                            break;
                        }
                    } else {
                        break;
                    }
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

/// Brackets and negations inside each other; a longer chain could overflow the
/// stack.
const MAX_NESTING: usize = 64;
/// Operators in one expression: a chain of them is a tree of the same depth.
const MAX_OPERATORS: usize = 500;

struct Parser {
    tokens: Vec<Token>,
    at: usize,
    nesting: usize,
    operators: usize,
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

    fn nested(&mut self, parse: impl FnOnce(&mut Self) -> Option<Expr>) -> Option<Expr> {
        if self.nesting == MAX_NESTING {
            return None;
        }
        self.nesting += 1;
        let parsed = parse(self);
        self.nesting -= 1;
        parsed
    }

    /// Count an operator that makes the parsed tree one level deeper.
    fn operator(&mut self) -> Option<()> {
        self.operators += 1;
        (self.operators <= MAX_OPERATORS).then_some(())
    }

    fn or(&mut self) -> Option<Expr> {
        let mut left = self.and()?;
        while matches!(self.peek(), Some(Token::Or)) {
            self.next();
            self.operator()?;
            left = Expr::Or(Box::new(left), Box::new(self.and()?));
        }
        Some(left)
    }

    fn and(&mut self) -> Option<Expr> {
        let mut left = self.not()?;
        while matches!(self.peek(), Some(Token::And)) {
            self.next();
            self.operator()?;
            left = Expr::And(Box::new(left), Box::new(self.not()?));
        }
        Some(left)
    }

    fn not(&mut self) -> Option<Expr> {
        if matches!(self.peek(), Some(Token::Not)) {
            self.next();
            return Some(Expr::Not(Box::new(self.nested(Self::not)?)));
        }
        self.comparison()
    }

    fn comparison(&mut self) -> Option<Expr> {
        let left = self.additive()?;
        let op = match self.peek() {
            Some(Token::Eq) => Op::Eq,
            Some(Token::Ne) => Op::Ne,
            Some(Token::Gt) => Op::Gt,
            Some(Token::Ge) => Op::Ge,
            Some(Token::Lt) => Op::Lt,
            Some(Token::Le) => Op::Le,
            _ => return Some(left),
        };
        self.next();
        Some(Expr::Cmp(Box::new(left), op, Box::new(self.additive()?)))
    }

    fn additive(&mut self) -> Option<Expr> {
        let mut left = self.multiplicative()?;
        loop {
            let op = match self.peek() {
                Some(Token::Plus) => ArithOp::Add,
                Some(Token::Minus) => ArithOp::Sub,
                _ => break,
            };
            self.next();
            self.operator()?;
            left = Expr::Arith(Box::new(left), op, Box::new(self.multiplicative()?));
        }
        Some(left)
    }

    fn multiplicative(&mut self) -> Option<Expr> {
        let mut left = self.unary()?;
        loop {
            let op = match self.peek() {
                Some(Token::Star) => ArithOp::Mul,
                Some(Token::Slash) => ArithOp::Div,
                Some(Token::Percent) => ArithOp::Rem,
                _ => break,
            };
            self.next();
            self.operator()?;
            left = Expr::Arith(Box::new(left), op, Box::new(self.unary()?));
        }
        Some(left)
    }

    fn unary(&mut self) -> Option<Expr> {
        if matches!(self.peek(), Some(Token::Minus)) {
            self.next();
            return Some(Expr::Neg(Box::new(self.nested(Self::unary)?)));
        }
        if matches!(self.peek(), Some(Token::Plus)) {
            self.next();
            return self.nested(Self::unary);
        }
        self.primary().map(Expr::Value)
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
                            args.push(self.nested(Self::or)?);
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
                let expr = self.nested(Self::or)?;
                (self.next() == Some(Token::RParen)).then(|| ValueExpr::Expr(Box::new(expr)))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::{FieldValue, NoteField};

    #[test]
    fn an_endlessly_nested_expression_is_rejected_not_a_crash() {
        let many = 100_000;
        for source in [
            format!("{}1{}", "(".repeat(many), ")".repeat(many)),
            format!("{}1", "-".repeat(many)),
            format!("{}1", "+".repeat(many)),
            format!("1{}", "+1".repeat(many)),
            format!("{}true", "!".repeat(many)),
            format!("true{}", " && true".repeat(many)),
            format!("{}1{}", "f(".repeat(many), ")".repeat(many)),
        ] {
            assert!(parse_expr(&source).is_none(), "{}", &source[..8]);
        }
        assert!(parse_expr(&format!("{}1{}", "(".repeat(20), ")".repeat(20))).is_some());
    }

    fn note(fields: Vec<(&str, FieldValue)>) -> NoteEntry {
        NoteEntry {
            path: "Notes/Plan.md".into(),
            title: "Plan".into(),
            fields: fields
                .into_iter()
                .map(|(key, value)| NoteField {
                    key: key.into(),
                    value,
                })
                .collect(),
            modified_ms: 0,
        }
    }

    fn eval(source: &str, note: &NoteEntry, formulas: &[(String, Expr)]) -> Value {
        parse_expr(source)
            .unwrap_or_else(|| panic!("expression `{source}` parses"))
            .eval(&EvalContext::new(note, formulas))
    }

    #[test]
    fn arithmetic_precedence_parentheses_and_unary_minus_work() {
        let note = note(vec![
            ("price", FieldValue::Number(12.5)),
            ("quantity", FieldValue::Number(4.0)),
        ]);
        assert_eq!(
            eval("price * quantity - 2", &note, &[]),
            Value::Number(48.0)
        );
        assert_eq!(
            eval("price * (quantity - 2)", &note, &[]),
            Value::Number(25.0)
        );
        assert_eq!(eval("-price / 2", &note, &[]), Value::Number(-6.25));
        assert_eq!(eval("10 % 3", &note, &[]), Value::Number(1.0));
        assert_eq!(eval("10 / 0", &note, &[]), Value::Missing);
        assert_eq!(eval("10.5 + 1", &note, &[]), Value::Number(11.5));
    }

    #[test]
    fn string_and_list_helpers_cover_basic_formulas() {
        let note = note(vec![
            ("title", FieldValue::Text("  Hello World  ".into())),
            (
                "tags",
                FieldValue::List(vec!["work".into(), "urgent".into()]),
            ),
        ]);
        assert_eq!(
            eval("trim(title)", &note, &[]),
            Value::Text("Hello World".into())
        );
        assert_eq!(
            eval("lower(trim(title))", &note, &[]),
            Value::Text("hello world".into())
        );
        assert_eq!(
            eval("replace(upper(title), \"WORLD\", \"Milly\")", &note, &[]),
            Value::Text("  HELLO Milly  ".into())
        );
        assert_eq!(
            eval("concat(\"#\", lower(trim(title)))", &note, &[]),
            Value::Text("#hello world".into())
        );
        assert_eq!(
            eval("join(tags, \" / \")", &note, &[]),
            Value::Text("work / urgent".into())
        );
        assert_eq!(eval("length(tags)", &note, &[]), Value::Number(2.0));
        assert_eq!(
            eval("slice(trim(title), 0, 5)", &note, &[]),
            Value::Text("Hello".into())
        );
        assert_eq!(
            eval("contains(tags, \"WORK\")", &note, &[]),
            Value::Bool(true)
        );
    }

    #[test]
    fn if_is_lazy_and_conditions_accept_formulas() {
        let note = note(vec![("rating", FieldValue::Number(4.0))]);
        assert_eq!(
            eval("if(rating >= 4, \"good\", 1 / 0)", &note, &[]),
            Value::Text("good".into())
        );
        assert_eq!(
            eval("if(rating < 4, \"low\", \"high\")", &note, &[]),
            Value::Text("high".into())
        );
        assert_eq!(
            eval("if(rating >= 4 and not false, 1, 2)", &note, &[]),
            Value::Number(1.0)
        );
    }

    #[test]
    fn dates_parse_format_compare_and_do_day_arithmetic() {
        let note = note(vec![("due", FieldValue::Text("2024-01-10".into()))]);
        assert_eq!(
            eval("date(due)", &note, &[]),
            Value::Text("2024-01-10".into())
        );
        assert_eq!(
            eval("format(date(due), \"YYYY/MM/DD\")", &note, &[]),
            Value::Text("2024/01/10".into())
        );
        assert_eq!(
            eval("format(date(due), \"yyyy-M-d\")", &note, &[]),
            Value::Text("2024-1-10".into())
        );
        assert_eq!(eval("year(due)", &note, &[]), Value::Number(2024.0));
        assert_eq!(eval("month(due)", &note, &[]), Value::Number(1.0));
        assert_eq!(eval("day(due)", &note, &[]), Value::Number(10.0));
        assert_eq!(
            eval("date(due) + 5", &note, &[]),
            Value::Text("2024-01-15".into())
        );
        assert_eq!(
            eval("date(\"2024-03-01\") - 1", &note, &[]),
            Value::Text("2024-02-29".into())
        );
        assert_eq!(
            eval("date(\"2024-01-10\") - date(\"2024-01-01\")", &note, &[]),
            Value::Number(9.0)
        );
        assert_eq!(
            eval("date(\"2024-01-10\") > date(\"2024-01-01\")", &note, &[]),
            Value::Bool(true)
        );
        assert_eq!(
            eval("date(2024, 3, 5)", &note, &[]),
            Value::Text("2024-03-05".into())
        );
        assert_eq!(eval("date(\"2024-02-30\")", &note, &[]), Value::Missing);
    }

    #[test]
    fn formulas_can_refer_to_each_other_and_cycles_do_not_hang() {
        let note = note(vec![("price", FieldValue::Number(10.0))]);
        let formulas = vec![
            ("tax".to_owned(), parse_expr("price * 0.2").unwrap()),
            (
                "total".to_owned(),
                parse_expr("price + formula.tax").unwrap(),
            ),
            ("a".to_owned(), parse_expr("formula.b + 1").unwrap()),
            ("b".to_owned(), parse_expr("formula.a + 1").unwrap()),
        ];
        assert_eq!(eval("formula.total", &note, &formulas), Value::Number(12.0));
        assert_eq!(eval("formula.a", &note, &formulas), Value::Missing);
        assert_eq!(eval("formula.missing", &note, &formulas), Value::Missing);
    }

    #[test]
    fn invalid_expression_syntax_is_rejected() {
        assert!(parse_expr("price *").is_none());
        assert!(parse_expr("(price + 1").is_none());
        assert!(parse_expr("price == == 1").is_none());
        assert!(parse_expr("unknown +").is_none());
    }

    #[test]
    fn existing_filter_compatibility_remains() {
        let note = note(vec![
            ("rating", FieldValue::Number(4.0)),
            ("status", FieldValue::Text("active".into())),
            ("tags", FieldValue::List(vec!["work".into()])),
        ]);
        let filter = parse(
            "file.hasTag(\"work\") and rating >= 4 and status == \"active\" and rating-1 > 2",
        )
        .unwrap();
        assert!(filter.matches(&note, &[]));
        let filter = parse("-rating < -3 and not (status == \"done\")").unwrap();
        assert!(filter.matches(&note, &[]));
        let filter = parse("formula.double > 5").unwrap();
        let formulas = [("double".to_owned(), parse_expr("rating * 2").unwrap())];
        assert!(filter.matches(&note, &formulas));
    }
}
