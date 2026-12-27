pub mod column;
pub mod counter;
pub mod error;
pub mod focus_nav;
pub mod metadata;
pub mod page;
pub mod title;

pub use column::{ch_width, EditorColumn, Margin};
pub use counter::{Counter, counter_text};
pub use error::{open_error_page, save_error_banner, syncthing_conflict_banner, OpenErrorIds, SaveErrorIds, SyncthingConflictIds};
pub use focus_nav::{
    FOCUS_NAV_OPACITY_DEFAULT, FOCUS_NAV_OPACITY_MAX, FOCUS_NAV_OPACITY_MIN, FocusNavAction,
    FocusNavLayer, FocusNavState, OutlineHeading,
};
pub use metadata::{metadata_widget, MetadataToggled};
pub use page::{hero_parts, page, NoteIds, NoteView};
pub use title::{TitleAction, TitleField};
