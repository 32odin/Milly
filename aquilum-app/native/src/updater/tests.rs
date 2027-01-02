use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::release::{ENDPOINT, PUBLIC_KEY, Release, newer, verify, verify_file, verify_name};
use super::{Status, Updater};


#[test]
fn milly_update_feed_and_key_are_independent_of_upstream() {
    assert_eq!(ENDPOINT, "https://github.com/32odin/Milly/releases/latest/download/latest.json");
    assert!(!ENDPOINT.contains("Freaction/Aquilum"));
    use base64::Engine;
    let decoded = base64::engine::general_purpose::STANDARD.decode(PUBLIC_KEY).expect("public key is base64");
    let key = String::from_utf8(decoded).expect("public key box is UTF-8");
    minisign_verify::PublicKey::decode(&key).expect("public key is a valid minisign key");
    assert!(!key.contains("B8A64335073ACC14"), "must not reuse the Aquilum signing key");
}

#[test]
fn versions_compare_numerically() {
    assert!(newer("0.2.10", "0.2.9"));
    assert!(newer("v0.3.0", "0.2.6"));
    assert!(!newer("0.2.6", "0.2.6"));
    assert!(!newer("0.2.5", "0.2.6"));
    assert!(!newer("0.3.16", "0.3.16"));
    assert!(newer("0.3.17", "0.3.16"));
    assert!(!newer("0.3.16-beta.1", "0.3.16"));
    assert!(newer("1.0.0", "0.9.9"));
    assert!(newer("1.0.0", "1.0.0-rc.1"));
    assert!(newer("1.0.0-beta.2", "1.0.0-beta.1"));
    assert!(!newer("1.0.0-beta.1", "1.0.0"));
    assert!(!newer("1.0.0+build.5", "1.0.0"));
    assert!(!newer("1.0.0-2", "1.0.0"));
    assert!(!newer("not-a-version", "1.0.0"));
}

#[test]
fn circuit_breaker_stops_loop_and_requires_manual_download() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().to_path_buf();
    let woke = Arc::new(AtomicBool::new(false));
    let wake: Arc<dyn Fn() + Send + Sync> = {
        let woke = Arc::clone(&woke);
        Arc::new(move || woke.store(true, Ordering::SeqCst))
    };

    // 1. Первый запуск: статус Idle
    let u1 = Updater::new(data_dir.clone(), Arc::clone(&wake));
    assert_eq!(u1.status(), Status::Idle);

    // 2. Симулируем попытку применения обновления (попытка 1)
    u1.record_attempt("99.0.0", "https://github.com/32odin/Milly/releases/download/v99.0.0/setup.exe");

    // 3. Перезапуск всё ещё на старой версии (попытка 1 < MAX_ATTEMPTS)
    let u2 = Updater::new(data_dir.clone(), Arc::clone(&wake));
    assert_eq!(u2.status(), Status::Idle);

    // 4. Вторая попытка применения обновления (попытка 2)
    u2.record_attempt("99.0.0", "https://github.com/32odin/Milly/releases/download/v99.0.0/setup.exe");

    // 5. Перезапуск снова на старой версии: срабатывает предохранитель цикла (Circuit Breaker)!
    let u3 = Updater::new(data_dir.clone(), Arc::clone(&wake));
    let status = u3.status();
    assert_eq!(
        status,
        Status::ManualRequired {
            version: "99.0.0".into(),
            url: "https://github.com/32odin/Milly/releases/download/v99.0.0/setup.exe".into(),
        }
    );

    // 6. В статусе ManualRequired метод install() не запускает повторное скачивание и цикл перезапусков
    u3.install();
    assert_eq!(
        u3.status(),
        Status::ManualRequired {
            version: "99.0.0".into(),
            url: "https://github.com/32odin/Milly/releases/download/v99.0.0/setup.exe".into(),
        }
    );
    assert_eq!(u3.take_ready(), None);

    // 7. Когда версия совпала (обновление установилось), маркер очищается
    super::Attempt::record(&data_dir, env!("CARGO_PKG_VERSION"), "https://example.com");
    let u4 = Updater::new(data_dir.clone(), Arc::clone(&wake));
    assert_eq!(u4.status(), Status::Idle);
    assert!(super::Attempt::load(&data_dir).is_none());
}

#[cfg(target_os = "android")]
#[test]
fn android_asks_before_updating() {
    assert!(super::apply::supported() && super::available() && super::ASKS);
}

#[test]
fn manual_required_settings_row_shows_download_button() {
    use crate::ui::settings::schema::{Action, Control, update_row};

    let status = Status::ManualRequired {
        version: "0.3.17".into(),
        url: "https://example.com/download".into(),
    };
    let row = update_row(&status);
    assert!(row.description.is_some());
    if let Control::Buttons(buttons) = row.control {
        assert_eq!(buttons.len(), 1);
        assert_eq!(buttons[0].action, Action::OpenUrl("https://example.com/download".into()));
    } else {
        panic!("ожидалась кнопка ручного скачивания");
    }
}

#[test]
#[ignore]
fn verifies_real_release_signature() {
    let manifest: serde_json::Value = serde_json::from_reader(aquilum_core::web_agent::web_agent("updates").get(ENDPOINT).call().unwrap().into_reader()).unwrap();
    let platform = &manifest["platforms"]["windows-x86_64"];
    let mut data = Vec::new();
    std::io::Read::read_to_end(&mut aquilum_core::web_agent::web_agent("updates").get(platform["url"].as_str().unwrap()).call().unwrap().into_reader(), &mut data).unwrap();
    verify(&data, platform["signature"].as_str().unwrap(), PUBLIC_KEY).unwrap();
    data[100] ^= 1;
    assert!(verify(&data, platform["signature"].as_str().unwrap(), PUBLIC_KEY).is_err());
}

