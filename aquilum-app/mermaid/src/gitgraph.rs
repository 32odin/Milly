//! GitGraph parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{Direction, FamilyModel, GitBranch, GitCommit, GitGraph, GitMark, Scene, SourceMap};

struct GitFrontmatter {
    title: Option<String>,
    config: BTreeMap<String, String>,
}

fn read_frontmatter(lines: &[&str]) -> GitFrontmatter {
    let mut title = None;
    let mut config = BTreeMap::new();
    let mut stack: Vec<(usize, String)> = Vec::new();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, raw)) = trimmed.split_once(':') else {
            continue;
        };
        let indent = line.len() - line.trim_start().len();
        let key = key.trim();
        let value = unquote(raw.trim());
        while stack.last().is_some_and(|(level, _)| *level >= indent) {
            stack.pop();
        }
        if key.is_empty() {
            continue;
        }
        if value.is_empty() {
            stack.push((indent, key.to_owned()));
            continue;
        }
        let mut path: Vec<&str> = stack.iter().map(|(_, part)| part.as_str()).collect();
        path.push(key);
        let joined = path.join(".");
        if let Some(name) = joined.strip_prefix("config.gitGraph.") {
            config.insert(name.to_owned(), value);
        } else if joined == "title" {
            title = Some(value);
        }
    }
    GitFrontmatter { title, config }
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

fn attr(line: &str, key: &str) -> Option<String> {
    let mut search = 0usize;
    while let Some(found) = line[search..].find(key) {
        let at = search + found;
        let boundary = line[..at]
            .chars()
            .next_back()
            .is_none_or(char::is_whitespace);
        let after = at + key.len();
        let tail = line[after..].trim_start();
        if boundary && let Some(rest) = tail.strip_prefix(':') {
            let rest = rest.trim_start();
            if let Some(quoted) = rest.strip_prefix('"') {
                return Some(quoted.split('"').next().unwrap_or_default().to_owned());
            }
            return Some(
                rest.split_whitespace()
                    .next()
                    .unwrap_or_default()
                    .to_owned(),
            );
        }
        search = after;
    }
    None
}

fn commit_mark(line: &str, default: GitMark) -> GitMark {
    match attr(line, "type")
        .map(|value| value.to_ascii_uppercase())
        .as_deref()
    {
        Some("REVERSE") => GitMark::Reverse,
        Some("HIGHLIGHT") => GitMark::Highlight,
        Some("NORMAL") => GitMark::Normal,
        _ => default,
    }
}

pub(crate) fn parse(source: &str) -> Option<Scene> {
    parse_map(source, &mut SourceMap::default())
}

pub(crate) fn parse_with_source(source: &str, map: &mut SourceMap) -> Option<Scene> {
    parse_map(source, map)
}

