//! Native adapter for the pure `milly-ime` crate.
//!
//! The Android JNI bridge and host editor stay in `native`; the IME state
//! mirror, session handling and editor-neutral edits live in `milly-ime`.
//! This adapter re-exports the crate and maps its edits to Masonry's text IME
//! commands.

use masonry::core::Ime;

pub use milly_ime::*;

/// Convert an editor-neutral IME edit into a Masonry text-event payload.
pub fn text_ime(edit: ImeEdit) -> Ime {
    match edit {
        ImeEdit::Preedit(text, cursor) => Ime::Preedit(text, cursor),
        ImeEdit::Commit(text) => Ime::Commit(text),
        ImeEdit::DeleteSurrounding {
            before_bytes,
            after_bytes,
        } => Ime::DeleteSurrounding {
            before_bytes,
            after_bytes,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_text_edits_keep_their_payloads() {
        assert!(matches!(
            text_ime(ImeEdit::Preedit("ab".into(), Some((1, 1)))),
            Ime::Preedit(text, Some((1, 1))) if text == "ab"
        ));
        assert!(matches!(
            text_ime(ImeEdit::Commit("ok".into())),
            Ime::Commit(text) if text == "ok"
        ));
        assert!(matches!(
            text_ime(ImeEdit::DeleteSurrounding {
                before_bytes: 2,
                after_bytes: 1,
            }),
            Ime::DeleteSurrounding {
                before_bytes: 2,
                after_bytes: 1,
            }
        ));
    }
}
