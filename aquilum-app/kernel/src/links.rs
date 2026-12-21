use std::path::Path;

use aquilum_core::search::models::{Backlink, OutgoingLink};
use aquilum_core::search::paths::relative_slash_path;
use milly_api::{LinkDirection, LinkEntry};

/// Convert core backlink/outgoing rows into vault-relative link entries for
/// block renderers (ADR-0061).
pub fn neighbor_links(
    root: &Path,
    backlinks: &[Backlink],
    outgoing: &[OutgoingLink],
) -> Vec<LinkEntry> {
    let mut links = Vec::with_capacity(backlinks.len() + outgoing.len());
    for backlink in backlinks {
        links.push(LinkEntry {
            direction: LinkDirection::Incoming,
            path: Some(relative_slash_path(root, Path::new(&backlink.path))),
            title: backlink.title.clone(),
            target: String::new(),
        });
    }
    for link in outgoing {
        links.push(LinkEntry {
            direction: LinkDirection::Outgoing,
            path: link
                .path
                .as_deref()
                .map(|path| relative_slash_path(root, Path::new(path))),
            title: link.title.clone(),
            target: link.target.clone(),
        });
    }
    links
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backlinks_and_outgoing_links_become_relative_entries() {
        let root = Path::new("vault");
        let backlinks = [Backlink {
            path: root.join("Notes/Source.md").to_string_lossy().into_owned(),
            title: "Source".into(),
            offset: 0,
        }];
        let outgoing = [
            OutgoingLink {
                target: "Notes/Target".into(),
                title: "Target".into(),
                path: Some(root.join("Notes/Target.md").to_string_lossy().into_owned()),
            },
            OutgoingLink {
                target: "Missing".into(),
                title: "Missing".into(),
                path: None,
            },
        ];
        let links = neighbor_links(root, &backlinks, &outgoing);
        assert_eq!(
            links,
            vec![
                LinkEntry {
                    direction: LinkDirection::Incoming,
                    path: Some("Notes/Source.md".into()),
                    title: "Source".into(),
                    target: String::new(),
                },
                LinkEntry {
                    direction: LinkDirection::Outgoing,
                    path: Some("Notes/Target.md".into()),
                    title: "Target".into(),
                    target: "Notes/Target".into(),
                },
                LinkEntry {
                    direction: LinkDirection::Outgoing,
                    path: None,
                    title: "Missing".into(),
                    target: "Missing".into(),
                },
            ]
        );
    }
}
