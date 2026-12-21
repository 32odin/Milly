//! Bases YAML: filters, table columns, sorting and limit.

use std::cmp::Ordering;

use milly_api::{ActivePlugin, NoteEntry};
use yaml_rust2::yaml::Hash;
use yaml_rust2::{Yaml, YamlLoader};

use super::filter::{self, EvalContext, Expr, Filter, Value};

pub(crate) struct Requirement {
    pub(crate) id: String,
    pub(crate) version: Option<String>,
}

pub(crate) enum Missing<'a> {
    Absent(&'a Requirement),
    Version {
        requirement: &'a Requirement,
        active: &'a str,
    },
    Invalid {
        requirement: &'a Requirement,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    parts: [u64; 3],
}

impl Version {
    fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        let text = trimmed
            .strip_prefix('v')
            .or_else(|| trimmed.strip_prefix('V'))
            .unwrap_or(trimmed);
        let core = text.split(['-', '+']).next().unwrap_or("");
        if core.is_empty() {
            return None;
        }
        let mut parts = [0; 3];
        for (index, piece) in core.split('.').enumerate() {
            if index == 3 || piece.is_empty() {
                return None;
            }
            parts[index] = piece.parse::<u64>().ok()?;
        }
        Some(Version { parts })
    }
}

#[derive(Clone, Copy)]
enum Op {
    Ge,
    Gt,
    Le,
    Lt,
    Eq,
    Caret,
    Tilde,
}

struct Comparator {
    op: Op,
    version: Version,
}

struct VersionRequirement {
    comparators: Vec<Comparator>,
}

impl VersionRequirement {
    fn parse(raw: &str) -> Option<Self> {
        let raw = raw.trim();
        if raw.is_empty() || raw == "*" {
            return Some(VersionRequirement {
                comparators: Vec::new(),
            });
        }
        let mut comparators = Vec::new();
        for term in raw.split(',') {
            let term = term.trim();
            if term.is_empty() {
                return None;
            }
            if term == "*" {
                continue;
            }
            let (op, rest) = if let Some(rest) = term.strip_prefix(">=") {
                (Op::Ge, rest)
            } else if let Some(rest) = term.strip_prefix("<=") {
                (Op::Le, rest)
            } else if let Some(rest) = term.strip_prefix("==") {
                (Op::Eq, rest)
            } else if let Some(rest) = term.strip_prefix('>') {
                (Op::Gt, rest)
            } else if let Some(rest) = term.strip_prefix('<') {
                (Op::Lt, rest)
            } else if let Some(rest) = term.strip_prefix('=') {
                (Op::Eq, rest)
            } else if let Some(rest) = term.strip_prefix('^') {
                (Op::Caret, rest)
            } else if let Some(rest) = term.strip_prefix('~') {
                (Op::Tilde, rest)
            } else {
                (Op::Eq, term)
            };
            comparators.push(Comparator {
                op,
                version: Version::parse(rest)?,
            });
        }
        Some(VersionRequirement { comparators })
    }

    fn matches(&self, version: Version) -> bool {
        self.comparators.iter().all(|comparator| {
            let wanted = comparator.version;
            match comparator.op {
                Op::Ge => version >= wanted,
                Op::Gt => version > wanted,
                Op::Le => version <= wanted,
                Op::Lt => version < wanted,
                Op::Eq => version == wanted,
                Op::Caret => version >= wanted && version < caret_upper(wanted),
                Op::Tilde => version >= wanted && version < tilde_upper(wanted),
            }
        })
    }
}

fn caret_upper(version: Version) -> Version {
    let [major, minor, patch] = version.parts;
    if major > 0 {
        Version {
            parts: [major + 1, 0, 0],
        }
    } else if minor > 0 {
        Version {
            parts: [0, minor + 1, 0],
        }
    } else {
        Version {
            parts: [0, 0, patch + 1],
        }
    }
}

