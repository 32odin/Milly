//! Local semantic search over Markdown notes (E8).
//!
//! The model pack is a user-supplied JSON file of token vectors; it is not
//! bundled with Milly and no network is used here. The index is a rebuildable,
//! deletable file in the device-local app data directory. Chunks keep their
//! source path, line and byte range so callers can jump to the fragment.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::search::paths::markdown_files;
use crate::state_file;

pub const MODEL_FILE: &str = "model.json";
pub const INDEX_FILE: &str = "index.json";
const INDEX_VERSION: u32 = 1;
const MAX_DIMENSIONS: usize = 1024;
const MAX_CHUNK_CHARS: usize = 1600;

#[derive(Clone, Debug)]
pub struct Model {
    pub name: String,
    pub dimensions: usize,
    pub hash: String,
    vectors: BTreeMap<String, Vec<f32>>,
}

#[derive(Deserialize)]
struct RawModel {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    dimensions: Option<usize>,
    #[serde(default, alias = "tokens")]
    vectors: BTreeMap<String, Vec<f32>>,
}

impl Model {
    pub fn from_text(text: &str) -> Result<Model, String> {
        let raw: RawModel = serde_json::from_str(text)
            .map_err(|error| format!("invalid semantic model: {error}"))?;
        if raw.vectors.is_empty() {
            return Err("semantic model has no token vectors".into());
        }
        let inferred = raw.vectors.values().next().map(Vec::len).unwrap_or(0);
        let dimensions = raw.dimensions.unwrap_or(inferred);
        if dimensions == 0 || dimensions > MAX_DIMENSIONS {
            return Err(format!(
                "semantic model dimensions must be in 1..={MAX_DIMENSIONS}"
            ));
        }
        let mut vectors = BTreeMap::new();
        for (token, vector) in raw.vectors {
            if vector.len() != dimensions {
                return Err(format!(
                    "semantic vector for `{token}` has {} values, expected {dimensions}",
                    vector.len()
                ));
            }
            if vector.iter().any(|value| !value.is_finite()) {
                return Err(format!("semantic vector for `{token}` is not finite"));
            }
            let norm = vector.iter().map(|value| value * value).sum::<f32>().sqrt();
            if norm <= f32::EPSILON {
                continue;
            }
            let normalized = vector.iter().map(|value| value / norm).collect();
            vectors.insert(token.to_lowercase(), normalized);
        }
        if vectors.is_empty() {
            return Err("semantic model has no usable token vectors".into());
        }
        Ok(Model {
            name: raw.name.unwrap_or_else(|| "local".into()),
            dimensions,
            hash: crate::files::document::hash_bytes(text.as_bytes()),
            vectors,
        })
    }

    pub fn load(path: &Path) -> Result<Model, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        Model::from_text(&text)
    }

    pub fn token_count(&self) -> usize {
        self.vectors.len()
    }

    pub fn embed(&self, text: &str) -> Vec<f32> {
        let mut out = vec![0.0_f32; self.dimensions];
        let mut known = 0usize;
        for token in tokens(text) {
            if let Some(vector) = self.vectors.get(&token) {
                known += 1;
                for (slot, value) in out.iter_mut().zip(vector) {
                    *slot += *value;
                }
            }
        }
        if known == 0 {
            return out;
        }
        let norm = out.iter().map(|value| value * value).sum::<f32>().sqrt();
        if norm > f32::EPSILON {
            for value in &mut out {
                *value /= norm;
            }
        }
        out
    }
}

