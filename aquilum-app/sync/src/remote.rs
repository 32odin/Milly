#[derive(Clone)]
pub struct RemoteFile {
    pub path: String,
    pub id: String,
    pub rev: String,
    pub checksum: String,
    pub size: u64,
    pub modified: u64,
}

pub struct Delta {
    pub changed: Vec<RemoteFile>,
    pub removed: Vec<String>,
    pub cursor: String,
}
