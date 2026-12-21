use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use aquilum_core::files::document::read_text;
use aquilum_core::Core;
use aquilum_core::search::analysis::models::AnalysisMethod;
use aquilum_core::wikixiv::models::SearchRequest;

use super::{Item, Listing, MentionEdit, MentionItem, Method, Mode, Request, Target};
use crate::i18n::t;

fn path_str(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

pub fn run(core: &Core, request: &Request) -> Listing {
    let (workspace, document) = (path_str(&request.workspace), path_str(&request.document));
    let listing = |items: Vec<Item>, empty: &str| Listing {
        generation: request.generation,
        notice: items.is_empty().then(|| t(empty)),
        items,
        mentions: Vec::new(),
    };
    let notice = |key: &str| Listing { generation: request.generation, items: Vec::new(), mentions: Vec::new(), notice: Some(t(key)) };
    match (request.mode, request.method) {
        (Mode::History | Mode::Outline, _) => listing(Vec::new(), "history.empty"),
        (Mode::Path, _) => listing(Vec::new(), "path.empty"),
        (Mode::Git, _) => listing(Vec::new(), "git.noVault"),
        (Mode::Properties, _) => listing(Vec::new(), "properties.emptyTitle"),
        (Mode::Footnotes, _) => super::footnotes(request.generation, &request.text),
        (Mode::Bookmarks, _) => {
            let items = request
                .bookmarks
                .iter()
                .filter(|path| path.is_file())
                .map(|path| Item {
                    title: path.file_stem().map_or_else(|| path.to_string_lossy().into_owned(), |stem| stem.to_string_lossy().into_owned()),
                    counter: None,
                    target: Target::Note(path.clone(), None),
                    reasons: Vec::new(),
                    depth: 0,
                    level: None,
                })
                .collect();
            listing(items, "backlinks.bookmarksEmpty")
        }
        (Mode::Tags, _) => {
            let mut found: BTreeMap<String, (String, usize)> = BTreeMap::new();
            for note in milly_kernel::scan_notes(&request.workspace) {
                let body = read_text(&request.workspace.join(&note.path)).unwrap_or_default();
                for tag in super::tags::of(&note, &body) {
                    let key = tag.to_lowercase();
                    found
                        .entry(key)
                        .and_modify(|(_, count)| *count += 1)
                        .or_insert((tag, 1));
                }
            }
            let mut found: Vec<(String, usize)> = found.into_values().collect();
            found.sort_by(|left, right| {
                right
                    .1
                    .cmp(&left.1)
                    .then_with(|| left.0.to_lowercase().cmp(&right.0.to_lowercase()))
            });
            let items: Vec<Item> = found
                .into_iter()
                .map(|(tag, count)| Item {
                    title: format!("#{tag}"),
                    counter: Some(count.to_string()),
                    target: Target::Tag(tag),
                    reasons: Vec::new(),
                    depth: 0,
                    level: None,
                })
                .collect();
            listing(items, "backlinks.tagsEmpty")
        }
        (Mode::Backlinks, _) => {
            let items = core.backlinks(&workspace, &document).unwrap_or_default();
            let items = counted(items.into_iter().map(|link| (link.title, Target::Note(PathBuf::from(link.path), Some(link.offset)))));
            let target_title = aquilum_core::search::paths::title(&request.document);
            let mentions: Vec<MentionItem> = core
                .search
                .unlinked_mentions(&workspace, &document)
                .unwrap_or_default()
                .into_iter()
                .map(|mention| {
                    let replacement = if mention.matched == target_title {
                        format!("[[{target_title}]]")
                    } else {
                        format!("[[{target_title}|{}]]", mention.matched)
                    };
                    let path = PathBuf::from(&mention.path);
                    let target = Target::Note(path.clone(), Some(mention.offset));
                    let edit = MentionEdit {
                        path,
                        range: mention.start..mention.end,
                        matched: mention.matched,
                        replacement,
                        offset: mention.offset,
                    };
                    MentionItem { title: mention.title, target, edit }
                })
                .collect();
            let notice = (items.is_empty() && mentions.is_empty()).then(|| t("backlinks.empty"));
            Listing { generation: request.generation, items, mentions, notice }
        }
        (Mode::Outgoing, _) => {
            let items = core.search.outgoing_links(&workspace, &document).unwrap_or_default();
            let items = counted(items.into_iter().map(|link| {
                let target = link.path.map_or(Target::Wiki(link.target), |p| Target::Note(PathBuf::from(p), None));
                (link.title, target)
            }));
            listing(items, "backlinks.outgoingEmpty")
        }
        (Mode::Figures, _) => {
            let figures = milly_content::FigureIndex::scan(&request.text);
            let items = figures
                .entries()
                .iter()
                .map(|entry| Item {
                    title: entry.caption.clone(),
                    counter: Some(entry.number.to_string()),
                    target: Target::Spot(entry.offset..entry.offset),
                    reasons: Vec::new(),
                    depth: 0,
                    level: None,
                })
                .collect();
            listing(items, "backlinks.figuresEmpty")
        }
        (Mode::Analysis, Method::Wikixiv) => {
            let enabled = core.settings.get_config().analysis.enable_wikixiv;
            let search = SearchRequest { text: request.text.clone(), document_path: Some(document), generation: request.generation };
            match core.wikixiv.search(search, enabled) {
                Ok(result) if result.offline => notice("wikixiv.offline"),
                Ok(result) if result.insufficient_text => notice("wikixiv.insufficient"),
                Ok(result) => {
                    let items = result.hits.into_iter().map(|hit| Item { title: hit.title, counter: None, target: Target::Url(hit.url), reasons: hit.matched_terms, depth: 0, level: None }).collect();
                    listing(items, "wikixiv.empty")
                }
                Err(_) => notice("wikixiv.error"),
            }
        }
        (Mode::Analysis, method) => {
            let method = if method == Method::AdamicAdar { AnalysisMethod::AdamicAdar } else { AnalysisMethod::Bm25f };
            let config = core.settings.get_config();
            match core.search.analyze_document(&workspace, &document, method, None, &config) {
                Ok(results) => {
                    let items = results
                        .into_iter()
                        .map(|r| Item {
                            counter: Some(format!("{:.2}", r.raw_score)),
                            title: r.title,
                            target: Target::Note(PathBuf::from(r.path), None),
                            reasons: r.reasons,
                            depth: 0,
                            level: None,
                        })
                        .collect();
                    listing(items, "analysis.empty")
                }
                Err(_) => notice("analysis.error"),
            }
        }
    }
}

fn counted(links: impl Iterator<Item = (String, Target)>) -> Vec<Item> {
    let mut items: Vec<(Item, usize)> = Vec::new();
    for (title, target) in links {
        let key = |target: &Target| match target {
            Target::Wiki(name) => Target::Wiki(name.to_lowercase()),
            Target::Note(path, _) => Target::Note(path.clone(), None),
            other => other.clone(),
        };
        let wanted = key(&target);
        let same = |item: &Item| key(&item.target) == wanted;
        match items.iter_mut().find(|(item, _)| same(item)) {
            Some((_, count)) => *count += 1,
            None => items.push((Item { title, counter: None, target, reasons: Vec::new(), depth: 0, level: None }, 1)),
        }
    }
    items
        .into_iter()
        .map(|(mut item, count)| {
            item.counter = Some(count.to_string());
            item
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn indexed(files: &[(&str, &str)]) -> (tempfile::TempDir, tempfile::TempDir, Arc<Core>) {
        let vault = crate::test_dir::tempdir();
        let data = crate::test_dir::tempdir();
        for (name, text) in files {
            std::fs::write(vault.path().join(name), text).unwrap();
        }
        let core = Core::open(data.path(), Arc::new(|_| {}));
        let workspace = vault.path().to_string_lossy().into_owned();
        core.search.prepare(&workspace).unwrap();
        for _ in 0..200 {
            let status = core.search.status(Some(&workspace));
            if status.state == aquilum_core::search::models::SearchIndexState::Ready && !status.updating {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        (vault, data, core)
    }

    fn request(vault: &Path, document: &str, mode: Mode) -> Request {
        Request { generation: 1, workspace: vault.to_path_buf(), document: vault.join(document), mode, method: Method::Bm25f, text: String::new(), bookmarks: Vec::new() }
    }

    #[test]
    fn figures_come_from_the_current_note_text() {
        let (vault, _data, core) = indexed(&[("a.md", "")]);
        let text = "![First {#fig:one}](a.png)\n\nText\n\n![Second](b.png)\n";
        let request = Request {
            generation: 1,
            workspace: vault.path().to_path_buf(),
            document: vault.path().join("a.md"),
            mode: Mode::Figures,
            method: Method::Bm25f,
            text: text.to_owned(),
            bookmarks: Vec::new(),
        };
        let listing = run(&core, &request);
        assert_eq!(listing.items.len(), 2);
        assert_eq!((listing.items[0].title.as_str(), listing.items[0].counter.as_deref()), ("First", Some("1")));
        assert!(matches!(&listing.items[0].target, Target::Spot(spot) if spot.start == 0));
        assert_eq!((listing.items[1].title.as_str(), listing.items[1].counter.as_deref()), ("Second", Some("2")));
        assert!(matches!(&listing.items[1].target, Target::Spot(spot) if spot.start == text.find("![Second").unwrap()));
        core.shutdown();
    }

    #[test]
    fn unlinked_mentions_use_titles_and_aliases_and_skip_code_and_frontmatter() {
        let (vault, _data, core) = indexed(&[
            ("Цель.md", "---\naliases: [Target Alias]\n---\nТело"),
            ("source.md", "Цель и target alias.\n`Цель`\n```\nTarget Alias\n```\n"),
            ("ignored.md", "---\naliases: [Цель]\n---\n`Target Alias`"),
        ]);
        let listing = run(&core, &request(vault.path(), "Цель.md", Mode::Backlinks));
        assert_eq!(listing.mentions.len(), 2);
        assert_eq!(listing.mentions[0].title, "source");
        assert_eq!(listing.mentions[0].edit.matched, "Цель");
        assert_eq!(listing.mentions[0].edit.replacement, "[[Цель]]");
        assert_eq!(listing.mentions[1].edit.matched, "target alias");
        assert_eq!(listing.mentions[1].edit.replacement, "[[Цель|target alias]]");
        let source = std::fs::read_to_string(vault.path().join("source.md")).unwrap();
        assert_eq!(&source[listing.mentions[0].edit.range.clone()], "Цель");
        assert_eq!(&source[listing.mentions[1].edit.range.clone()], "target alias");
        assert!(listing.notice.is_none());
        core.shutdown();
    }

    #[test]
    fn bookmarks_list_existing_notes_only() {
        let (vault, _data, core) = indexed(&[("a.md", "")]);
        let request = Request {
            generation: 1,
            workspace: vault.path().to_path_buf(),
            document: PathBuf::new(),
            mode: Mode::Bookmarks,
            method: Method::Bm25f,
            text: String::new(),
            bookmarks: vec![vault.path().join("a.md"), vault.path().join("gone.md")],
        };
        let listing = run(&core, &request);
        assert_eq!(listing.items.len(), 1);
        assert_eq!(listing.items[0].title, "a");
        assert!(matches!(&listing.items[0].target, Target::Note(path, None) if path.ends_with("a.md")));
        let empty = run(&core, &Request { bookmarks: Vec::new(), ..request });
        assert!(empty.items.is_empty() && empty.notice.is_some());
        core.shutdown();
    }

    #[test]
    fn tags_are_counted_from_frontmatter_and_inline_text() {
        let (vault, _data, core) = indexed(&[
            ("a.md", "---\ntags: [fiction, history]\n---\n"),
            ("b.md", "---\ntags: [fiction, history]\n---\n#history и #inline/tag, но `#fiction` в коде не тег"),
            ("c.md", "Текст #inline/tag\n\n```\n#fenced\n```\n"),
        ]);
        let request = Request {
            generation: 1,
            workspace: vault.path().to_path_buf(),
            document: PathBuf::new(),
            mode: Mode::Tags,
            method: Method::Bm25f,
            text: String::new(),
            bookmarks: Vec::new(),
        };
        let listing = run(&core, &request);
        let fiction = listing.items.iter().find(|item| item.title == "#fiction").expect("fiction");
        assert_eq!(fiction.counter.as_deref(), Some("2"));
        let history = listing.items.iter().find(|item| item.title == "#history").expect("history");
        assert_eq!(history.counter.as_deref(), Some("2"), "frontmatter and inline are merged per note");
        let inline = listing.items.iter().find(|item| item.title == "#inline/tag").expect("inline tag");
        assert_eq!(inline.counter.as_deref(), Some("2"));
        assert!(!listing.items.iter().any(|item| item.title == "#fenced"), "fenced code must not add tags");
        core.shutdown();
    }

    #[test]
    fn backlinks_and_outgoing_from_index() {
        let (vault, _data, core) = indexed(&[("a.md", "Ссылка на [[b]], снова [[b]] и [[Нет такой]]"), ("b.md", "Текст")]);
        let back = run(&core, &request(vault.path(), "b.md", Mode::Backlinks));
        assert_eq!(back.items.len(), 1);
        assert_eq!(back.items[0].counter.as_deref(), Some("2"));
        assert!(matches!(&back.items[0].target, Target::Note(p, _) if p.ends_with("a.md")));
        let out = run(&core, &request(vault.path(), "a.md", Mode::Outgoing));
        assert_eq!(out.items.len(), 2);
        assert_eq!(out.items[0].counter.as_deref(), Some("2"));
        assert!(out.items.iter().any(|i| matches!(&i.target, Target::Wiki(t) if t == "Нет такой")));
        let none = run(&core, &request(vault.path(), "a.md", Mode::Backlinks));
        assert!(none.items.is_empty() && none.notice.is_some());
        core.shutdown();
    }

    #[test]
    fn anchors_stay_in_the_target_and_attachments_are_not_listed() {
        let (vault, _data, core) = indexed(&[("a.md", "[[b#Раздел]] ![[pic.png|200]] [[#Тут]] [[Нет#Раздел]]"), ("b.md", "# Раздел")]);
        let out = run(&core, &request(vault.path(), "a.md", Mode::Outgoing));
        assert_eq!(out.items.len(), 2);
        assert!(matches!(&out.items[0].target, Target::Note(p, None) if p.ends_with("b.md")));
        assert!(matches!(&out.items[1].target, Target::Wiki(t) if t == "Нет#Раздел"));
        let back = run(&core, &request(vault.path(), "b.md", Mode::Backlinks));
        assert_eq!(back.items.len(), 1);
        core.shutdown();
    }
}
