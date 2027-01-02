use std::fs::{File, TryLockError};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

const PORT_FILE: &str = "instance.port";
const GREETING: &[u8] = b"aquilum:show";
/// A request is a few paths or a quick capture.
const REQUEST_LIMIT: u64 = 4 * 1024 * 1024;

static CALLED: AtomicBool = AtomicBool::new(false);
static REQUESTS: OnceLock<Mutex<Vec<Request>>> = OnceLock::new();

/// What a second launch asks the running process to do.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Request {
    /// Vault to show; `None` only raises the first window.
    #[serde(default)]
    pub vault: Option<PathBuf>,
    /// Notes to open once the requested window exists; loose files get a
    /// single-file window unless a matching open window already owns them.
    #[serde(default)]
    pub open: Vec<PathBuf>,
    /// Quick capture payload from a `milly://capture?...` link.
    #[serde(default)]
    pub capture: Option<aquilum_core::capture::Capture>,
}

/// A request with the secret from [`PORT_FILE`], which only this user can read.
/// Another local user can reach the port, but cannot open vaults or save notes.
#[derive(Deserialize, Serialize)]
struct Message {
    #[serde(default)]
    token: String,
    #[serde(flatten)]
    request: Request,
}

pub enum Instance {
    First(Option<File>),
    Running,
    Failed(String),
}

pub fn acquire(data_dir: &Path, wake: impl Fn() + Send + 'static, request: Request) -> Instance {
    let file = std::fs::create_dir_all(data_dir).and_then(|()| File::options().create(true).write(true).truncate(false).open(data_dir.join("instance.lock")));
    let file = match file {
        Ok(file) => file,
        Err(error) => return Instance::Failed(format!("instance lock: {error}")),
    };
    match file.try_lock() {
        Ok(()) => {
            if crate::system::DESKTOP {
                listen(&data_dir.join(PORT_FILE), wake);
            }
            Instance::First(Some(file))
        }
        Err(TryLockError::WouldBlock) => {
            let port_file = data_dir.join(PORT_FILE);
            let deadline = std::time::Instant::now() + Duration::from_secs(3);
            loop {
                match deliver(&port_file, &request) {
                    Ok(()) => return Instance::Running,
                    Err(_) if std::time::Instant::now() < deadline => {
                        std::thread::sleep(Duration::from_millis(25));
                    }
                    Err(error) => return Instance::Failed(error),
                }
            }
        }
        Err(TryLockError::Error(error)) => Instance::Failed(format!("instance lock: {error}")),
    }
}

pub fn called() -> bool {
    CALLED.swap(false, Ordering::Relaxed)
}

/// Queue a request for the running host (instance IPC or a macOS open event).
pub fn push_request(request: Request) {
    REQUESTS.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|error| error.into_inner()).push(request);
    CALLED.store(true, Ordering::Relaxed);
}

/// Requests from later launches, drained by the host on wake-up.
pub fn take_requests() -> Vec<Request> {
    REQUESTS.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|error| error.into_inner()).drain(..).collect()
}

fn listen(port_file: &Path, wake: impl Fn() + Send + 'static) {
    let Ok(listener) = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)) else { return };
    let Ok(address) = listener.local_addr() else { return };
    let token = Uuid::new_v4().simple().to_string();
    if let Err(error) = milly_secrets::write_private(port_file, &format!("{}\n{token}", address.port())) {
        report!("приём запусков недоступен: {error}");
        return;
    }
    let _ = aquilum_core::threads::background("приём запусков", move || {
        for mut stream in listener.incoming().map_while(Result::ok) {
            let mut greeting = [0; GREETING.len()];
            let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
            if stream.read_exact(&mut greeting).is_err() || greeting != GREETING {
                continue;
            }
            let mut rest = String::new();
            let _ = Read::by_ref(&mut stream).take(REQUEST_LIMIT).read_to_string(&mut rest);
            let Ok(message) = serde_json::from_str::<Message>(rest.trim()) else { continue };
            if message.token != token {
                continue;
            }
            push_request(message.request);
            wake();
            let _ = stream.write_all(b"ok");
            let _ = stream.flush();
        }
    });
}

