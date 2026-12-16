//! Bases YAML: filters, table columns, sorting and limit.

use std::cmp::Ordering;

use milly_api::{ActivePlugin, NoteEntry};
use yaml_rust2::yaml::Hash;
use yaml_rust2::{Yaml, YamlLoader};

use super::filter::{self, Filter, Value};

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

pub(crate) struct Base {
    pub(crate) filter: Filter,
    pub(crate) columns: Vec<String>,
    pub(crate) sort: Vec<(String, bool)>,
    pub(crate) limit: Option<usize>,
    pub(crate) requires: Vec<Requirement>,
    /// The first `views[].type`; `None`/`table` uses the built-in table.
    pub(crate) view: Option<String>,
}

impl Base {
    pub(crate) fn parse(body: &str) -> Option<Base> {
        let documents = YamlLoader::load_from_str(body).ok()?;
        let document = documents.first()?;
        let hash = document.as_hash()?;
        let filter = match get(hash, "filters") {
            Some(node) => filter_node(node)?,
            None => Filter::True,
        };
        let view = view(hash);
        Some(Base {
            filter,
            columns: columns(hash, view),
            sort: sort(view),
            limit: limit(view),
            requires: requirements(get(hash, "requires")),
            view: view
                .and_then(view_type)
                .filter(|kind| !kind.trim().is_empty())
                .map(|kind| kind.trim().to_ascii_lowercase()),
        })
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
                return Some(Missing::Invalid { requirement: required });
            };
            let compatible = Version::parse(&active.version)
                .is_some_and(|version| requirement.matches(version));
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
        let mut rows: Vec<&NoteEntry> = notes
            .iter()
            .filter(|note| self.filter.matches(note))
            .collect();
        if !self.sort.is_empty() {
            rows.sort_by(|left, right| compare(left, right, &self.sort));
        }
        if let Some(limit) = self.limit {
            rows.truncate(limit);
        }
        rows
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

fn compare(left: &NoteEntry, right: &NoteEntry, sort: &[(String, bool)]) -> Ordering {
    for (property, descending) in sort {
        let (left, right) = (
            filter::value_of(left, property),
            filter::value_of(right, property),
        );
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

fn filter_node(node: &Yaml) -> Option<Filter> {
    match node {
        Yaml::String(expression) => filter::parse(expression),
        Yaml::Array(items) => Some(Filter::All(
            items.iter().map(filter_node).collect::<Option<_>>()?,
        )),
        Yaml::Boolean(true) => Some(Filter::True),
        Yaml::Hash(hash) => {
            if let Some(value) = get(hash, "and") {
                Some(Filter::All(list(value)?))
            } else if let Some(value) = get(hash, "or") {
                Some(Filter::Any(list(value)?))
            } else if let Some(value) = get(hash, "not") {
                Some(Filter::Not(Box::new(filter_node(value)?)))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn list(node: &Yaml) -> Option<Vec<Filter>> {
    node.as_vec()?
        .iter()
        .map(filter_node)
        .collect::<Option<_>>()
}

fn view(hash: &Hash) -> Option<&Hash> {
    get(hash, "views")?
        .as_vec()?
        .iter()
        .find_map(Yaml::as_hash)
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

fn get<'a>(hash: &'a Hash, key: &str) -> Option<&'a Yaml> {
    hash.iter()
        .find(|(name, _)| {
            name.as_str()
                .is_some_and(|name| name.eq_ignore_ascii_case(key))
        })
        .map(|(_, value)| value)
}

fn view_type(hash: &Hash) -> Option<&str> {
    get(hash, "type").and_then(Yaml::as_str)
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
        assert!(base
            .missing(&[
                ActivePlugin::new("milly.dataview", "0.1.0"),
                ActivePlugin::new("milly.calendar", "0.2.0"),
            ])
            .is_none());
    }

    #[test]
    fn required_versions_must_satisfy_the_constraint() {
        let base = Base::parse(
            "requires:\n  - id: milly.calendar\n    version: '>=0.2,<0.3'\n",
        )
        .unwrap();
        assert!(base
            .missing(&[ActivePlugin::new("milly.calendar", "0.2.1")])
            .is_none());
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
        let base = Base::parse(
            "requires:\n  - id: milly.calendar\n    version: '>=nope'\n",
        )
        .unwrap();
        assert!(matches!(
            base.missing(&[ActivePlugin::new("milly.calendar", "0.2.0")]),
            Some(Missing::Invalid { .. })
        ));
    }

    #[test]
    fn broken_yaml_or_expression_is_not_rendered() {
        assert!(Base::parse("views: [").is_none());
        assert!(Base::parse("filters: 'type =='\n").is_none());
        assert!(Base::parse("filters:\n  weird: x\n").is_none());
    }
}
