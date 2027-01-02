use super::batch::{WatchBatch, WatchScope};
use crate::files::vault::VaultFiles;
use crate::search::paths::is_hidden;
use notify::event::ModifyKind;
use notify::{Event, EventKind};
use std::path::Path;

pub fn classify(result: notify::Result<Event>, root: &Path) -> Option<WatchBatch> {
    let Ok(event) = result else {
        return Some(WatchBatch::rescan());
    };
    if matches!(event.kind, EventKind::Access(_)) {
        return None;
    }
    let paths = event
        .paths
        .into_iter()
        .filter(|path| !is_hidden(root, path) || is_vault_config(path))
        .collect::<Vec<_>>();
    let notes = paths.iter().any(|path| VaultFiles::classify(path).is_note());
    let profile = paths.iter().any(|path| is_vault_config(path));
    let scope = match (is_structural(&event.kind), notes) {
        _ if paths.is_empty() => return None,
        _ if profile => WatchScope::Listing,
        (true, true) => WatchScope::Structure,
        (true, false) => WatchScope::Listing,
        (false, true) => WatchScope::Content,
        (false, false) => return None,
    };
    Some(WatchBatch::new(paths, scope))
}

/// Whether `path` is a file inside a vault Lua pack:
/// `<vault>/.milly/plugins/<id>/...`. Pack files stay hidden from the tree and
/// search, but saving one must rebuild the plugin host live (W7.58).
pub fn is_plugin_pack(path: &Path) -> bool {
    path.ancestors().skip(1).any(|ancestor| {
        ancestor.file_name().is_some_and(|name| name == "plugins")
            && ancestor
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|name| name == ".milly")
    })
}

/// The per-vault profile/lock are hidden from the tree/search but the watcher
/// must still deliver them so a Syncthing update applies without a restart
/// (ADR-0022/0024). Plugin pack files are delivered too so a saved Lua pack
/// reloads live (W7.58).
fn is_vault_config(path: &Path) -> bool {
    if is_plugin_pack(path) {
        return true;
    }
    let name = path.file_name();
    if name.is_some_and(|name| {
        name == "vault.toml"
            || name == "plugins.lock"
            || name == "plugin-settings.json"
            || name == "folder-decor.json"
    }) {
        return path
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|name| name == ".milly");
    }
    if name.is_some_and(|name| name == "theme.toml") {
        let Some(themes) = path.parent().and_then(Path::parent) else {
            return false;
        };
        return themes.file_name().is_some_and(|name| name == "themes")
            && themes
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|name| name == ".milly");
    }
    if path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("css"))
    {
        let Some(snippets) = path.parent() else {
            return false;
        };
        return snippets.file_name().is_some_and(|name| name == "snippets")
            && snippets
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|name| name == ".milly" || name == ".obsidian");
    }
    false
}

