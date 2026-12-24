//! Pure Markdown span/editing primitives. Rendering and layout stay in native.

mod book;
pub mod blocks;
mod heading;
mod inline;
mod mark;
mod paste;
mod reveal;

pub use blocks::{Block, Callout, Frame, Item, Nest, State, classify};
pub use book::book_header;
pub use heading::closing_hashes;
pub use inline::{Kind, Span, bare_urls, hashtags, inline, literal_ranges};
pub use mark::{HighlightChange, Mark, Toggle, enclosing, highlight_at, highlight_change, toggle, word_at};
pub use paste::{is_bare_url, overlaps, separate_pasted_frontmatter};
pub use reveal::{Part, Reveal, touches};