fn tilde_upper(version: Version) -> Version {
    let [major, minor, _] = version.parts;
    Version {
        parts: [major, minor + 1, 0],
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ViewKind {
    Table,
    List,
    Plugin(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Summary {
    Sum,
    Average,
    Min,
    Max,
    Count,
}

impl Summary {
    fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "sum" => Some(Summary::Sum),
            "avg" | "average" | "mean" => Some(Summary::Average),
            "min" | "minimum" => Some(Summary::Min),
            "max" | "maximum" => Some(Summary::Max),
            "count" => Some(Summary::Count),
            _ => None,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Summary::Sum => "Sum",
            Summary::Average => "Avg",
            Summary::Min => "Min",
            Summary::Max => "Max",
            Summary::Count => "Count",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GroupBy {
    pub(crate) property: String,
    pub(crate) descending: bool,
}

pub(crate) struct Base {
    pub(crate) filter: Filter,
    pub(crate) columns: Vec<String>,
    pub(crate) sort: Vec<(String, bool)>,
    pub(crate) limit: Option<usize>,
    pub(crate) requires: Vec<Requirement>,
    /// Built-in table/list or a plugin-provided view type.
    pub(crate) view: ViewKind,
    pub(crate) formulas: Vec<(String, Expr)>,
    pub(crate) summaries: Vec<(String, Summary)>,
    pub(crate) group_by: Option<GroupBy>,
}

impl Base {
    pub(crate) fn parse(body: &str) -> Result<Base, String> {
        let documents =
            YamlLoader::load_from_str(body).map_err(|error| format!("Invalid YAML: {error}"))?;
        let document = documents
            .first()
            .ok_or_else(|| "Invalid YAML: document is empty".to_owned())?;
        let hash = document
            .as_hash()
            .ok_or_else(|| "Base YAML must be a mapping of keys".to_owned())?;
        let filter = match get(hash, "filters") {
            Some(node) => filter_node(node).map_err(|error| format!("Invalid filter: {error}"))?,
            None => Filter::True,
        };
        let view = view(hash)?;
        let kind = match view_type_opt(view) {
            None => ViewKind::Table,
            Some(kind) if kind.eq_ignore_ascii_case("table") => ViewKind::Table,
            Some(kind) if kind.eq_ignore_ascii_case("list") => ViewKind::List,
            Some(kind) => ViewKind::Plugin(kind.trim().to_ascii_lowercase()),
        };
        let base = Base {
            filter,
            columns: columns(hash, view),
            sort: sort(view),
            limit: limit(view),
            requires: requirements(get(hash, "requires")),
            view: kind,
            formulas: formulas(hash)?,
            summaries: summaries(hash, view)?,
            group_by: group_by(hash, view)?,
        };
        base.validate_formula_refs()?;
        Ok(base)
    }

    fn validate_formula_refs(&self) -> Result<(), String> {
        let mut properties: Vec<&str> = self.columns.iter().map(String::as_str).collect();
        properties.extend(self.sort.iter().map(|(property, _)| property.as_str()));
        properties.extend(self.summaries.iter().map(|(property, _)| property.as_str()));
        if let Some(group_by) = &self.group_by {
            properties.push(group_by.property.as_str());
        }
        for property in properties {
            let Some(name) = formula_name(property) else {
                continue;
            };
            if !self
                .formulas
                .iter()
                .any(|(key, _)| key.eq_ignore_ascii_case(name))
            {
                return Err(format!("Unknown formula `{name}` in `{property}`"));
            }
        }
        Ok(())
    }

    /// The first dependency that is absent, incompatible, or has an invalid
    /// version constraint (ADR-0023, ADR-0036).
    pub(crate) fn missing<'a>(&'a self, plugins: &'a [ActivePlugin]) -> Option<Missing<'a>> {
        for required in &self.requires {
            let Some(active) = plugins.iter().find(|plugin| plugin.id == required.id) else {
                return Some(Missing::Absent(required));
            };
            let Some(raw) = required
                .version
                .as_deref()
                .map(str::trim)
                .filter(|range| !range.is_empty())
            else {
                continue;
            };
            let Some(requirement) = VersionRequirement::parse(raw) else {
                return Some(Missing::Invalid {
                    requirement: required,
                });
            };
            let compatible =
                Version::parse(&active.version).is_some_and(|version| requirement.matches(version));
            if !compatible {
                return Some(Missing::Version {
                    requirement: required,
                    active: &active.version,
                });
            }
        }
        None
    }

    pub(crate) fn rows<'a>(&self, notes: &'a [NoteEntry]) -> Vec<&'a NoteEntry> {
        let mut rows: Vec<&'a NoteEntry> = notes
            .iter()
            .filter(|note| self.filter.matches(note, &self.formulas))
            .collect();
        if !self.sort.is_empty() {
            rows.sort_by(|left, right| self.compare(left, right));
        }
        if let Some(limit) = self.limit {
            rows.truncate(limit);
        }
        rows
    }

    fn compare(&self, left: &NoteEntry, right: &NoteEntry) -> Ordering {
        for (property, descending) in &self.sort {
            let (left, right) = (self.value(left, property), self.value(right, property));
            let order = match (left, right) {
                (Value::Missing, Value::Missing) => Ordering::Equal,
                (Value::Missing, _) => Ordering::Greater,
                (_, Value::Missing) => Ordering::Less,
                (left, right) => left.compare(&right).unwrap_or(Ordering::Equal),
            };
            let order = if *descending { order.reverse() } else { order };
            if order != Ordering::Equal {
                return order;
            }
        }
        Ordering::Equal
    }

    /// Evaluate a column for a note, including `formula.<name>` columns.
    pub(crate) fn value(&self, note: &NoteEntry, property: &str) -> Value {
        EvalContext::new(note, &self.formulas).resolve(property)
    }

    pub(crate) fn cell(&self, note: &NoteEntry, column: &str) -> String {
        self.value(note, column).display()
    }

    pub(crate) fn summary_for(&self, column: &str) -> Option<Summary> {
        self.summaries
            .iter()
            .find(|(property, _)| property.eq_ignore_ascii_case(column))
            .map(|(_, summary)| *summary)
    }

    pub(crate) fn summary_cell(&self, rows: &[&NoteEntry], column: &str) -> Option<String> {
        let summary = self.summary_for(column)?;
        let values: Vec<Value> = rows.iter().map(|note| self.value(note, column)).collect();
        Some(format!(
            "{}: {}",
            summary.label(),
            summary_text(summary, &values)
        ))
    }

    /// Split rows into groups for `groupBy`, preserving the current row order
    /// inside each group. Groups with blank keys sort last.
    pub(crate) fn group_indices(&self, rows: &[&NoteEntry]) -> Vec<(String, Vec<usize>)> {
        let Some(group_by) = &self.group_by else {
            return vec![(String::new(), (0..rows.len()).collect())];
        };
        let mut buckets: Vec<(String, Value, Vec<usize>)> = Vec::new();
        for (index, note) in rows.iter().enumerate() {
            let value = self.value(note, &group_by.property);
            let label = group_label(&value);
            if let Some((_, _, indices)) = buckets
                .iter_mut()
                .find(|(existing, _, _)| existing == &label)
            {
                indices.push(index);
            } else {
                buckets.push((label, value, vec![index]));
            }
        }
        buckets.sort_by(|(_, left, _), (_, right, _)| {
            compare_groups(left, right, group_by.descending)
        });
        buckets
            .into_iter()
            .map(|(label, _, indices)| (label, indices))
            .collect()
    }

    /// Explicit `order`/`properties`, otherwise `file.name` plus every
    /// frontmatter key that occurs in the filtered notes.
    pub(crate) fn column_names(&self, notes: &[&NoteEntry]) -> Vec<String> {
        if !self.columns.is_empty() {
            return self.columns.clone();
        }
        let mut names = vec!["file.name".to_owned()];
        for note in notes {
            for field in &note.fields {
                if !names
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(&field.key))
                {
                    names.push(field.key.clone());
                }
            }
        }
        names[1..].sort_by_key(|name| name.to_lowercase());
        names
    }
}

fn filter_node(node: &Yaml) -> Result<Filter, String> {
    match node {
        Yaml::String(expression) => filter::parse(expression)
            .ok_or_else(|| format!("invalid filter expression `{expression}`")),
        Yaml::Array(items) => Ok(Filter::All(
            items.iter().map(filter_node).collect::<Result<_, _>>()?,
        )),
        Yaml::Boolean(true) => Ok(Filter::True),
        Yaml::Hash(hash) => {
            if let Some(value) = get(hash, "and") {
                Ok(Filter::All(list(value)?))
            } else if let Some(value) = get(hash, "or") {
                Ok(Filter::Any(list(value)?))
            } else if let Some(value) = get(hash, "not") {
                Ok(Filter::Not(Box::new(filter_node(value)?)))
            } else {
                Err("filter mapping must contain `and`, `or` or `not`".to_owned())
            }
        }
        _ => Err("unsupported filter value".to_owned()),
    }
}

fn list(node: &Yaml) -> Result<Vec<Filter>, String> {
    node.as_vec()
        .ok_or_else(|| "filter list must be an array".to_owned())?
        .iter()
        .map(filter_node)
        .collect()
}

fn view(hash: &Hash) -> Result<Option<&Hash>, String> {
    let Some(views) = get(hash, "views") else {
        return Ok(None);
    };
    let list = views
        .as_vec()
        .ok_or_else(|| "`views` must be a list".to_owned())?;
    let Some(first) = list.first() else {
        return Ok(None);
    };
    let view = first
        .as_hash()
        .ok_or_else(|| "Each view in `views` must be a mapping".to_owned())?;
    Ok(Some(view))
}

fn columns(hash: &Hash, view: Option<&Hash>) -> Vec<String> {
    if let Some(order) = view.and_then(|view| get(view, "order")) {
        return strings(order);
    }
    if let Some(properties) = get(hash, "properties").and_then(Yaml::as_hash) {
        return properties
            .iter()
            .filter_map(|(key, _)| key.as_str().map(str::to_owned))
            .collect();
    }
    Vec::new()
}

fn sort(view: Option<&Hash>) -> Vec<(String, bool)> {
    let Some(items) = view
        .and_then(|view| get(view, "sort"))
        .and_then(Yaml::as_vec)
    else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| match item {
            Yaml::String(property) => Some((property.clone(), false)),
            Yaml::Hash(hash) => {
                let property = get(hash, "property")?.as_str()?.to_owned();
                let descending = get(hash, "direction")
                    .and_then(Yaml::as_str)
                    .is_some_and(|direction| direction.eq_ignore_ascii_case("desc"));
                Some((property, descending))
            }
            _ => None,
        })
        .collect()
}

fn limit(view: Option<&Hash>) -> Option<usize> {
    let value = view.and_then(|view| get(view, "limit"))?;
    match value {
        Yaml::Integer(limit) => usize::try_from(*limit).ok().filter(|limit| *limit > 0),
        Yaml::String(limit) => limit.parse::<usize>().ok().filter(|limit| *limit > 0),
        _ => None,
    }
}

fn requirements(node: Option<&Yaml>) -> Vec<Requirement> {
    let Some(items) = node.and_then(Yaml::as_vec) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| match item {
            Yaml::String(id) => Some(Requirement {
                id: id.clone(),
                version: None,
            }),
            Yaml::Hash(hash) => Some(Requirement {
                id: get(hash, "id")?.as_str()?.to_owned(),
                version: get(hash, "version")
                    .and_then(Yaml::as_str)
                    .map(str::to_owned),
            }),
            _ => None,
        })
        .collect()
}

