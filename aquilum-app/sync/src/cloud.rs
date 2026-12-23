//! Pure Milly cloud profile model: provider keys, local folders and OAuth clients.

use crate::dropbox;
use crate::oauth::Client;
use crate::yandex;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cloud {
    Dropbox,
    Yandex,
}

impl Cloud {
    pub const ALL: [Cloud; 2] = [Cloud::Dropbox, Cloud::Yandex];

    pub fn key(self) -> &'static str {
        match self {
            Self::Dropbox => "dropbox",
            Self::Yandex => "yandex",
        }
    }

    pub fn folder(self, app_data: &Path) -> PathBuf {
        if self == Self::Dropbox {
            app_data.join("sync")
        } else {
            app_data.join(format!("sync-{}", self.key()))
        }
    }

    pub fn account_file(self) -> String {
        format!("{}.json", self.key())
    }

    pub fn client(self) -> Client {
        match self {
            Self::Dropbox => dropbox::CLIENT,
            Self::Yandex => yandex::CLIENT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cloud_keeps_its_own_folder_and_account_file() {
        let data = Path::new("data");
        assert_eq!(Cloud::Dropbox.folder(data), data.join("sync"));
        assert_eq!(Cloud::Yandex.folder(data), data.join("sync-yandex"));
        assert_eq!(Cloud::Dropbox.account_file(), "dropbox.json");
        assert_eq!(Cloud::Yandex.account_file(), "yandex.json");
        assert!(
            !Cloud::Yandex
                .folder(data)
                .starts_with(Cloud::Dropbox.folder(data))
        );
        assert_ne!(Cloud::Dropbox.client().id, Cloud::Yandex.client().id);
    }
}
