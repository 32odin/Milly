use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use super::text::{decode, numeric_entities, parse_xml};

const HEAD: u64 = 64 * 1024;

pub fn title(path: &Path) -> Option<String> {
    static KNOWN: OnceLock<Mutex<HashMap<PathBuf, Option<String>>>> = OnceLock::new();
    let known = KNOWN.get_or_init(Mutex::default);
    if let Some(found) = known.lock().ok()?.get(path) {
        return found.clone();
    }
    let found = read(path)
        .map(|raw| raw.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|title| !title.is_empty());
    known.lock().ok()?.insert(path.to_path_buf(), found.clone());
    found
}

fn read(path: &Path) -> Option<String> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "epub" => super::epub::Epub::open(std::fs::read(path).ok()?)?.title,
        "fb2" => fb2(&decode(&head(path)?)),
        "mobi" | "azw3" | "azw" | "prc" => mobi(&head(path)?),
        _ => None,
    }
}

fn head(path: &Path) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(HEAD)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(bytes)
}

fn fb2(text: &str) -> Option<String> {
    let inner = text
        .split_once("<book-title")?
        .1
        .split_once('>')?
        .1
        .split_once("</book-title>")?
        .0;
    let wrapped = format!("<t>{}</t>", numeric_entities(inner));
    Some(parse_xml(&wrapped)?.root_element().text()?.to_owned())
}

fn mobi(data: &[u8]) -> Option<String> {
    let at = |offset: usize| {
        Some(u32::from_be_bytes(data.get(offset..offset + 4)?.try_into().ok()?) as usize)
    };
    let record = at(78)?;
    if data.get(record + 16..record + 20)? != b"MOBI" {
        return None;
    }
    let (offset, len) = (record + at(record + 84)?, at(record + 88)?);
    Some(String::from_utf8_lossy(data.get(offset..offset + len)?).into_owned())
}