fn strings(node: &Yaml) -> Vec<String> {
    node.as_vec()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn formulas(hash: &Hash) -> Result<Vec<(String, Expr)>, String> {
    let Some(node) = get(hash, "formulas") else {
        return Ok(Vec::new());
    };
    let mapping = node
        .as_hash()
        .ok_or_else(|| "`formulas` must be a mapping".to_owned())?;
    let mut out = Vec::new();
    for (key, value) in mapping {
        let name = key
            .as_str()
            .ok_or_else(|| "formula names must be strings".to_owned())?;
        let source = value
            .as_str()
            .ok_or_else(|| format!("formula `{name}` must be a string expression"))?;
        let expr = filter::parse_expr(source)
            .ok_or_else(|| format!("Invalid formula `{name}`: invalid expression `{source}`"))?;
        out.push((name.to_owned(), expr));
    }
    Ok(out)
}

fn summaries(hash: &Hash, view: Option<&Hash>) -> Result<Vec<(String, Summary)>, String> {
    let mut out = summaries_node(get(hash, "summaries"))?;
    if let Some(view) = view
        && let Some(node) = get(view, "summaries")
    {
        for (property, summary) in summaries_node(Some(node))? {
            if let Some(existing) = out
                .iter_mut()
                .find(|(name, _)| name.eq_ignore_ascii_case(&property))
            {
                existing.1 = summary;
            } else {
                out.push((property, summary));
            }
        }
    }
    Ok(out)
}

fn summaries_node(node: Option<&Yaml>) -> Result<Vec<(String, Summary)>, String> {
    let Some(node) = node else {
        return Ok(Vec::new());
    };
    let mapping = node
        .as_hash()
        .ok_or_else(|| "`summaries` must be a mapping".to_owned())?;
    let mut out = Vec::new();
    for (key, value) in mapping {
        let property = key
            .as_str()
            .ok_or_else(|| "summary column names must be strings".to_owned())?;
        let name = value
            .as_str()
            .ok_or_else(|| format!("summary for `{property}` must be a string"))?;
        let summary = Summary::parse(name).ok_or_else(|| {
            format!(
                "Unsupported summary `{name}` for `{property}` (supported: sum, avg, min, max, count)"
            )
        })?;
        out.push((property.to_owned(), summary));
    }
    Ok(out)
}

fn group_by(hash: &Hash, view: Option<&Hash>) -> Result<Option<GroupBy>, String> {
    let Some(node) = view
        .and_then(|view| get(view, "groupBy"))
        .or_else(|| get(hash, "groupBy"))
    else {
        return Ok(None);
    };
    match node {
        Yaml::String(property) => {
            let property = property.trim();
            if property.is_empty() {
                return Err("`groupBy` requires a property name".to_owned());
            }
            Ok(Some(GroupBy {
                property: property.to_owned(),
                descending: false,
            }))
        }
        Yaml::Hash(map) => {
            let property = get(map, "property")
                .and_then(Yaml::as_str)
                .map(str::trim)
                .filter(|property| !property.is_empty())
                .ok_or_else(|| "`groupBy` requires a string `property`".to_owned())?;
            let descending = match get(map, "direction")
                .and_then(Yaml::as_str)
                .map(str::trim)
                .filter(|direction| !direction.is_empty())
            {
                None => false,
                Some(direction)
                    if direction.eq_ignore_ascii_case("asc")
                        || direction.eq_ignore_ascii_case("ascending") =>
                {
                    false
                }
                Some(direction)
                    if direction.eq_ignore_ascii_case("desc")
                        || direction.eq_ignore_ascii_case("descending") =>
                {
                    true
                }
                Some(direction) => {
                    return Err(format!(
                        "Invalid groupBy direction `{direction}` (expected asc or desc)"
                    ));
                }
            };
            Ok(Some(GroupBy {
                property: property.to_owned(),
                descending,
            }))
        }
        _ => Err("`groupBy` must be a property name or a mapping with `property`".to_owned()),
    }
}

fn formula_name(property: &str) -> Option<&str> {
    (property.len() >= 8
        && property.is_char_boundary(8)
        && property[..8].eq_ignore_ascii_case("formula."))
    .then(|| &property[8..])
}

fn is_blank(value: &Value) -> bool {
    match value {
        Value::Missing => true,
        Value::Text(text) => text.trim().is_empty(),
        Value::List(items) => items.is_empty(),
        _ => false,
    }
}

fn group_label(value: &Value) -> String {
    if is_blank(value) {
        "No value".to_owned()
    } else {
        value.display()
    }
}

fn compare_groups(left: &Value, right: &Value, descending: bool) -> Ordering {
    let (left_blank, right_blank) = (is_blank(left), is_blank(right));
    match (left_blank, right_blank) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            let order = left.compare(right).unwrap_or_else(|| {
                group_label(left)
                    .to_lowercase()
                    .cmp(&group_label(right).to_lowercase())
            });
            if descending { order.reverse() } else { order }
        }
    }
}