fn parse_map(source: &str, map: &mut SourceMap) -> Option<Scene> {
    let lines: Vec<&str> = source.lines().collect();
    let mut start = 0usize;
    let mut front = GitFrontmatter {
        title: None,
        config: BTreeMap::new(),
    };
    if lines.first().map(|line| line.trim()) == Some("---")
        && let Some(end) = lines
            .iter()
            .skip(1)
            .position(|line| line.trim() == "---")
            .map(|at| at + 1)
    {
        front = read_frontmatter(&lines[1..end]);
        start = end + 1;
    }
    let body = &lines[start..];
    let header_index = body.iter().position(|line| {
        let trimmed = line.trim();
        !trimmed.is_empty() && !trimmed.starts_with("%%")
    })?;
    let header = body[header_index].trim();
    let mut header_words = header.split_whitespace();
    let keyword = header_words.next()?.to_ascii_lowercase();
    if keyword != "gitgraph" {
        return None;
    }
    let mut orientation = "LR".to_owned();
    for word in header_words {
        let token = word.trim_matches(':').to_ascii_uppercase();
        if matches!(token.as_str(), "LR" | "TB" | "BT") {
            orientation = token;
            break;
        }
    }
    let config = |key: &str| front.config.get(key).map(String::as_str);
    let flag = |key: &str, default: bool| {
        config(key).map_or(default, |value| {
            let value = value.trim().to_ascii_lowercase();
            !matches!(value.as_str(), "false" | "0" | "no" | "off")
        })
    };
    let main_branch_order = config("mainBranchOrder")
        .and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|value| value.is_finite())
        .unwrap_or(0.0);
    let main_branch_name = config("mainBranchName")
        .map(unquote)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "main".to_owned());
    let show_branches = flag("showBranches", true);
    let show_commit_label = flag("showCommitLabel", true);
    let parallel_commits = flag("parallelCommits", false);
    let rotate_commit_label = flag("rotateCommitLabel", true);
    let mut title = front.title;
    let mut metadata = BTreeMap::new();
    if let Some(title) = &title {
        metadata.insert("title".to_owned(), title.clone());
    }
    let mut directives = Vec::new();
    let mut branches: Vec<GitBranch> = vec![GitBranch {
        name: main_branch_name,
        order: None,
    }];
    let mut heads: Vec<Option<usize>> = vec![None];
    let mut current = 0usize;
    let mut commits: Vec<GitCommit> = Vec::new();
    for (offset, line) in body[header_index + 1..].iter().enumerate() {
        let line_no = start + header_index + 1 + offset;
        let trimmed = line.trim();
        if trimmed.is_empty() {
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
        let mut words = trimmed.split_whitespace();
        let command = words.next().unwrap_or_default().to_ascii_lowercase();
        let name = words.next().map(unquote);
        match command.as_str() {
            "commit" => {
                let id = attr(trimmed, "id");
                let tag = attr(trimmed, "tag");
                let mark = commit_mark(trimmed, GitMark::Normal);
                let parents = heads[current].into_iter().collect();
                commits.push(GitCommit {
                    lane: current,
                    parents,
                    id,
                    tag,
                    mark,
                });
                map.items.push(line_no);
                heads[current] = Some(commits.len() - 1);
            }
            "merge" => {
                let Some(target_name) = name else {
                    continue;
                };
                let Some(other) = branches
                    .iter()
                    .position(|branch| branch.name == target_name)
                else {
                    continue;
                };
                if other == current {
                    continue;
                }
                let mut parents: Vec<usize> = heads[current].into_iter().collect();
                parents.extend(heads[other]);
                let mark = commit_mark(trimmed, GitMark::Merge);
                commits.push(GitCommit {
                    lane: current,
                    parents,
                    id: attr(trimmed, "id"),
                    tag: attr(trimmed, "tag"),
                    mark,
                });
                map.items.push(line_no);
                heads[current] = Some(commits.len() - 1);
            }
            "cherry-pick" => {
                let Some(source_id) = attr(trimmed, "id") else {
                    continue;
                };
                let Some(source) = commits
                    .iter()
                    .position(|commit| commit.id.as_deref() == Some(source_id.as_str()))
                else {
                    continue;
                };
                if commits[source].lane == current || heads[current].is_none() {
                    continue;
                }
                if let Some(parent_id) = attr(trimmed, "parent") {
                    let Some(parent) = commits
                        .iter()
                        .position(|commit| commit.id.as_deref() == Some(parent_id.as_str()))
                    else {
                        continue;
                    };
                    if !commits[source].parents.contains(&parent) {
                        continue;
                    }
                } else if commits[source].parents.len() > 1 {
                    continue;
                }
                let mut parents: Vec<usize> = heads[current].into_iter().collect();
                parents.push(source);
                let tag = attr(trimmed, "tag").or_else(|| commits[source].id.clone());
                commits.push(GitCommit {
                    lane: current,
                    parents,
                    id: None,
                    tag,
                    mark: GitMark::Pick,
                });
                map.items.push(line_no);
                heads[current] = Some(commits.len() - 1);
            }
            "branch" => {
                let Some(branch_name) = name else {
                    continue;
                };
                if let Some(existing) = branches
                    .iter()
                    .position(|branch| branch.name == branch_name)
                {
                    current = existing;
                    continue;
                }
                let order = attr(trimmed, "order")
                    .and_then(|value| value.parse::<f64>().ok())
                    .filter(|value| value.is_finite());
                map.nodes.insert(branch_name.clone(), line_no);
                branches.push(GitBranch {
                    name: branch_name,
                    order,
                });
                heads.push(heads[current]);
                current = branches.len() - 1;
            }
            "checkout" | "switch" => {
                let Some(branch_name) = name else {
                    continue;
                };
                if let Some(index) = branches
                    .iter()
                    .position(|branch| branch.name == branch_name)
                {
                    current = index;
                }
            }
            _ => {}
        }
    }
    let direction = match orientation.as_str() {
        "TB" => Direction::TopDown,
        "BT" => Direction::BottomTop,
        _ => Direction::LeftRight,
    };
    Some(Scene {
        family: "gitgraph".to_owned(),
        direction,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::GitGraph(GitGraph {
            branches,
            commits,
            orientation,
            show_branches,
            show_commit_label,
            parallel_commits,
            rotate_commit_label,
            main_branch_order,
        })),
    })
}