fn tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for ch in text.to_lowercase().chars() {
        if ch.is_alphanumeric() || ch == '_' {
            current.push(ch);
        } else if !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

pub fn root(data_dir: &Path) -> PathBuf {
    data_dir.join("semantic")
}

pub fn model_path(data_dir: &Path) -> PathBuf {
    root(data_dir).join(MODEL_FILE)
}

pub fn index_path(data_dir: &Path) -> PathBuf {
    root(data_dir).join(INDEX_FILE)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub name: String,
    pub dimensions: usize,
    pub tokens: usize,
    pub bytes: u64,
}

pub fn model_info(model: &Model, data_dir: &Path) -> ModelInfo {
    ModelInfo {
        name: model.name.clone(),
        dimensions: model.dimensions,
        tokens: model.token_count(),
        bytes: std::fs::metadata(model_path(data_dir))
            .map(|meta| meta.len())
            .unwrap_or(0),
    }
}

/// Load the optional model pack from `<data>/semantic/model.json`.
pub fn load_model(data_dir: &Path) -> Result<Option<Model>, String> {
    let path = model_path(data_dir);
    if !path.is_file() {
        return Ok(None);
    }
    Model::load(&path).map(Some)
}

pub fn install_model(data_dir: &Path, source: &Path) -> Result<ModelInfo, String> {
    let text = std::fs::read_to_string(source)
        .map_err(|error| format!("{}: {error}", source.display()))?;
    let model = Model::from_text(&text)?;
    let dir = root(data_dir);
    std::fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let path = model_path(data_dir);
    crate::files::document::write_content_atomic(&path, &text, None)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(model_info(&model, data_dir))
}

pub fn remove_model(data_dir: &Path) -> Result<bool, String> {
    remove_data_file(data_dir, &model_path(data_dir))
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Chunk {
    pub path: String,
    pub line: usize,
    pub byte_start: usize,
    pub byte_end: usize,
    pub heading: Option<String>,
    pub excerpt: String,
    pub vector: Vec<f32>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Index {
    pub version: u32,
    pub model: String,
    pub root: String,
    pub chunks: Vec<Chunk>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IndexStats {
    pub documents: usize,
    pub chunks: usize,
    pub dimensions: usize,
    pub vector_bytes: usize,
    pub memory_bytes: usize,
    pub file_bytes: u64,
    pub bytes: u64,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub model: Option<ModelInfo>,
    pub index: Option<IndexStats>,
}

pub fn status(data_dir: &Path) -> Status {
    let model = load_model(data_dir).ok().flatten();
    let index = load_index(data_dir).ok().flatten();
    Status {
        model: model.as_ref().map(|model| model_info(model, data_dir)),
        index: index.as_ref().map(|index| index_stats(index, data_dir)),
    }
}

pub fn chunk_text(text: &str, path: &str, model: &Model) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    let mut heading: Option<String> = None;
    let mut block = String::new();
    let mut block_start = 0usize;
    let mut block_line = 1usize;
    let mut offset = 0usize;
    let mut line = 1usize;
    for raw in text.split_inclusive('\n') {
        let trimmed = raw.trim();
        let line_no = line;
        line += raw.bytes().filter(|byte| *byte == b'\n').count();
        if trimmed.is_empty() {
            if !block.is_empty() {
                push_chunk(
                    &mut chunks,
                    path,
                    block_start,
                    block_line,
                    offset,
                    heading.as_deref(),
                    &block,
                    model,
                );
                block.clear();
            }
            offset += raw.len();
            continue;
        }
        if let Some(title) = trimmed.strip_prefix('#') {
            if !block.is_empty() {
                push_chunk(
                    &mut chunks,
                    path,
                    block_start,
                    block_line,
                    offset,
                    heading.as_deref(),
                    &block,
                    model,
                );
                block.clear();
            }
            let title = title.trim().trim_end_matches('#').trim();
            heading = (!title.is_empty()).then(|| title.to_owned());
            offset += raw.len();
            continue;
        }
        if block.is_empty() {
            block_start = offset;
            block_line = line_no;
        }
        block.push_str(raw);
        if block.chars().count() >= MAX_CHUNK_CHARS {
            let end = offset + raw.len();
            push_chunk(
                &mut chunks,
                path,
                block_start,
                block_line,
                end,
                heading.as_deref(),
                &block,
                model,
            );
            block.clear();
        }
        offset += raw.len();
    }
    if !block.is_empty() {
        push_chunk(
            &mut chunks,
            path,
            block_start,
            block_line,
            offset,
            heading.as_deref(),
            &block,
            model,
        );
    }
    chunks
}

fn push_chunk(
    chunks: &mut Vec<Chunk>,
    path: &str,
    start: usize,
    line: usize,
    end: usize,
    heading: Option<&str>,
    block: &str,
    model: &Model,
) {
    let trimmed = block.trim();
    if trimmed.is_empty() {
        return;
    }
    let embedding = match heading {
        Some(heading) => format!("{heading}\n{trimmed}"),
        None => trimmed.to_owned(),
    };
    let vector = model.embed(&embedding);
    if vector.iter().all(|value| *value == 0.0) {
        return;
    }
    let excerpt: String = trimmed
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .chars()
        .take(180)
        .collect();
    chunks.push(Chunk {
        path: path.to_owned(),
        line,
        byte_start: start,
        byte_end: end,
        heading: heading.map(str::to_owned),
        excerpt,
        vector,
    });
}

/// Walk the vault and build a fresh in-memory index (no files are changed).
pub fn build_index(vault_root: &Path, model: &Model) -> Result<Index, String> {
    if !vault_root.is_dir() {
        return Err(format!("vault is not a folder: {}", vault_root.display()));
    }
    let mut chunks = Vec::new();
    for path in markdown_files(vault_root) {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let relative = path
            .strip_prefix(vault_root)
            .map(crate::search::paths::slash_path)
            .unwrap_or_else(|_| crate::search::paths::slash_path(&path));
        chunks.extend(chunk_text(&text, &relative, model));
    }
    chunks.sort_by(|left, right| {
        left.path
            .cmp(&right.path)
            .then(left.byte_start.cmp(&right.byte_start))
    });
    Ok(Index {
        version: INDEX_VERSION,
        model: model.hash.clone(),
        root: vault_root.display().to_string(),
        chunks,
    })
}

pub fn index_stats(index: &Index, data_dir: &Path) -> IndexStats {
    let documents: BTreeSet<&str> = index
        .chunks
        .iter()
        .map(|chunk| chunk.path.as_str())
        .collect();
    let vector_bytes = index
        .chunks
        .iter()
        .map(|chunk| chunk.vector.len() * std::mem::size_of::<f32>())
        .sum();
    let string_bytes: usize = index
        .chunks
        .iter()
        .map(|chunk| {
            chunk.path.len() + chunk.excerpt.len() + chunk.heading.as_ref().map_or(0, String::len)
        })
        .sum();
    let memory_bytes = std::mem::size_of::<Index>()
        + index.chunks.len() * std::mem::size_of::<Chunk>()
        + vector_bytes
        + string_bytes;
    let file_bytes = std::fs::metadata(index_path(data_dir))
        .map(|meta| meta.len())
        .unwrap_or(0);
    IndexStats {
        documents: documents.len(),
        chunks: index.chunks.len(),
        dimensions: index.chunks.first().map_or(0, |chunk| chunk.vector.len()),
        vector_bytes,
        memory_bytes,
        file_bytes,
        bytes: file_bytes,
    }
}

pub fn save_index(data_dir: &Path, index: &Index) -> Result<IndexStats, String> {
    let dir = root(data_dir);
    std::fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let path = index_path(data_dir);
    state_file::save(&path, index)?;
    Ok(index_stats(index, data_dir))
}

pub fn load_index(data_dir: &Path) -> Result<Option<Index>, String> {
    let path = index_path(data_dir);
    if !path.is_file() {
        return Ok(None);
    }
    let text =
        std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let index: Index =
        serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
    if index.version != INDEX_VERSION {
        return Err(format!(
            "semantic index version {} is not supported; rebuild it",
            index.version
        ));
    }
    Ok(Some(index))
}

pub fn rebuild_index(
    data_dir: &Path,
    vault_root: &Path,
    model: &Model,
) -> Result<IndexStats, String> {
    let index = build_index(vault_root, model)?;
    save_index(data_dir, &index)
}

pub fn remove_index(data_dir: &Path) -> Result<bool, String> {
    remove_data_file(data_dir, &index_path(data_dir))
}

fn remove_data_file(data_dir: &Path, path: &Path) -> Result<bool, String> {
    match std::fs::remove_file(path) {
        Ok(()) => {
            let _ = std::fs::remove_dir(root(data_dir));
            Ok(true)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub path: String,
    pub line: usize,
    pub byte_start: usize,
    pub byte_end: usize,
    pub heading: Option<String>,
    pub excerpt: String,
    pub score: f32,
}

pub fn search_index(index: &Index, model: &Model, query: &str, limit: usize) -> Vec<SearchHit> {
    let query_vector = model.embed(query);
    if query_vector.iter().all(|value| *value == 0.0) {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for chunk in &index.chunks {
        if chunk.vector.len() != query_vector.len() {
            continue;
        }
        let score: f32 = chunk
            .vector
            .iter()
            .zip(&query_vector)
            .map(|(left, right)| left * right)
            .sum();
        if score > 0.0 {
            hits.push(SearchHit {
                path: chunk.path.clone(),
                line: chunk.line,
                byte_start: chunk.byte_start,
                byte_end: chunk.byte_end,
                heading: chunk.heading.clone(),
                excerpt: chunk.excerpt.clone(),
                score,
            });
        }
    }
    hits.sort_by(|left, right| {
        descending(f64::from(left.score), f64::from(right.score))
            .then_with(|| left.path.cmp(&right.path))
            .then(left.line.cmp(&right.line))
    });
    hits.truncate(limit.clamp(1, 50));
    hits
}

pub fn search(data_dir: &Path, query: &str, limit: usize) -> Result<Vec<SearchHit>, String> {
    let Some(model) = load_model(data_dir)? else {
        return Err(format!(
            "semantic model is not installed; put a JSON model pack at {} or run `milly-cli semantic model install <file>`",
            model_path(data_dir).display()
        ));
    };
    let Some(index) = load_index(data_dir)? else {
        return Err("semantic index is missing; run `milly-cli semantic index --rebuild`".into());
    };
    if index.model != model.hash {
        return Err("semantic index was built with another model; rebuild it with `semantic index --rebuild`".into());
    }
    Ok(search_index(&index, &model, query, limit))
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LexicalHit {
    pub path: String,
    pub title: String,
    pub snippet: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HybridHit {
    pub path: String,
    pub line: Option<usize>,
    pub byte_start: Option<usize>,
    pub byte_end: Option<usize>,
    pub heading: Option<String>,
    pub excerpt: String,
    pub score: f64,
    pub semantic: bool,
    pub lexical: bool,
}

/// Fuse semantic chunks with FTS results while keeping source fragments.
/// Lexical-only results remain visible; matches present in both get a boost.
pub fn hybrid(semantic: &[SearchHit], lexical: &[LexicalHit], limit: usize) -> Vec<HybridHit> {
    let mut merged: BTreeMap<String, HybridHit> = BTreeMap::new();
    for (rank, hit) in semantic.iter().enumerate() {
        let score = f64::from(hit.score) + 0.5 / (rank as f64 + 1.0);
        merged.insert(
            hit.path.clone(),
            HybridHit {
                path: hit.path.clone(),
                line: Some(hit.line),
                byte_start: Some(hit.byte_start),
                byte_end: Some(hit.byte_end),
                heading: hit.heading.clone(),
                excerpt: hit.excerpt.clone(),
                score,
                semantic: true,
                lexical: false,
            },
        );
    }
    for (rank, hit) in lexical.iter().enumerate() {
        let boost = 0.3 / (rank as f64 + 1.0);
        if let Some(existing) = merged.get_mut(&hit.path) {
            existing.lexical = true;
            existing.score += boost;
        } else {
            merged.insert(
                hit.path.clone(),
                HybridHit {
                    path: hit.path.clone(),
                    line: None,
                    byte_start: None,
                    byte_end: None,
                    heading: None,
                    excerpt: hit.snippet.clone(),
                    score: 0.4 / (rank as f64 + 1.0),
                    semantic: false,
                    lexical: true,
                },
            );
        }
        let _ = &hit.title;
    }
    let mut hits: Vec<HybridHit> = merged.into_values().collect();
    hits.sort_by(|left, right| {
        descending(left.score, right.score).then_with(|| left.path.cmp(&right.path))
    });
    hits.truncate(limit.clamp(1, 50));
    hits
}

fn descending(left: f64, right: f64) -> std::cmp::Ordering {
    right
        .partial_cmp(&left)
        .unwrap_or(std::cmp::Ordering::Equal)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODEL: &str = r#"{
        "name": "fixture",
        "dimensions": 4,
        "vectors": {
            "rust": [1, 0, 0, 0],
            "search": [0.8, 0.2, 0, 0],
            "gil": [0, 1, 0, 0],
            "tea": [0, 0, 1, 0],
            "garden": [0, 0, 0, 1]
        }
    }"#;

    #[test]
    fn model_validates_dimensions_and_embeds_normalized_vectors() {
        let model = Model::from_text(MODEL).unwrap();
        assert_eq!(model.dimensions, 4);
        let vector = model.embed("Rust");
        assert!((vector[0] - 1.0).abs() < 1e-5, "{vector:?}");
        assert!(vector.iter().all(|value| value.is_finite()));
        assert!(vector.iter().map(|value| value * value).sum::<f32>() <= 1.0001);
        assert!(Model::from_text(r#"{"vectors":{"x":[1,2]},"dimensions":1}"#).is_err());
        assert!(Model::from_text(r#"{"vectors":{}}"#).is_err());
    }

    #[test]
    fn missing_model_and_index_are_explicit_and_removable() {
        let data = tempfile::tempdir().unwrap();
        assert!(load_model(data.path()).unwrap().is_none());
        let error = search(data.path(), "rust", 5).unwrap_err();
        assert!(error.contains("model is not installed"), "{error}");
        let source = data.path().join("source.json");
        std::fs::write(&source, MODEL).unwrap();
        let info = install_model(data.path(), &source).unwrap();
        assert_eq!(info.dimensions, 4);
        assert!(load_model(data.path()).unwrap().is_some());
        let error = search(data.path(), "rust", 5).unwrap_err();
        assert!(error.contains("index is missing"), "{error}");
        assert!(remove_model(data.path()).unwrap());
        assert!(!remove_model(data.path()).unwrap());
    }

    #[test]
    fn index_keeps_source_fragments_searches_and_hybridizes_with_fts() {
        let vault = tempfile::tempdir().unwrap();
        std::fs::write(
            vault.path().join("Code.md"),
            "# Rust\n\nRust search finds needles in the code.\n\nSecond paragraph about rust.\n",
        )
        .unwrap();
        std::fs::write(
            vault.path().join("Garden.md"),
            "# Garden\n\nGil tea in the garden.\n",
        )
        .unwrap();
        let data = tempfile::tempdir().unwrap();
        let source = data.path().join("source.json");
        std::fs::write(&source, MODEL).unwrap();
        install_model(data.path(), &source).unwrap();
        let model = load_model(data.path()).unwrap().unwrap();
        let index = build_index(vault.path(), &model).unwrap();
        assert_eq!(index.chunks.len(), 3, "{:?}", index.chunks);
        let code = index
            .chunks
            .iter()
            .find(|chunk| chunk.path == "Code.md" && chunk.excerpt.contains("Rust search"))
            .unwrap();
        assert_eq!(code.line, 3);
        assert_eq!(
            &std::fs::read_to_string(vault.path().join("Code.md")).unwrap()
                [code.byte_start..code.byte_end]
                .trim(),
            &code.excerpt.lines().next().unwrap().to_string()
        );
        let stats = save_index(data.path(), &index).unwrap();
        assert_eq!(stats.documents, 2);
        assert!(stats.memory_bytes > 0 && stats.file_bytes > 0);
        assert!(stats.vector_bytes >= 12);
        let hits = search(data.path(), "rust search", 5).unwrap();
        assert_eq!(hits[0].path, "Code.md");
        assert!(hits[0].line > 0);

        let lexical = vec![LexicalHit {
            path: "Other.md".into(),
            title: "Other".into(),
            snippet: "lexical only result".into(),
        }];
        let fused = hybrid(&hits, &lexical, 10);
        assert!(fused
            .iter()
            .any(|hit| hit.path == "Code.md" && hit.semantic && hit.lexical == false));
        assert!(fused
            .iter()
            .any(|hit| hit.path == "Other.md" && hit.lexical && !hit.semantic));
        // A lexical hit for the same path boosts it and marks both sources.
        let shared = hybrid(
            &hits,
            &[LexicalHit {
                path: "Code.md".into(),
                title: "Code".into(),
                snippet: "rust".into(),
            }],
            10,
        );
        assert!(shared[0].lexical && shared[0].semantic);
        assert!(remove_index(data.path()).unwrap());
        assert!(remove_index(data.path()).unwrap() == false);
        assert!(status(data.path()).index.is_none());
    }

    #[test]
    fn model_change_and_removed_documents_invalidate_or_rebuild_the_index() {
        let vault = tempfile::tempdir().unwrap();
        std::fs::write(vault.path().join("A.md"), "rust search\n").unwrap();
        let data = tempfile::tempdir().unwrap();
        let source = data.path().join("source.json");
        std::fs::write(&source, MODEL).unwrap();
        install_model(data.path(), &source).unwrap();
        let model = load_model(data.path()).unwrap().unwrap();
        rebuild_index(data.path(), vault.path(), &model).unwrap();
        assert_eq!(search(data.path(), "rust", 5).unwrap().len(), 1);
        std::fs::write(
            &source,
            MODEL.replace("\"rust\": [1, 0, 0, 0]", "\"rust\": [0, 1, 0, 0]"),
        )
        .unwrap();
        install_model(data.path(), &source).unwrap();
        let error = search(data.path(), "rust", 5).unwrap_err();
        assert!(error.contains("another model"), "{error}");
        let model = load_model(data.path()).unwrap().unwrap();
        rebuild_index(data.path(), vault.path(), &model).unwrap();
        assert_eq!(search(data.path(), "rust", 5).unwrap().len(), 1);
        std::fs::write(vault.path().join("A.md"), "garden tea\n").unwrap();
        rebuild_index(data.path(), vault.path(), &model).unwrap();
        assert!(search(data.path(), "rust", 5).unwrap().is_empty());
        assert_eq!(search(data.path(), "garden", 5).unwrap().len(), 1);
    }
}
