use std::path::Path;

use masonry::app::RenderRoot;

use super::*;
use crate::app::GithubEvent;
use crate::app::jobs;
use crate::plugin_github::{Github, TOKEN_SECRET};
use crate::ui::settings::schema::{GithubState, GithubStatus};

impl App {
    fn github_token(&self) -> Option<String> {
        self.secrets.values().get(TOKEN_SECRET).cloned()
    }

    fn github_trust_key(&self) -> Option<String> {
        // GitHub releases are a separate trust domain from the catalog: only
        // an explicitly configured operator key applies here, not the built-in
        // catalog key.
        let key = self
            .workspace
            .core
            .settings
            .get_config()
            .plugins
            .trust_key
            .trim()
            .to_owned();
        (!key.is_empty()).then_some(key)
    }

    pub(super) fn check_github(&mut self) -> Effect {
        let repo = match crate::plugin_github::parse_repo(&self.github_repo) {
            Ok(repo) => repo,
            Err(error) => {
                self.github = GithubState {
                    error: Some(error),
                    ..GithubState::default()
                };
                return Effect::Content;
            }
        };
        self.github = GithubState {
            status: GithubStatus::Checking,
            ..GithubState::default()
        };
        let token = self.github_token();
        let trust = self.github_trust_key();
        let source = Github::with_cache(&self.workspace.data_dir);
        let tx = self.github_tx.clone();
        self.own(jobs::deliver(
            "plugin github",
            tx,
            &self.workspace.wake,
            move || {
                let result = crate::plugin_github::resolve_latest(
                    &source,
                    &repo,
                    token.as_deref(),
                    None,
                    trust.as_deref(),
                );
                Some(GithubEvent::Checked {
                    target: None,
                    result,
                })
            },
        ));
        Effect::Content
    }

    pub(super) fn check_github_update(&mut self, id: &str) -> Effect {
        let Some(plugin) = self
            .installed_plugins
            .iter()
            .find(|plugin| plugin.id == id)
            .cloned()
        else {
            self.github.error = Some(format!("plugin is not installed: {id}"));
            return Effect::Content;
        };
        let Some(github) = plugin.github else {
            self.github.error = Some(format!("plugin has no GitHub source: {id}"));
            return Effect::Content;
        };
        let repo = match crate::plugin_github::parse_repo(&github.repo) {
            Ok(repo) => repo,
            Err(error) => {
                self.github.error = Some(error);
                return Effect::Content;
            }
        };
        self.github = GithubState {
            status: GithubStatus::Checking,
            target: Some(id.to_owned()),
            ..GithubState::default()
        };
        let token = self.github_token();
        let trust = self.github_trust_key();
        let source = Github::with_cache(&self.workspace.data_dir);
        let expected = id.to_owned();
        let tx = self.github_tx.clone();
        self.own(jobs::deliver(
            "plugin github update",
            tx,
            &self.workspace.wake,
            move || {
                let result = crate::plugin_github::resolve_latest(
                    &source,
                    &repo,
                    token.as_deref(),
                    Some(&expected),
                    trust.as_deref(),
                );
                Some(GithubEvent::Checked {
                    target: Some(expected),
                    result,
                })
            },
        ));
        Effect::Content
    }

    pub(super) fn select_github_asset(&mut self, index: usize) -> Effect {
        let valid = self
            .github
            .release
            .as_ref()
            .is_some_and(|release| index < release.assets.len());
        if valid {
            self.github.selected = Some(index);
            self.github.error = None;
        }
        Effect::Content
    }

