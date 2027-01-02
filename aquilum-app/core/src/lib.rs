//! The Milly core: notes on disk, documents, search, history, settings and UI state, with no
//! knowledge of the UI that hosts it.

pub mod app_core;
pub mod bases;
pub mod capture;
pub mod documents;
pub mod files;
pub mod frontmatter;
pub mod fsrs;
pub mod git;
pub mod history;
pub mod inbox;
pub mod ingest;
pub(crate) use milly_sync::server as http;
pub mod link_title;
pub mod log;
pub mod markdown;
pub mod mcp;
pub mod recent;
pub mod migration;
pub mod paths;
pub mod progress;
pub mod public_net;
pub mod search;
pub mod semantic;
pub mod settings;
pub mod speech;
pub(crate) mod sqlite;
pub mod state_file;
pub mod sync;
pub mod text;
pub mod threads;
pub mod ui_state;
pub mod web_agent;
pub mod wikixiv;

pub use app_core::{Core, CoreEvent, EventSink, TaskFailed};