fn summary_text(summary: Summary, values: &[Value]) -> String {
    if summary == Summary::Count {
        return values
            .iter()
            .filter(|value| !is_blank(value))
            .count()
            .to_string();
    }
    let numbers: Vec<f64> = values.iter().filter_map(Value::as_number).collect();
    if !numbers.is_empty() {
        let number = match summary {
            Summary::Sum => numbers.iter().sum(),
            Summary::Average => numbers.iter().sum::<f64>() / numbers.len() as f64,
            Summary::Min => numbers.iter().copied().fold(f64::INFINITY, f64::min),
            Summary::Max => numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            Summary::Count => unreachable!(),
        };
        return filter::format_number(number);
    }
    if matches!(summary, Summary::Min | Summary::Max) {
        let mut texts: Vec<&str> = values
            .iter()
            .filter_map(Value::text)
            .filter(|text| !text.trim().is_empty())
            .collect();
        texts.sort_by_key(|text| text.to_lowercase());
        let chosen = if summary == Summary::Min {
            texts.first()
        } else {
            texts.last()
        };
        if let Some(chosen) = chosen {
            return (*chosen).to_owned();
        }
    }
    "?".to_owned()
}

fn get<'a>(hash: &'a Hash, key: &str) -> Option<&'a Yaml> {
    hash.iter()
        .find(|(name, _)| {
            name.as_str()
                .is_some_and(|name| name.eq_ignore_ascii_case(key))
        })
        .map(|(_, value)| value)
}

