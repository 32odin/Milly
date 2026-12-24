use crate::search::service::SearchService;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Fixture {
    service: SearchService,
    announced: Arc<Mutex<Vec<String>>>,
    root: PathBuf,
    _directory: tempfile::TempDir,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        self.service.close();
    }
}

impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = crate::search::paths::canonical_path(directory.path());
        let announced = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&announced);
        let service = SearchService::new(
            root.join("indexes"),
            Arc::new(move |workspace: &Path| {
                sink.lock().unwrap().push(workspace.to_string_lossy().into_owned());
            }),
        );
        Self {
            service,
            announced,
            root,
            _directory: directory,
        }
    }

    fn workspace(&self, name: &str, note: &str) -> String {
        let path = self.root.join(name);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join(format!("{note}.md")), format!("# {note}\n\n{note} текст")).unwrap();
        path.to_string_lossy().into_owned()
    }

    fn wait_scanned(&self, workspace: &str) {
        let deadline = Instant::now() + Duration::from_secs(20);
        while self.service.status(Some(workspace)).updating {
            assert!(Instant::now() < deadline, "индекс {workspace} не догнал диск");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn finds(&self, workspace: &str, word: &str) -> bool {
        self.service
            .search(workspace, &crate::search::query::Request::new(word))
            .is_ok_and(|response| !response.results.is_empty())
    }

    fn wait_announced(&self, workspace: &str) {
        let deadline = Instant::now() + Duration::from_secs(20);
        while !self
            .announced
            .lock()
            .unwrap()
            .iter()
            .any(|announced| same(Path::new(announced), workspace))
        {
            assert!(Instant::now() < deadline, "индекс {workspace} не объявил обновление");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn generation(&self) -> u64 {
        self.service
            .guest
            .read()
            .unwrap()
            .as_ref()
            .map(|guest| guest.index.generation)
            .expect("гостевой индекс открыт")
    }
}

#[test]
fn a_guest_opens_beside_the_active_index_without_touching_it() {
    let fixture = Fixture::new();
    let home = fixture.workspace("home", "Домашняя");
    let other = fixture.workspace("other", "Чужая");
    fixture.service.prepare(&home).unwrap();
    fixture.wait_scanned(&home);

    fixture.service.open_guest(&other).unwrap();
    fixture.wait_scanned(&other);

    assert!(same(&fixture.service.active_root().unwrap(), &home));
    assert!(fixture.finds(&home, "домашняя"));
    assert!(fixture.finds(&other, "чужая"));
    assert!(!fixture.finds(&home, "чужая"), "базы не смешиваются");
    assert!(
        !fixture
            .announced
            .lock()
            .unwrap()
            .iter()
            .any(|announced| same(Path::new(announced), &other)),
        "интерфейс не слышит индекс гостя"
    );
}

#[test]
fn a_guest_for_the_active_workspace_is_the_active_index() {
    let fixture = Fixture::new();
    let home = fixture.workspace("home", "Домашняя");
    fixture.service.prepare(&home).unwrap();
    fixture.service.open_guest(&home).unwrap();
    assert!(fixture.service.guest.read().unwrap().is_none());
}

#[test]
fn a_third_workspace_replaces_the_second() {
    let fixture = Fixture::new();
    let second = fixture.workspace("second", "Вторая");
    let third = fixture.workspace("third", "Третья");
    fixture.service.open_guest(&second).unwrap();
    fixture.wait_scanned(&second);
    fixture.service.open_guest(&third).unwrap();
    fixture.wait_scanned(&third);

    assert!(fixture.finds(&third, "третья"));
    let guest = fixture.service.guest.read().unwrap();
    assert!(
        guest.as_ref().is_some_and(|guest| same(&guest.index.root, &third)),
        "гостевой слот занят третьей базой"
    );
    drop(guest);
}

#[test]
fn switching_to_the_guest_reuses_its_index() {
    let fixture = Fixture::new();
    let home = fixture.workspace("home", "Домашняя");
    let other = fixture.workspace("other", "Чужая");
    fixture.service.prepare(&home).unwrap();
    fixture.service.open_guest(&other).unwrap();
    let generation = fixture.generation();

    let status = fixture.service.prepare(&other).unwrap();

    assert_eq!(status.generation, generation, "индекс не открыт заново");
    assert!(fixture.service.guest.read().unwrap().is_none());
    assert!(same(&fixture.service.active_root().unwrap(), &other));
    fixture.wait_scanned(&other);
    assert!(fixture.finds(&other, "чужая"));
}

#[test]
fn an_idle_guest_closes() {
    let fixture = Fixture::new();
    let other = fixture.workspace("other", "Чужая");
    fixture.service.open_guest(&other).unwrap();
    let generation = fixture.generation();

    assert!(fixture.service.close_if_idle(generation, Duration::from_secs(60)).is_some());
    assert!(fixture.service.close_if_idle(generation, Duration::ZERO).is_none());
    assert!(fixture.service.guest.read().unwrap().is_none());
    assert!(fixture.service.close_if_idle(generation, Duration::ZERO).is_none());
}

#[test]
fn a_closed_guest_reopens_for_links_without_replacing_the_active_vault() {
    let fixture = Fixture::new();
    let home = fixture.workspace("home", "Дом");
    let other = fixture.workspace("other", "Цель");
    let source = Path::new(&other).join("Источник.md");
    fs::write(&source, "ссылка на [[Цель]]").unwrap();
    fixture.service.prepare(&home).unwrap();
    fixture.wait_scanned(&home);
    fixture.service.open_guest(&other).unwrap();
    fixture.wait_scanned(&other);
    let generation = fixture.generation();
    assert!(fixture.service.close_if_idle(generation, Duration::ZERO).is_none());
    assert!(fixture.service.guest.read().unwrap().is_none());

    let target = Path::new(&other).join("Цель.md");
    let links = fixture.service.backlinks(&other, &target.to_string_lossy()).unwrap();
    assert!(!links.is_empty(), "ссылка из гостевой папки снова найдена без ручного запроса");
    assert!(same(&fixture.service.active_root().unwrap(), &home), "активный vault не подменён гостем");
    let guest = fixture.service.guest.read().unwrap();
    assert!(guest.as_ref().is_some_and(|guest| guest.index.is_visible()), "гостевой индекс открыт заново для UI");
    drop(guest);
    assert!(fixture.finds(&home, "Дом"));
}

#[test]
fn search_reopens_a_closed_guest_without_replacing_the_active_vault() {
    let fixture = Fixture::new();
    let home = fixture.workspace("home", "Дом");
    let other = fixture.workspace("other", "Цель");
    fixture.service.prepare(&home).unwrap();
    fixture.wait_scanned(&home);
    fixture.service.open_guest(&other).unwrap();
    fixture.wait_scanned(&other);
    let generation = fixture.generation();
    assert!(fixture.service.close_if_idle(generation, Duration::ZERO).is_none());

    let response = fixture
        .service
        .search(&other, &crate::search::query::Request::new("Цель"))
        .unwrap();
    assert!(!response.results.is_empty(), "поиск переоткрывает гостевой индекс");
    assert!(same(&fixture.service.active_root().unwrap(), &home), "активный vault не подменён поиском");
    assert!(fixture.service.guest.read().unwrap().is_some());
}

#[test]
fn a_visible_guest_announces_its_scanned_index() {
    let fixture = Fixture::new();
    let other = fixture.workspace("other", "Цель");
    fixture.service.open_guest_visible(&other).unwrap();
    fixture.wait_scanned(&other);
    fixture.wait_announced(&other);
}

#[test]
fn a_write_reaches_the_guest_index() {
    let fixture = Fixture::new();
    let other = fixture.workspace("other", "Чужая");
    fixture.service.open_guest(&other).unwrap();
    fixture.wait_scanned(&other);

    let note = Path::new(&other).join("Новая.md");
    fs::write(&note, "# Новая\n\nпродолжение").unwrap();
    fixture.service.queue(&[note], false);

    let deadline = Instant::now() + Duration::from_secs(20);
    while !fixture.finds(&other, "продолжение") {
        assert!(Instant::now() < deadline, "правка не дошла до гостевого индекса");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_pruned_cache_is_rebuilt_for_the_agent_and_for_a_manual_open() {
    let fixture = Fixture::new();
    let old = fixture.workspace("old", "Давняя");
    let other = fixture.workspace("other", "Чужая");
    let cache = fixture.root.join("indexes").join(crate::search::paths::cache_key(Path::new(&old)));
    let forget_old = || {
        fixture.service.open_guest(&other).unwrap();
        fixture.service.prune(&Default::default());
        assert!(!cache.exists(), "кэш давней базы удалён");
    };
    fixture.service.open_guest(&old).unwrap();
    fixture.wait_scanned(&old);
    forget_old();

    fixture.service.open_guest(&old).unwrap();
    fixture.wait_scanned(&old);
    assert!(fixture.finds(&old, "давняя"), "агент получил индекс, построенный заново");

    forget_old();
    fixture.service.prepare(&old).unwrap();
    fixture.wait_scanned(&old);
    assert!(fixture.finds(&old, "давняя"), "ручное открытие тоже строит индекс заново");
}

fn same(root: &Path, workspace: &str) -> bool {
    crate::search::paths::same_workspace(root, workspace)
}
