use super::*;
use crate::updater::Status;

pub(super) const AUTHOR_URL: &str = "https://t.me/dmitriy_yiu";
const REPOSITORY_URL: &str = "https://github.com/32odin/Milly";

pub fn update_row(status: &Status) -> Row {
    let description = match status {
        Status::Idle => t("settings.system.updatesIdle"),
        Status::Checking => t("settings.system.updatesChecking"),
        Status::Latest => t("settings.system.updatesLatest"),
        Status::Available(release) => t_with("settings.system.updatesAvailable", &[("version", &release.version)]),
        Status::Downloading { version, .. } | Status::Ready(version) => t_with("settings.system.updatesInstalling", &[("version", version)]),
        Status::Installing => t("update.installing"),
        Status::Failed(message) => t_with("settings.system.updatesFailed", &[("message", message)]),
        Status::ManualRequired { version, .. } => t_with("settings.system.updatesManualRequired", &[("version", version)]),
    };
    info(t("settings.system.manualUpdate"), Some(description), Control::Buttons(vec![update_button(status)]))
}

pub(super) fn update_button(status: &Status) -> Button {
    match status {
        Status::Available(_) => Button::new(t("settings.system.installUpdate"), Action::InstallUpdate),
        Status::Checking | Status::Downloading { .. } | Status::Ready(_) | Status::Installing => Button::new(t("settings.system.checkUpdates"), Action::CheckUpdates).enabled(false),
        Status::ManualRequired { url, .. } => Button::new(t("settings.system.downloadManual"), Action::OpenUrl(url.clone())),
        _ => Button::new(t("settings.system.checkUpdates"), Action::CheckUpdates),
    }
}

pub(super) fn system(config: &AppConfig, ctx: &Context) -> Vec<Block> {
    blocks(config, ctx, crate::system::DESKTOP)
}

fn blocks(config: &AppConfig, ctx: &Context, autostart: bool) -> Vec<Block> {
    let updates = match &ctx.update {
        Some(status) => {
            let auto = (!crate::updater::ASKS).then(|| row(t("settings.system.autoUpdate"), Some(t("settings.system.autoUpdateHint")), Control::Switch(config.updates.auto), |c, v| c.updates.auto = flag(v)));
            let manual = (crate::updater::ASKS || !config.updates.auto || matches!(status, Status::ManualRequired { .. })).then(|| update_row(status));
            let test = row(
                t("settings.system.testVersion"),
                Some(t("settings.system.testVersionHint")),
                Control::Text { value: config.updates.version_override.clone(), commit: true },
                |c, v| c.updates.version_override = text(v),
            );
            auto.into_iter().chain(manual).chain([test]).collect()
        }
        None => {
            let reason = t(if cfg!(feature = "installed") { "settings.system.updatesByPackage" } else { "settings.system.updatesUnavailable" });
            vec![info(t("settings.system.autoUpdate"), Some(reason), Control::Locked(false))]
        }
    };
    let startup = autostart.then(|| Block {
        title: t("settings.system.autostart"),
        rows: vec![match ctx.autostart {
            Some(on) => bound(t("settings.system.launch"), None, Control::Switch(on), Setter::Autostart),
            None => info(t("settings.system.launch"), Some(t("settings.system.launchUnavailable")), Control::Locked(false)),
        }],
    });
    let version = crate::updater::effective_version(&config.updates.version_override);
    let about = Block {
        title: t("settings.system.about"),
        rows: vec![
            info(
                t("settings.system.author"),
                Some(t("settings.system.authorHint")),
                Control::Buttons(vec![Button::new(AUTHOR_URL.to_owned(), Action::OpenUrl(AUTHOR_URL.to_owned()))]),
            ),
            info(
                t_with("settings.system.version", &[("version", version.as_str())]),
                Some(t("settings.system.versionHint")),
                Control::Buttons(vec![Button::new(t("settings.system.repository"), Action::OpenUrl(REPOSITORY_URL.to_owned()))]),
            ),
        ],
    };
    std::iter::once(Block { title: t("settings.system.updates"), rows: updates }).chain(startup).chain([about]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_startup_block_is_left_out_where_the_system_has_no_autostart() {
        let (config, ctx) = (AppConfig::default(), Context::new(1.0));
        let titles = |autostart| blocks(&config, &ctx, autostart).into_iter().map(|block| block.title).collect::<Vec<_>>();
        assert_eq!(titles(true).len(), 3);
        assert_eq!(titles(false).len(), 2);
        assert!(!titles(false).contains(&t("settings.system.autostart")));
        assert!(titles(true).contains(&t("settings.system.autostart")));
    }

    #[test]
    fn update_checks_expose_the_test_version_override_row() {
        let mut config = AppConfig::default();
        config.updates.version_override = "0.4.9".into();
        let mut ctx = Context::new(1.0);
        ctx.update = Some(Status::Idle);
        let rows: Vec<_> = blocks(&config, &ctx, false).into_iter().flat_map(|block| block.rows).collect();
        let row = rows
            .iter()
            .find(|row| row.label == t("settings.system.testVersion"))
            .expect("test version row");
        assert!(matches!(&row.control, Control::Text { value, commit: true } if value == "0.4.9"));
        assert!(rows.iter().any(|row| row.label == t_with("settings.system.version", &[("version", "0.4.9")])));
    }
}
