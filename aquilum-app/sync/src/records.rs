use serde::{Deserialize, Serialize};

use crate::remote::RemoteFile;

pub struct Record {
    pub hash: String,
    pub size: u64,
    pub modified: u64,
    pub remote: RemoteFile,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Memory {
    pub done: Option<u64>,
    pub large: Vec<Large>,
    pub size: Size,
    pub allowed: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Large {
    pub path: String,
    pub size: u64,
    pub kept: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    pub synced: u64,
    pub files: u64,
}