#[test]
fn verify_file_streams_prehashed_signatures_and_rejects_changes() {
    use base64::Engine;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("payload.bin");
    std::fs::write(&path, b"test").unwrap();
    let key_text = "untrusted comment: minisign public key E7620F1842B4E81F\nRWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
    let signature_text = "untrusted comment: signature from minisign secret key\nRUQf6LRCGA9i559r3g7V1qNyJDApGip8MfqcadIgT9CuhV3EMhHoN1mGTkUidF/z7SrlQgXdy8ofjb7bNJJylDOocrCo8KLzZwo=\ntrusted comment: timestamp:1556193335\tfile:test\ny/rUw2y8/hOUYjZU71eHp/Wo1KZ40fGy2VJEDl34XMJM+TX48Ss/17u3IvIfbVR1FkZZSNCisQbuQY+bHwhEBg==";
    let key = base64::engine::general_purpose::STANDARD.encode(key_text.as_bytes());
    let signature = base64::engine::general_purpose::STANDARD.encode(signature_text.as_bytes());
    verify_file(&path, &signature, &key).unwrap();
    std::fs::write(&path, b"tEst").unwrap();
    assert!(verify_file(&path, &signature, &key).is_err());
}

#[test]
fn an_old_signed_build_is_not_accepted_as_a_new_version() {
    use base64::Engine;
    let release = |signed: &str, offered: &str, version: &str| Release {
        version: version.into(),
        url: format!("https://example.com/v{version}/{offered}"),
        signature: base64::engine::general_purpose::STANDARD.encode(format!(
            "untrusted comment: signature from minisign secret key\nRUQf6LRCGA9i559r3g7V1qNyJDApGip8MfqcadIgT9CuhV3EMhHoN1mGTkUidF/z7SrlQgXdy8ofjb7bNJJylDOocrCo8KLzZwo=\ntrusted comment: timestamp:1556193335\tfile:{signed}\ny/rUw2y8/hOUYjZU71eHp/Wo1KZ40fGy2VJEDl34XMJM+TX48Ss/17u3IvIfbVR1FkZZSNCisQbuQY+bHwhEBg=="
        )),
    };
    for (name, version) in [
        ("Milly_0.7.3_x64-setup.exe", "0.7.3"),
        ("Milly_0.7.3_amd64.AppImage", "0.7.3"),
        ("Milly-0.7.3-1.x86_64.rpm", "0.7.3"),
        ("Milly_0.8.0-beta.1_arm64.apk", "0.8.0-beta.1"),
        ("Milly_aarch64.app.tar.gz", "0.7.3"),
    ] {
        verify_name(&release(name, name, version)).unwrap();
    }
    let old = "Milly_0.7.3_x64-setup.exe";
    assert!(verify_name(&release(old, old, "99.0.0")).is_err(), "the feed names a version the build does not have");
    assert!(verify_name(&release(old, "Milly_99.0.0_x64-setup.exe", "99.0.0")).is_err(), "the offered name is not the signed one");
    assert!(verify_name(&release("Milly_10.7.3_x64-setup.exe", "Milly_10.7.3_x64-setup.exe", "0.7.3")).is_err());
    assert!(verify_name(&release("Milly_0.7.3_arm64-setup.exe", old, "0.7.3")).is_err(), "another platform's build");
}

fn serve_once(body: &'static [u8], header: Option<String>) -> (String, std::thread::JoinHandle<()>) {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/update", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0u8; 1024];
        let _ = stream.read(&mut request);
        let head = header.unwrap_or_else(|| format!("Content-Length: {}", body.len()));
        let response = format!("HTTP/1.1 200 OK\r\n{head}\r\n\r\n");
        stream.write_all(response.as_bytes()).unwrap();
        stream.write_all(body).unwrap();
        stream.flush().unwrap();
    });
    (url, server)
}

#[test]
fn download_streams_to_a_temp_file_and_removes_it_on_invalid_signature() {
    use base64::Engine;
    let directory = tempfile::tempdir().unwrap();
    let updater = Updater::new(directory.path().to_path_buf(), Arc::new(|| {}));
    let (url, server) = serve_once(b"payload", None);
    let release = super::release::Release {
        version: "9.9.9".into(),
        url,
        signature: base64::engine::general_purpose::STANDARD.encode("not a signature"),
    };
    assert!(updater.download(&release).is_err());
    server.join().unwrap();
    assert!(!directory.path().join("update-payload.part").exists());
    assert!(!directory.path().join("update-payload.bin").exists());
}

#[test]
fn download_rejects_a_declared_size_over_the_limit_before_writing() {
    let directory = tempfile::tempdir().unwrap();
    let updater = Updater::new(directory.path().to_path_buf(), Arc::new(|| {}));
    let (url, server) = serve_once(
        b"",
        Some(format!("Content-Length: {}", super::MAX_DOWNLOAD + 1)),
    );
    let release = super::release::Release {
        version: "9.9.9".into(),
        url,
        signature: String::new(),
    };
    assert!(updater.download(&release).is_err());
    server.join().unwrap();
    assert!(!directory.path().join("update-payload.part").exists());
    assert!(!directory.path().join("update-payload.bin").exists());
}
