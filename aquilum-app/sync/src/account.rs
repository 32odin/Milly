use crate::oauth::{Client, Tokens};
use crate::remote::RemoteError;
use crate::http::Auth;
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
    key_dir: PathBuf,
    tokens: Mutex<Tokens>,
}

impl Account {
    pub fn new(client: Client, agent: Agent, path: PathBuf, tokens: Tokens) -> io::Result<Self> {
        let key_dir = path.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
        Self::new_in(client, agent, path, &key_dir, tokens)
    }

    /// Create an account whose encryption key lives in `key_dir`.
    pub fn new_in(
        client: Client,
        agent: Agent,
        path: PathBuf,
        key_dir: &Path,
        tokens: Tokens,
    ) -> io::Result<Self> {
        save(&path, key_dir, &tokens)?;
        Ok(Self {
            client,
            agent,
            path,
            key_dir: key_dir.to_path_buf(),
            tokens: Mutex::new(tokens),
        })
    }

    pub fn open(client: Client, agent: Agent, path: PathBuf) -> io::Result<Option<Self>> {
        let key_dir = path.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
        Self::open_in(client, agent, path, &key_dir)
    }

    /// Open an account whose encryption key lives in `key_dir`.
    pub fn open_in(
        client: Client,
        agent: Agent,
        path: PathBuf,
        key_dir: &Path,
    ) -> io::Result<Option<Self>> {
        let key_dir = key_dir.to_path_buf();
        Ok(load(&path, &key_dir)?.map(|tokens| Self {
            client,
            agent,
            path,
            key_dir,
            tokens: Mutex::new(tokens),
        }))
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
        let saved = load(&self.path, &self.key_dir)?.ok_or(RemoteError::Auth)?;
        *tokens = if saved.refresh == tokens.refresh {
            let fresh = self.client.refresh(&self.agent, &tokens.refresh)?;
            save(&self.path, &self.key_dir, &fresh)?;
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

fn load(path: &Path, key_dir: &Path) -> io::Result<Option<Tokens>> {
    match fs::read_to_string(path) {
        Ok(text) => {
            if let Ok(tokens) = serde_json::from_str::<Tokens>(&text) {
                save(path, key_dir, &tokens)?;
                return Ok(Some(tokens));
            }
            let plain = milly_secrets::open_with_platform_key(key_dir, &text)
                .map_err(|error| io::Error::new(ErrorKind::InvalidData, error))?;
            let tokens: Tokens = serde_json::from_slice(&plain)?;
            save(path, key_dir, &tokens)?;
            Ok(Some(tokens))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn save(path: &Path, key_dir: &Path, tokens: &Tokens) -> io::Result<()> {
    let json = serde_json::to_vec(tokens)?;
    let sealed = milly_secrets::seal_with_platform_key(key_dir, &json)
        .map_err(|error| io::Error::other(error))?;
    milly_secrets::write_private(path, &sealed).map_err(io::Error::other)
}

fn millis(at: SystemTime) -> u64 {
    at.duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64)
}