fn view_type_opt(hash: Option<&Hash>) -> Option<&str> {
    hash.and_then(|hash| get(hash, "type"))
        .and_then(Yaml::as_str)
        .map(str::trim)
        .filter(|kind| !kind.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::{FieldValue, NoteField};

    fn note(title: &str, kind: &str, tags: &[&str], rating: f64) -> NoteEntry {
        NoteEntry {
            path: format!("Books/{title}.md"),
            title: title.into(),
            fields: vec![
                NoteField {
                    key: "type".into(),
                    value: FieldValue::Text(kind.into()),
                },
                NoteField {
                    key: "tags".into(),
                    value: FieldValue::List(tags.iter().map(|tag| (*tag).to_owned()).collect()),
                },
                NoteField {
                    key: "rating".into(),
                    value: FieldValue::Number(rating),
                },
            ],
            modified_ms: 0,
        }
    }

    #[test]
    fn filters_sort_and_limit_notes() {
        let notes = vec![
            note("a", "book", &["fiction"], 3.0),
            note("b", "book", &["history"], 5.0),
            note("c", "note", &["fiction"], 1.0),
        ];
        let base = Base::parse(
            "filters: 'file.hasTag(\"fiction\") and type == \"book\"'\nviews:\n  - type: table\n    order: [file.name, rating]\n    sort:\n      - property: rating\n        direction: DESC\n    limit: 1\n",
        )
        .unwrap();
        let rows = base.rows(&notes);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].title, "a");
        assert_eq!(base.column_names(&rows), vec!["file.name", "rating"]);
    }

    #[test]
    fn and_or_not_filters_work() {
        let notes = vec![
            note("a", "book", &["fiction"], 3.0),
            note("b", "note", &[], 5.0),
        ];
        let base =
            Base::parse("filters:\n  or:\n    - 'type == \"book\"'\n    - 'rating > 4'\n").unwrap();
        assert_eq!(base.rows(&notes).len(), 2);
        let base = Base::parse("filters:\n  not:\n    - 'type == \"book\"'\n").unwrap();
        assert_eq!(base.rows(&notes)[0].title, "b");
    }

    #[test]
    fn default_columns_add_frontmatter_keys() {
        let notes = vec![note("a", "book", &["fiction"], 3.0)];
        let base = Base::parse("filters: true\n").unwrap();
        let rows = base.rows(&notes);
        assert_eq!(
            base.column_names(&rows),
            vec!["file.name", "rating", "tags", "type"]
        );
    }

    #[test]
    fn required_plugins_are_reported_when_missing() {
        let base = Base::parse(
            "requires:\n  - milly.dataview\n  - id: milly.calendar\n    version: '>=0.2'\n",
        )
        .unwrap();
        let active = vec![
            ActivePlugin::new("milly.bases", "0.1.0"),
            ActivePlugin::new("milly.dataview", "0.1.0"),
        ];
        let Some(Missing::Absent(required)) = base.missing(&active) else {
            panic!("calendar is not active");
        };
        assert_eq!(required.id, "milly.calendar");
        assert_eq!(required.version.as_deref(), Some(">=0.2"));
        assert!(
            base.missing(&[
                ActivePlugin::new("milly.dataview", "0.1.0"),
                ActivePlugin::new("milly.calendar", "0.2.0"),
            ])
            .is_none()
        );
    }

    #[test]
    fn required_versions_must_satisfy_the_constraint() {
        let base =
            Base::parse("requires:\n  - id: milly.calendar\n    version: '>=0.2,<0.3'\n").unwrap();
        assert!(
            base.missing(&[ActivePlugin::new("milly.calendar", "0.2.1")])
                .is_none()
        );
        match base.missing(&[ActivePlugin::new("milly.calendar", "0.3.0")]) {
            Some(Missing::Version {
                requirement,
                active,
            }) => {
                assert_eq!(requirement.id, "milly.calendar");
                assert_eq!(active, "0.3.0");
            }
            _ => panic!("version mismatch must be reported"),
        }
        match base.missing(&[ActivePlugin::new("milly.calendar", "0.1.9")]) {
            Some(Missing::Version { active, .. }) => assert_eq!(active, "0.1.9"),
            _ => panic!("too old version must be reported"),
        }
    }

    #[test]
    fn version_constraints_support_comparators_wildcards_and_caret_tilde() {
        let matches = |range: &str, version: &str| {
            let base = Base::parse(&format!(
                "requires:\n  - id: demo.plugin\n    version: '{range}'\n"
            ))
            .unwrap();
            base.missing(&[ActivePlugin::new("demo.plugin", version)])
                .is_none()
        };
        assert!(matches(">=0.2,<0.3", "0.2.9"));
        assert!(!matches(">=0.2,<0.3", "0.3.0"));
        assert!(matches("=0.2", "0.2.0"));
        assert!(matches("0.2.0", "0.2.0"));
        assert!(!matches("0.2.0", "0.2.1"));
        assert!(matches(">0.1, <=0.2.0", "0.2"));
        assert!(!matches(">0.2", "0.2.0"));
        assert!(matches("*", "9.9.9"));
        assert!(matches("^0.2.0", "0.2.5"));
        assert!(!matches("^0.2.0", "0.3.0"));
        assert!(matches("^1.2.0", "1.9.0"));
        assert!(matches("~1.2.0", "1.2.9"));
        assert!(!matches("~1.2.0", "1.3.0"));
    }

    #[test]
    fn invalid_version_constraints_are_reported() {
        let base =
            Base::parse("requires:\n  - id: milly.calendar\n    version: '>=nope'\n").unwrap();
        assert!(matches!(
            base.missing(&[ActivePlugin::new("milly.calendar", "0.2.0")]),
            Some(Missing::Invalid { .. })
        ));
    }

    #[test]
    fn broken_yaml_or_expression_reports_a_clear_error() {
        let yaml = Base::parse("views: [").err().unwrap();
        assert!(yaml.contains("Invalid YAML"), "{yaml}");
        let expression = Base::parse("filters: 'type =='\n").err().unwrap();
        assert!(
            expression.contains("invalid filter expression"),
            "{expression}"
        );
        let filter = Base::parse("filters:\n  weird: x\n").err().unwrap();
        assert!(filter.contains("must contain"), "{filter}");
        let shape = Base::parse("- just a list").err().unwrap();
        assert!(shape.contains("mapping"), "{shape}");
    }

    #[test]
    fn table_and_list_views_are_recognised_and_unknown_types_dispatch() {
        assert!(matches!(
            Base::parse("views:\n  - type: table\n").unwrap().view,
            ViewKind::Table
        ));
        assert!(matches!(
            Base::parse("views:\n  - type: list\n    order: [file.name, rating]\n")
                .unwrap()
                .view,
            ViewKind::List
        ));
        assert!(matches!(
            Base::parse("views:\n  - type: Demo\n").unwrap().view,
            ViewKind::Plugin(kind) if kind == "demo"
        ));
        assert!(matches!(Base::parse("{}").unwrap().view, ViewKind::Table));
    }

    #[test]
    fn formulas_evaluate_in_filters_sorting_cells_and_summaries() {
        let mut first = note("a", "book", &["fiction"], 3.0);
        first.fields.push(NoteField {
            key: "price".into(),
            value: FieldValue::Number(10.0),
        });
        first.fields.push(NoteField {
            key: "quantity".into(),
            value: FieldValue::Number(2.0),
        });
        let mut second = note("b", "book", &["fiction"], 5.0);
        second.fields.push(NoteField {
            key: "price".into(),
            value: FieldValue::Number(3.0),
        });
        second.fields.push(NoteField {
            key: "quantity".into(),
            value: FieldValue::Number(5.0),
        });
        let notes = vec![first, second];
        let base = Base::parse(
            "filters: 'formula.total >= 15'\nformulas:\n  total: price * quantity\nproperties:\n  file.name: {}\n  formula.total: {}\nviews:\n  - type: table\n    order: [file.name, formula.total]\n    sort:\n      - property: formula.total\n        direction: desc\n    summaries:\n      formula.total: Sum\n",
        )
        .unwrap();
        let rows = base.rows(&notes);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].title, "a");
        assert_eq!(rows[1].title, "b");
        assert_eq!(base.cell(rows[0], "formula.total"), "20");
        assert_eq!(base.cell(rows[1], "formula.total"), "15");
        assert_eq!(
            base.summary_cell(&rows, "formula.total").as_deref(),
            Some("Sum: 35")
        );
    }

    #[test]
    fn summaries_merge_top_level_with_view_overrides_and_reject_unknown_names() {
        let base = Base::parse(
            "summaries:\n  rating: Sum\n  file.name: Count\nviews:\n  - type: table\n    order: [file.name, rating]\n    summaries:\n      rating: Average\n",
        )
        .unwrap();
        assert_eq!(base.summary_for("rating"), Some(Summary::Average));
        assert_eq!(base.summary_for("FILE.NAME"), Some(Summary::Count));
        let notes = vec![note("a", "book", &[], 3.0), note("b", "book", &[], 5.0)];
        let rows = base.rows(&notes);
        assert_eq!(
            base.summary_cell(&rows, "rating").as_deref(),
            Some("Avg: 4")
        );
        assert!(Summary::parse("median").is_none());
        let error = Base::parse("summaries:\n  rating: Median\n")
            .err()
            .expect("unsupported summary");
        assert!(error.contains("Unsupported summary"), "{error}");
        let error = Base::parse("summaries: [sum]\n")
            .err()
            .expect("summaries mapping");
        assert!(error.contains("mapping"), "{error}");
    }

    #[test]
    fn group_by_parses_mapping_shorthand_and_rejects_invalid_values() {
        let base = Base::parse(
            "views:\n  - type: table\n    groupBy:\n      property: status\n      direction: DESC\n",
        )
        .unwrap();
        let group = base.group_by.unwrap();
        assert_eq!(group.property, "status");
        assert!(group.descending);
        let base = Base::parse("views:\n  - type: table\n    groupBy: status\n").unwrap();
        let group = base.group_by.unwrap();
        assert_eq!(group.property, "status");
        assert!(!group.descending);
        let error = Base::parse("views:\n  - type: table\n    groupBy:\n      direction: asc\n")
            .err()
            .expect("missing groupBy property");
        assert!(error.contains("requires a string `property`"), "{error}");
        let error = Base::parse(
            "views:\n  - type: table\n    groupBy:\n      property: status\n      direction: sideways\n",
        )
        .err()
        .expect("invalid groupBy direction");
        assert!(error.contains("Invalid groupBy direction"), "{error}");
    }

    #[test]
    fn grouping_orders_values_and_keeps_blank_groups_last() {
        let notes = vec![
            note("done", "", &[], 1.0),
            note("active", "", &[], 2.0),
            note("blank", "", &[], 3.0),
        ];
        let mut notes = notes;
        notes[0].fields.push(NoteField {
            key: "status".into(),
            value: FieldValue::Text("done".into()),
        });
        notes[1].fields.push(NoteField {
            key: "status".into(),
            value: FieldValue::Text("active".into()),
        });
        let base = Base::parse(
            "formulas:\n  bucket: status\nviews:\n  - type: table\n    groupBy: formula.bucket\n",
        )
        .unwrap();
        let rows = base.rows(&notes);
        let groups = base.group_indices(&rows);
        let labels: Vec<&str> = groups.iter().map(|(label, _)| label.as_str()).collect();
        assert_eq!(labels, vec!["active", "done", "No value"]);
        let base = Base::parse(
            "views:\n  - type: table\n    groupBy:\n      property: status\n      direction: desc\n",
        )
        .unwrap();
        let groups = base.group_indices(&rows);
        let labels: Vec<&str> = groups.iter().map(|(label, _)| label.as_str()).collect();
        assert_eq!(labels, vec!["done", "active", "No value"]);
    }

    #[test]
    fn invalid_formulas_and_unknown_formula_references_report_clear_errors() {
        let error = Base::parse("formulas:\n  broken: price *\n")
            .err()
            .expect("formula syntax");
        assert!(error.contains("Invalid formula `broken`"), "{error}");
        let error = Base::parse("formulas:\n  broken: [1, 2]\n")
            .err()
            .expect("formula type");
        assert!(error.contains("must be a string expression"), "{error}");
        let error =
            Base::parse("views:\n  - type: table\n    order: [file.name, formula.missing]\n")
                .err()
                .expect("unknown formula in order");
        assert!(error.contains("Unknown formula `missing`"), "{error}");
        let error = Base::parse(
            "formulas:\n  total: '1'\nviews:\n  - type: table\n    summaries:\n      formula.other: Sum\n",
        )
        .err()
        .expect("unknown formula in summaries");
        assert!(error.contains("Unknown formula `other`"), "{error}");
        let error = Base::parse(
            "formulas:\n  total: '1'\nviews:\n  - type: table\n    groupBy: formula.other\n",
        )
        .err()
        .expect("unknown formula in groupBy");
        assert!(error.contains("Unknown formula `other`"), "{error}");
    }

    #[test]
    fn circular_formulas_resolve_to_empty_values_without_hanging() {
        let base = Base::parse("formulas:\n  a: formula.b + 1\n  b: formula.a + 1\n").unwrap();
        let note = note("a", "book", &[], 3.0);
        assert_eq!(base.value(&note, "formula.a"), Value::Missing);
        assert_eq!(base.cell(&note, "formula.a"), "");
    }

    #[test]
    fn five_thousand_notes_evaluate_formulas_grouping_and_summaries_quickly() {
        let notes: Vec<NoteEntry> = (0..5000)
            .map(|index| NoteEntry {
                path: format!("Books/{index}.md"),
                title: format!("Book {index}"),
                fields: vec![
                    NoteField {
                        key: "price".into(),
                        value: FieldValue::Number((index % 20) as f64 + 1.0),
                    },
                    NoteField {
                        key: "quantity".into(),
                        value: FieldValue::Number((index % 7 + 1) as f64),
                    },
                    NoteField {
                        key: "status".into(),
                        value: FieldValue::Text(
                            if index % 2 == 0 { "done" } else { "queued" }.into(),
                        ),
                    },
                ],
                modified_ms: 0,
            })
            .collect();
        let base = Base::parse(
            "formulas:\n  total: price * quantity\nviews:\n  - type: table\n    order: [file.name, formula.total]\n    sort:\n      - property: formula.total\n        direction: desc\n    groupBy:\n      property: status\n    summaries:\n      formula.total: Sum\n",
        )
        .unwrap();
        let started = std::time::Instant::now();
        let rows = base.rows(&notes);
        let groups = base.group_indices(&rows);
        let summary = base.summary_cell(&rows, "formula.total").expect("summary");
        assert_eq!(rows.len(), 5000);
        assert_eq!(groups.len(), 2);
        assert!(summary.starts_with("Sum: "), "{summary}");
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "5000 notes took {:?}",
            started.elapsed()
        );
    }
}