fn deliver(port_file: &Path, request: &Request) -> Result<(), String> {
    // A running older version publishes the port alone and ignores the token.
    let published = std::fs::read_to_string(port_file).unwrap_or_default();
    let (port, token) = published.trim().split_once('\n').unwrap_or((published.trim(), ""));
    let port = port
        .parse::<u16>()
        .map_err(|_| "running instance has not published its port yet".to_owned())?;
    #[cfg(target_os = "windows")]
    let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(windows::Win32::UI::WindowsAndMessaging::ASFW_ANY) };
    let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .map_err(|error| format!("cannot reach running instance: {error}"))?;
    let message = Message { token: token.to_owned(), request: request.clone() };
    let json = serde_json::to_vec(&message).map_err(|error| error.to_string())?;
    stream
        .write_all(GREETING)
        .and_then(|()| stream.write_all(&json))
        .and_then(|()| stream.shutdown(std::net::Shutdown::Write))
        .map_err(|error| format!("cannot send request to running instance: {error}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut ack = [0u8; 2];
    let mut got = 0;
    while got < ack.len() {
        match stream.read(&mut ack[got..]) {
            Ok(0) => break,
            Ok(read) => got += read,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => {
                return Err(format!("running instance did not acknowledge the request: {error}"))
            }
        }
    }
    if &ack[..got] == b"ok" {
        Ok(())
    } else {
        Err("running instance did not acknowledge the request".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both tests use the process-wide request queue.
    fn test_lock() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: Mutex<()> = Mutex::new(());
        LOCK.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn port_of(dir: &Path) -> u16 {
        std::fs::read_to_string(dir.join(PORT_FILE)).unwrap().lines().next().unwrap().parse().unwrap()
    }

    #[test]
    fn a_second_launch_wakes_the_first_and_a_stray_connection_does_not() {
        let _lock = test_lock();
        let dir = crate::test_dir::tempdir();
        let (woken, wakes) = std::sync::mpsc::channel();
        let first = acquire(dir.path(), move || {
            let _ = woken.send(());
        }, Request::default());
        assert!(matches!(first, Instance::First(Some(_))));
        drop(TcpStream::connect((Ipv4Addr::LOCALHOST, port_of(dir.path()))).unwrap());
        assert!(matches!(acquire(dir.path(), || {}, Request::default()), Instance::Running));
        wakes.recv_timeout(Duration::from_secs(5)).expect("первый экземпляр не разбужен");
        assert!(called());
        assert!(!called(), "сигнал снимается один раз");
        assert!(wakes.try_recv().is_err(), "пустое подключение разбудило окно");
        let _ = take_requests();
        drop(first);
        assert!(matches!(acquire(dir.path(), || {}, Request::default()), Instance::First(Some(_))), "после выхода первого блокировка свободна");
        let _ = take_requests();
    }

    #[test]
    fn a_request_without_the_token_is_ignored() {
        let _lock = test_lock();
        let dir = crate::test_dir::tempdir();
        let (woken, wakes) = std::sync::mpsc::channel();
        let first = acquire(dir.path(), move || {
            let _ = woken.send(());
        }, Request::default());
        let _ = take_requests();
        let port = port_of(dir.path());
        for body in ["", "{}", r#"{"vault":"/tmp/foreign"}"#, r#"{"token":"guess","vault":"/tmp/foreign"}"#] {
            let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
            stream.write_all(GREETING).and_then(|()| stream.write_all(body.as_bytes())).unwrap();
            stream.shutdown(std::net::Shutdown::Write).unwrap();
            let mut answer = Vec::new();
            let _ = stream.read_to_end(&mut answer);
            assert!(answer.is_empty(), "{body}");
        }
        assert!(wakes.try_recv().is_err());
        assert!(take_requests().is_empty());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(dir.path().join(PORT_FILE)).unwrap().permissions().mode();
            assert_eq!(mode & 0o077, 0, "other users must not read the token");
        }
        drop(first);
    }

    #[test]
    fn named_profile_directories_keep_independent_locks_and_ports() {
        let _lock = test_lock();
        let base = crate::test_dir::tempdir();
        let stable = aquilum_core::paths::profile_dir(base.path(), "stable").unwrap();
        let beta = aquilum_core::paths::profile_dir(base.path(), "beta").unwrap();
        let first = acquire(&stable, || {}, Request::default());
        let second = acquire(&beta, || {}, Request::default());
        assert!(matches!(first, Instance::First(Some(_))));
        assert!(matches!(second, Instance::First(Some(_))));
        assert!(stable.join("instance.lock").is_file() && beta.join("instance.lock").is_file());
        assert!(stable.join(PORT_FILE).is_file() && beta.join(PORT_FILE).is_file());
        let lock = File::open(stable.join("instance.lock")).unwrap();
        assert!(matches!(lock.try_lock(), Err(TryLockError::WouldBlock)), "the first profile holds its own lock");
        drop((first, second));
    }

    #[test]
    fn a_second_launch_carries_its_vault_and_note_to_the_first_process() {
        let _lock = test_lock();
        let dir = crate::test_dir::tempdir();
        let (woken, wakes) = std::sync::mpsc::channel();
        let first = acquire(dir.path(), move || {
            let _ = woken.send(());
        }, Request::default());
        assert!(matches!(first, Instance::First(Some(_))));
        let _ = take_requests();
        let request = Request {
            vault: Some("D:/работа/база".into()),
            open: vec![
                "D:/работа/база/заметка.md".into(),
                "D:/вне/хранилища.md".into(),
            ],
            capture: Some(aquilum_core::capture::Capture {
                url: Some("https://example.test".into()),
                title: None,
                text: None,
            }),
        };
        let _ = deliver(&dir.path().join(PORT_FILE), &request);
        wakes.recv_timeout(Duration::from_secs(5)).expect("запрос не доставлен");
        let requests = take_requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].vault, request.vault);
        assert_eq!(requests[0].open, request.open);
        assert_eq!(requests[0].capture, request.capture);
        assert!(take_requests().is_empty(), "запросы снимаются один раз");
        drop(first);
    }
}
