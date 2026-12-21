//! Pure editor model primitives shared without UI dependencies.
//!
//! The native editor still owns layout, painting and widgets; pure document
//! logic is extracted here first (ADR-0001, `docs/ARCHITECTURE.md`).

pub mod caret;
pub mod change;
pub mod document;
pub mod highlight;
pub mod history;
pub mod markdown;
pub mod outline;
pub mod pairs;
pub mod patterns;
pub mod search;
pub mod selection;
pub mod sentence;
pub mod suggest;
pub mod table;
pub mod vim;
