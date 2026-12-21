use super::*;
use crate::links::{Item, Listing, Target};

impl App {
    pub(super) fn path_listing(&self) -> Listing {
        let current = self.navigation.index();
        let root = self.tree.root();
        let items = self
            .navigation
            .entries()
            .iter()
            .enumerate()
            .filter_map(|(index, path)| {
                if !path.is_file() {
                    return None;
                }
                let title = path
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.to_string_lossy().into_owned());
                let relative = root
                    .and_then(|root| path.strip_prefix(root).ok())
                    .map(|relative| relative.to_string_lossy().replace('\\', "/"));
                let folder = relative
                    .as_deref()
                    .and_then(|relative| relative.rsplit_once('/'))
                    .map(|(folder, _)| folder.to_owned())
                    .filter(|folder| !folder.is_empty());
                let counter = if Some(index) == current {
                    Some(crate::i18n::t("backlinks.pathCurrent"))
                } else {
                    folder
                };
                Some(Item {
                    title,
                    counter,
                    target: Target::Note(path.clone(), None),
                    reasons: relative.into_iter().collect(),
                    depth: 0,
                    level: None,
                })
            })
            .collect::<Vec<_>>();
        let notice = items.is_empty().then(|| crate::i18n::t("backlinks.pathEmpty"));
        Listing {
            generation: self.panel_generation,
            items,
            mentions: Vec::new(),
            notice,
        }
    }
}
