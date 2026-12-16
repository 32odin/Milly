use crate::oauth::{Client, Tokens};
use crate::remote::RemoteError;
use crate::http::Auth;
use atomic_write_file::AtomicWriteFile;
use std::io::Write;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;
use ureq::Agent;

const MARGIN_MS: u64 = 60_000;

pub struct Account {
    client: Client,
    agent: Agent,
    path: PathBuf,
    tokens: Mutex<Tokens>,
}

impl Account {
    pub fn new(client: Client, agent: Agent, path: PathBuf, tokens: Tokens) -> io::Result<Self> {
        save(&path, &tokens)?;
        Ok(Self { client, agent, path, tokens: Mutex::new(tokens) })
    }

    pub fn open(client: Client, agent: Agent, path: PathBuf) -> io::Result<Option<Self>> {
        Ok(load(&path)?.map(|tokens| Self { client, agent, path, tokens: Mutex::new(tokens) }))
    }

    pub fn token(&self) -> Result<String, RemoteError> {
        let mut tokens = self.tokens.lock().expect("токены облака");
        if tokens.expires > millis(SystemTime::now()) + MARGIN_MS {
            return Ok(tokens.access.clone());
        }
        self.refresh(&mut tokens)
    }

    pub fn renew(&self) -> Result<String, RemoteError> {
        self.refresh(&mut self.tokens.lock().expect("токены облака"))
    }

    fn refresh(&self, tokens: &mut Tokens) -> Result<String, RemoteError> {
        let saved = load(&self.path)?.ok_or(RemoteError::Auth)?;
        *tokens = if saved.refresh == tokens.refresh {
            let fresh = self.client.refresh(&self.agent, &tokens.refresh)?;
            save(&self.path, &fresh)?;
            fresh
        } else {
            saved
        };
        Ok(tokens.access.clone())
    }
}

impl Auth for Account {
    fn token(&self) -> Result<String, RemoteError> {
        Account::token(self)
    }

    fn renew(&self) -> Result<String, RemoteError> {
        Account::renew(self)
    }
}

fn load(path: &Path) -> io::Result<Option<Tokens>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn save(path: &Path, tokens: &Tokens) -> io::Result<()> {
    let json = serde_json::to_string(tokens)?;
    let mut file = AtomicWriteFile::open(path)?;
    file.write_all(json.as_bytes())?;
    file.commit()
}

fn millis(at: SystemTime) -> u64 {
    at.duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64)
}
