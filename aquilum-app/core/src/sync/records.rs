use std::ops::Deref;
use std::path::Path;

pub use milly_sync::records::{Large, Memory, Record, Size};

/// Core adapter: opens the sync SQLite store with the app's SQLite pragmas.
pub struct Records(milly_sync::records::Records);

impl Deref for Records {
    type Target = milly_sync::records::Records;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Records {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        Ok(Self(milly_sync::records::Records::from_connection(crate::sqlite::open(path)?)?))
    }

    #[cfg(test)]
    pub fn memory() -> rusqlite::Result<Self> {
        Self::open(Path::new(":memory:"))
    }
}
