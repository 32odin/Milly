//! KaTeX font lookup for math glyph runs.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use milly_api::GlyphFont;
use ratex_font::FontId;
use skrifa::{FontRef, MetadataProvider};

type FontCache = Mutex<HashMap<FontId, Option<Arc<[u8]>>>>;

static CACHE: LazyLock<FontCache> = LazyLock::new(Mutex::default);

pub(super) fn glyph(font: &str, code: u32) -> Option<(GlyphFont, u32)> {
    let ch = char::from_u32(code)?;
    let bytes = FontId::parse(font).and_then(|id| {
        let mut faces = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
        faces
            .entry(id)
            .or_insert_with(|| {
                ratex_katex_fonts::ttf_bytes(&format!("KaTeX_{font}.ttf"))
                    .map(|bytes| Arc::from(bytes.into_owned()))
            })
            .clone()
    })?;
    let face = GlyphFont {
        data: bytes,
        index: 0,
    };
    let id = FontRef::from_index(&face.data, face.index)
        .ok()?
        .charmap()
        .map(ch)?
        .to_u32();
    Some((face, id))
}
