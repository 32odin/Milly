//! Native locale adapter for `milly-time` template placeholders.

use crate::i18n;

pub fn apply_placeholders(text: &str) -> String {
    milly_time::apply_placeholders(text, &i18n::current_language().time)
}
