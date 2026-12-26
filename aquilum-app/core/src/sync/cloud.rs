//! Thin adapter: pure cloud profile identity lives in `milly-sync`; network
//! wiring and vault visibility filtering stay in core.

use super::dropbox::{self, Dropbox};
use super::yandex::{self, Yandex};
use super::{Account, Remote, RemoteError, SyncError, Tokens};
use crate::web_agent::{agent, web_agent, TRANSFER_TIMEOUT};
use crate::search::paths::is_hidden_name;
use std::ffi::OsStr;
use std::io;
use std::path::Path;
use std::sync::Arc;

pub use milly_sync::cloud::Cloud;

pub(super) fn account(cloud: Cloud, folder: &Path, key_dir: &Path) -> Result<Account, SyncError> {
    Ok(Account::open_in(cloud.client(), web_agent("sync"), folder.join(cloud.account_file()), key_dir)?.ok_or(RemoteError::Auth)?)
}

pub(super) fn save(cloud: Cloud, folder: &Path, key_dir: &Path, tokens: Tokens) -> io::Result<()> {
    Account::new_in(cloud.client(), web_agent("sync"), folder.join(cloud.account_file()), key_dir, tokens).map(drop)
}

pub(super) fn open(cloud: Cloud, folder: &Path, key_dir: &Path, name: &str) -> Result<Arc<dyn Remote>, SyncError> {
    let (account, agent) = (account(cloud, folder, key_dir)?, agent("sync", TRANSFER_TIMEOUT));
    Ok(match cloud {
        Cloud::Dropbox => Arc::new(Dropbox::new(account, agent, name)),
        Cloud::Yandex => Arc::new(Yandex::new(account, agent, name)),
    })
}

pub(super) fn owner(cloud: Cloud, folder: &Path, key_dir: &Path) -> Result<String, SyncError> {
    let account = account(cloud, folder, key_dir)?;
    Ok(match cloud {
        Cloud::Dropbox => dropbox::owner(account, web_agent("sync"))?,
        Cloud::Yandex => yandex::owner(account, web_agent("sync"))?,
    })
}

pub(super) fn vaults(cloud: Cloud, folder: &Path, key_dir: &Path) -> Result<Vec<String>, SyncError> {
    let account = account(cloud, folder, key_dir)?;
    let names = match cloud {
        Cloud::Dropbox => dropbox::vaults(account, web_agent("sync"))?,
        Cloud::Yandex => yandex::vaults(account, web_agent("sync"))?,
    };
    Ok(visible(names))
}

fn visible(mut names: Vec<String>) -> Vec<String> {
    names.retain(|name| !is_hidden_name(OsStr::new(name)));
    names.sort_by(|left, right| crate::text::collate::compare(left, right));
    names
}

#[cfg(test)]
mod tests {
    use super::Cloud;
    use crate::sync::Phone;
    use url::Url;

    use super::visible;

    #[test]
    fn the_phone_returns_to_the_app_after_login_to_any_cloud() {
        let manifest = include_str!("../../../android/app/src/main/AndroidManifest.xml");
        for cloud in Cloud::ALL {
            let client = cloud.client();
            let scheme = match client.phone {
                Phone::Connect(_) => format!("db-{}", client.id),
                Phone::Redirect(redirect) => Url::parse(redirect).unwrap().scheme().to_owned(),
            };
            assert!(manifest.contains(&format!("android:scheme=\"{scheme}\"")), "{}: в манифесте нет схемы {scheme}", cloud.key());
        }
    }

    #[test]
    fn vaults_are_the_visible_folders_in_reading_order() {
        let names = ["NeuroNet", ".obsidian", "aquilum", "._скрыт"].map(String::from).to_vec();
        assert_eq!(visible(names), ["aquilum", "NeuroNet"]);
    }
}
