use std::collections::HashMap;
use std::path::{Path, PathBuf};

use aquilum_core::Core;
use aquilum_core::files::document::read_text;
use aquilum_core::search::models::{SearchIndexStatus, SearchResponse, SearchResult};
use aquilum_core::search::paths::{strip_root, title};
use aquilum_core::semantic::{self, HybridHit, LexicalHit, SearchHit};
use aquilum_core::text::utf16::utf16_len;

use super::{Answer, Failure, SearchRow, SemanticProblem};

const LIMIT: usize = 50;

pub(super) fn search(
    core: &Core,
    workspace: &Path,
    query: &str,
    lexical: Option<SearchResponse>,
) -> Result<Answer, Failure> {
    let data = core.data_dir();
    let model = match semantic::load_model(data) {
        Ok(Some(model)) => model,
        Ok(None) => return Err(Failure::Semantic(SemanticProblem::ModelMissing)),
        Err(error) => return Err(Failure::Semantic(SemanticProblem::Unavailable(error))),
    };
    let index = match semantic::load_index(data) {
        Ok(Some(index)) => index,
        Ok(None) => return Err(Failure::Semantic(SemanticProblem::IndexMissing)),
        Err(error) => return Err(Failure::Semantic(SemanticProblem::Unavailable(error))),
    };
    if index.model != model.hash {
        return Err(Failure::Semantic(SemanticProblem::IndexMismatch));
    }
    let root = PathBuf::from(&index.root);
    let mut hits = semantic::search_index(&index, &model, query, LIMIT);
    hits.retain(|hit| within(workspace, &root.join(&hit.path)));
    let Some(lexical) = lexical else {
        let mut cache = HashMap::new();
        let rows = hits
            .into_iter()
            .map(|hit| semantic_row(&root, hit, &mut cache))
            .collect();
        return Ok(Answer {
            rows,
            terms: Vec::new(),
            status: SearchIndexStatus::idle(),
        });
    };
    let SearchResponse {
        query_terms,
        results: lexical_results,
        status,
        ..
    } = lexical;
    let mut cache = HashMap::new();
    let mut semantic_hits = Vec::with_capacity(hits.len());
    for mut hit in hits {
        hit.path = root.join(&hit.path).to_string_lossy().into_owned();
        semantic_hits.push(hit);
    }
    let lexical_hits: Vec<LexicalHit> = lexical_results
        .iter()
        .map(|result| LexicalHit {
            path: result.path.clone(),
            title: result.title.clone(),
            snippet: result.snippet.clone(),
        })
        .collect();
    let lexical_by_path: HashMap<&str, &SearchResult> = lexical_results
        .iter()
        .map(|result| (result.path.as_str(), result))
        .collect();
    let merged = semantic::hybrid(&semantic_hits, &lexical_hits, LIMIT);
    let rows = merged
        .into_iter()
        .map(|hit| hybrid_row(hit, &lexical_by_path, &mut cache))
        .collect();
    Ok(Answer {
        rows,
        terms: query_terms,
        status,
    })
}

fn semantic_row(root: &Path, hit: SearchHit, cache: &mut HashMap<PathBuf, String>) -> SearchRow {
    let path = root.join(&hit.path);
    let offset = offset_for(&path, hit.line, cache);
    SearchRow {
        result: SearchResult {
            path: path.to_string_lossy().into_owned(),
            title: title(&path),
            extension: extension(&path),
            snippet: hit.excerpt,
            match_count: 1,
            match_offset: offset,
            heading: hit.heading,
            matched_terms: Vec::new(),
        },
        line: Some(hit.line),
        semantic: true,
        lexical: false,
    }
}

fn hybrid_row(
    hit: HybridHit,
    lexical: &HashMap<&str, &SearchResult>,
    cache: &mut HashMap<PathBuf, String>,
) -> SearchRow {
    let path = PathBuf::from(&hit.path);
    let existing = lexical.get(hit.path.as_str()).copied();
    let offset = match hit.line {
        Some(line) => offset_for(&path, line, cache),
        None => existing.map_or(0, |result| result.match_offset),
    };
    let (title, extension, match_count) = match existing {
        Some(result) => (
            result.title.clone(),
            result.extension.clone(),
            result.match_count,
        ),
        None => (title(&path), extension(&path), 1),
    };
    SearchRow {
        result: SearchResult {
            path: hit.path,
            title,
            extension,
            snippet: hit.excerpt,
            match_count,
            match_offset: offset,
            heading: hit.heading,
            matched_terms: Vec::new(),
        },
        line: hit.line,
        semantic: hit.semantic,
        lexical: hit.lexical,
    }
}

fn within(workspace: &Path, path: &Path) -> bool {
    strip_root(workspace, path).is_some()
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_owned()
}

fn offset_for(path: &Path, line: usize, cache: &mut HashMap<PathBuf, String>) -> usize {
    let text = cache
        .entry(path.to_path_buf())
        .or_insert_with(|| read_text(path).unwrap_or_default());
    let byte = line_start(text, line);
    utf16_len(&text[..byte])
}

fn line_start(text: &str, line: usize) -> usize {
    if line <= 1 {
        return 0;
    }
    let mut offset = 0;
    for (index, raw) in text.split_inclusive('\n').enumerate() {
        if index + 1 == line {
            return offset;
        }
        offset += raw.len();
    }
    offset
}

#[cfg(test)]
mod tests {
    use super::line_start;

    #[test]
    fn line_starts_follow_newlines() {
        let text = "one\ntwo\nthree";
        assert_eq!(line_start(text, 1), 0);
        assert_eq!(line_start(text, 2), 4);
        assert_eq!(line_start(text, 3), 8);
        assert_eq!(line_start(text, 4), text.len());
    }
}
