//! Pure Milly sync protocol primitives shared with core.
//!
//! Network transport, OAuth, SQLite records, filesystem scanning and the sync
//! worker remain in `aquilum-core::sync`.

pub mod account;
pub mod cloud;
pub mod decide;
pub mod dropbox;
pub mod dropbox_hash;
pub mod halt;
pub mod http;
pub mod oauth;
pub mod server;
pub mod progress;
pub mod proxy;
pub mod records;
pub mod remote;
pub mod role;
pub mod scan;
pub mod scope;
pub mod status;
pub mod time;
pub mod tls;
pub mod view;
pub mod watch;
pub mod yandex;

#[cfg(test)]
mod mock;

pub use account::Account;
pub use cloud::Cloud;
pub use decide::{Action, Side, decide};
pub use dropbox_hash::{content_hash, hex};
pub use progress::{Count, Progress, Stage};
pub use records::{Large, Memory, Record, Size};
pub use oauth::{Client, Login, Phone, Tokens};
pub use remote::{Delta, Remote, RemoteError, RemoteFile, RemoteResult};
pub use scan::{LocalFile, UNKNOWN};
pub use status::SyncStatus;
pub use view::View;