    pub(super) fn install_github(&mut self) -> Effect {
        let Some(release) = self.github.release.clone() else {
            self.github.error = Some("check a GitHub repository first".into());
            return Effect::Content;
        };
        let Some(index) = self.github.selected else {
            self.github.error = Some("choose a package file".into());
            return Effect::Content;
        };
        let Some(asset) = release.assets.get(index).cloned() else {
            self.github.error = Some("the selected package is missing".into());
            return Effect::Content;
        };
        if !asset.can_install() {
            let reason = asset
                .compatible
                .clone()
                .or_else(|| match &asset.signature {
                    crate::plugin_github::SignatureStatus::Invalid(error) => Some(error.clone()),
                    _ => None,
                })
                .unwrap_or_else(|| "the package cannot be installed".into());
            self.github.error = Some(reason);
            return Effect::Content;
        }
        if let Some(target) = &self.github.target
            && target != &asset.manifest.id
        {
            self.github.error = Some(format!(
                "the selected package is {}, not {target}",
                asset.manifest.id
            ));
            return Effect::Content;
        }
        let Some(scope) = self.workspace.root.folder().map(Path::to_path_buf) else {
            self.github.error = Some("no vault is open".into());
            return Effect::Content;
        };
        let token = self.github_token();
        let trust = self.github_trust_key();
        let cache = crate::plugin_cache::PackageCache::new(&self.workspace.data_dir);
        let source = Github::with_cache(&self.workspace.data_dir);
        let repo = release.repo.clone();
        let id = asset.manifest.id.clone();
        let version = asset.manifest.version.clone();
        self.github.status = GithubStatus::Installing;
        self.github.error = None;
        let tx = self.github_tx.clone();
        self.own(jobs::deliver(
            "plugin github install",
            tx,
            &self.workspace.wake,
            move || {
                let result = crate::plugin_github::install(crate::plugin_github::GithubInstall {
                    source: &source,
                    scope: &scope,
                    cache: &cache,
                    repo: &repo,
                    token: token.as_deref(),
                    trust_key: trust.as_deref(),
                    release: &release,
                    asset: &asset,
                })
                .map(|_| ());
                Some(GithubEvent::Installed {
                    id,
                    version,
                    result,
                })
            },
        ));
        Effect::Content
    }

    pub(super) fn cancel_github(&mut self) -> Effect {
        self.github = GithubState::default();
        Effect::Content
    }

    pub(super) fn save_github_token(&mut self, value: Option<&str>) -> Result<(), String> {
        match value.filter(|value| !value.is_empty()) {
            Some(value) => self.secrets.set(TOKEN_SECRET, value),
            None => self.secrets.remove(TOKEN_SECRET),
        }
    }

    pub(in crate::app) fn poll_github(&mut self, root: &mut RenderRoot) {
        let mut refresh = false;
        while let Ok(event) = self.github_rx.try_recv() {
            refresh = true;
            match event {
                GithubEvent::Checked { target, result } => match result {
                    Ok(release) => {
                        if let Some(id) = &target
                            && self.installed_plugins.iter().any(|plugin| {
                                &plugin.id == id
                                    && plugin.github.as_ref().is_some_and(|github| {
                                        github.tag.as_deref() == Some(release.tag.as_str())
                                            && github.commit.as_deref()
                                                == Some(release.commit.as_str())
                                    })
                            })
                        {
                            self.github = GithubState {
                                status: GithubStatus::UpToDate,
                                target,
                                ..GithubState::default()
                            };
                            continue;
                        }
                        let selected = crate::plugin_github::default_asset(&release);
                        self.github = GithubState {
                            status: GithubStatus::Ready,
                            target,
                            release: Some(release),
                            selected,
                            error: None,
                        };
                    }
                    Err(error) => {
                        self.github = GithubState {
                            error: Some(error),
                            target,
                            ..GithubState::default()
                        };
                    }
                },
                GithubEvent::Installed {
                    id,
                    version,
                    result,
                } => match result {
                    Ok(()) => {
                        self.github.status = GithubStatus::Installed;
                        self.github.error = None;
                        self.github.release = None;
                        self.github.selected = None;
                        self.activate_installed_package(&id, crate::plugins::PluginSource::GitHub);
                        self.record_plugin_journal(
                            &id,
                            &version,
                            crate::plugins::PluginSource::GitHub,
                            crate::plugins::PluginJournalEvent::Installed,
                            &[],
                            None,
                        );
                        self.install_plugins();
                        self.catalog.entries = self.catalog_rows();
                        self.refresh_cache_stats();
                        self.replace_root(root);
                        report!("Плагин {id} {version} установлен с GitHub");
                    }
                    Err(error) => {
                        self.github.status = GithubStatus::Ready;
                        self.github.error = Some(error);
                    }
                },
            }
        }
        if refresh {
            self.refresh_section(root, Section::Plugins);
        }
    }
}