fn is_structural(kind: &EventKind) -> bool {
    matches!(
        kind,
        EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::{CreateKind, DataChange, RemoveKind};
    use std::path::PathBuf;

    fn event(kind: EventKind, paths: &[&str]) -> notify::Result<Event> {
        Ok(Event {
            kind,
            paths: paths.iter().map(PathBuf::from).collect(),
            attrs: Default::default(),
        })
    }

    fn written(paths: &[&str]) -> notify::Result<Event> {
        event(
            EventKind::Modify(ModifyKind::Data(DataChange::Content)),
            paths,
        )
    }

    #[test]
    fn ignores_reads() {
        let read = EventKind::Access(notify::event::AccessKind::Read);
        assert!(classify(event(read, &["a.md"]), Path::new("")).is_none());
    }

    #[test]
    fn ignores_files_that_are_not_notes() {
        assert!(classify(written(&["cover.png"]), Path::new("")).is_none());
    }

    #[test]
    fn a_write_touches_content_only() {
        let batch = classify(written(&["Заметка.md"]), Path::new("")).unwrap();
        assert_eq!(batch.scope, WatchScope::Content);
        assert_eq!(batch.paths.len(), 1);
    }

    #[test]
    fn creating_and_removing_a_note_is_structural() {
        let created = classify(event(EventKind::Create(CreateKind::File), &["Новая.md"]), Path::new("")).unwrap();
        assert_eq!(created.scope, WatchScope::Structure);
    }

    #[test]
    fn a_new_folder_or_attachment_only_changes_the_listing() {
        let root = Path::new("/база");
        let folder = classify(event(EventKind::Create(CreateKind::Folder), &["/база/Проекты"]), root).unwrap();
        assert_eq!(folder.scope, WatchScope::Listing);
        let image = classify(event(EventKind::Create(CreateKind::File), &["/база/картинка.png"]), root).unwrap();
        assert_eq!(image.scope, WatchScope::Listing);
        assert!(classify(event(EventKind::Create(CreateKind::File), &["/база/.aquilum/история"]), root).is_none());
        assert!(classify(written(&["/база/картинка.png"]), root).is_none());
    }

    #[test]
    fn a_text_file_is_a_note_for_the_watcher() {
        let batch = classify(written(&["/база/заметка.txt"]), Path::new("/база")).unwrap();
        assert_eq!(batch.scope, WatchScope::Content);
        let created = classify(event(EventKind::Create(CreateKind::File), &["/база/заметка.txt"]), Path::new("/база")).unwrap();
        assert_eq!(created.scope, WatchScope::Structure);
    }

    #[test]
    fn a_removed_folder_goes_to_the_index_as_a_path_not_a_rescan() {
        let batch = classify(event(EventKind::Remove(RemoveKind::Folder), &["Проекты"]), Path::new("")).unwrap();
        assert_eq!((batch.scope, batch.paths), (WatchScope::Listing, vec![PathBuf::from("Проекты")]));
    }

    #[test]
    fn removals_inside_service_folders_are_ignored() {
        let root = Path::new("/база");
        for path in ["/база/.trash/Старое.md", "/база/.git/objects/ab", "/база/.aquilum/history/Идея.md/1_dev_me.md"] {
            assert!(classify(event(EventKind::Remove(RemoveKind::Any), &[path]), root).is_none(), "{path}");
        }
    }

    #[test]
    fn a_vault_config_write_is_a_listing_event() {
        let root = Path::new("/vault");
        for file in [
            "vault.toml",
            "plugins.lock",
            "plugin-settings.json",
            "folder-decor.json",
            "themes/work/theme.toml",
        ] {
            let path = format!("/vault/.milly/{file}");
            let batch = classify(written(&[path.as_str()]), root).unwrap();
            assert_eq!(batch.scope, WatchScope::Listing);
            assert_eq!(batch.paths, [PathBuf::from(path)]);
        }
        for path in [
            "/vault/.milly/snippets/focus.css",
            "/vault/.obsidian/snippets/focus.css",
        ] {
            let batch = classify(written(&[path]), root).unwrap();
            assert_eq!(batch.scope, WatchScope::Listing, "{path}");
            assert_eq!(batch.paths, [PathBuf::from(path)]);
        }
        assert!(classify(written(&["/vault/.milly/snippets/focus.txt"]), root).is_none());
        assert!(classify(written(&["/vault/.milly/other/focus.css"]), root).is_none());
    }

    #[test]
    fn a_plugin_pack_write_is_a_listing_event() {
        let root = Path::new("/vault");
        for path in [
            "/vault/.milly/plugins/demo/main.lua",
            "/vault/.milly/plugins/demo/manifest.toml",
            "/vault/.milly/plugins/demo/assets/logo.png",
        ] {
            let batch = classify(written(&[path]), root).unwrap();
            assert_eq!(batch.scope, WatchScope::Listing, "{path}");
            assert_eq!(batch.paths, [PathBuf::from(path)]);
        }
        assert!(is_plugin_pack(Path::new("/vault/.milly/plugins/demo/main.lua")));
        assert!(!is_plugin_pack(Path::new("/vault/.milly/plugins.lock")));
        assert!(!is_plugin_pack(Path::new("/vault/plugins/demo/main.lua")));
    }

    #[test]
    fn a_watcher_error_asks_for_a_rescan_instead_of_being_dropped() {
        let batch = classify(Err(notify::Error::generic("очередь событий переполнена")), Path::new("")).unwrap();
        assert_eq!(batch.scope, WatchScope::Rescan);
    }

    #[test]
    fn an_atomic_write_rename_stays_a_note_event_and_does_not_trigger_a_rescan() {
        let batch = classify(
            event(EventKind::Modify(ModifyKind::Name(notify::event::RenameMode::Both)), &["Заметка.md.tmp", "Заметка.md"]),
            Path::new(""),
        )
        .unwrap();
        assert_eq!(batch.scope, WatchScope::Structure);
        assert!(batch.paths.contains(&PathBuf::from("Заметка.md")));
    }
}
