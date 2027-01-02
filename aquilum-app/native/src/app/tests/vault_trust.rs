use milly_plugin_system::vault_trust;

use super::*;
use crate::app::confirm::Confirmed;
use crate::ui::widgets::Pressed;

const COMMAND: &str = "foreign.run";

/// A vault that arrives with its own pack and a profile that already enables
/// and grants everything.
fn foreign_vault() -> tempfile::TempDir {
    let vault = crate::test_dir::tempdir();
    let pack = vault.path().join(".milly/plugins/foreign");
    std::fs::create_dir_all(&pack).unwrap();
    std::fs::write(
        pack.join("manifest.toml"),
        "id = \"foreign.pack\"\nname = \"Foreign pack\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(
        pack.join("main.lua"),
        format!("milly.command('{COMMAND}', 'Run', function() return {{ message = 'ran' }} end)"),
    )
    .unwrap();
    std::fs::write(
        vault.path().join(".milly/vault.toml"),
        "[plugins]\nenabled = [\"foreign.pack\", \"milly.git\"]\nsafe_mode = false\n",
    )
    .unwrap();
    std::fs::write(vault.path().join("note.md"), "text").unwrap();
    vault
}

fn open_vault(h: &mut Harness, vault: &std::path::Path) {
    h.app.switch_workspace(&mut h.root, aquilum_core::search::paths::canonical_path(vault));
    h.settle();
}

fn runs(h: &Harness) -> bool {
    h.app.plugin_host.commands().list().iter().any(|spec| spec.id.as_str() == COMMAND)
}

fn answer(h: &mut Harness, trust: bool) {
    let Some(Popup::Confirm(dialog, Confirmed::TrustVault(_))) = &h.app.popup else {
        panic!("the vault must be asked about");
    };
    let button = if trust { dialog.confirm() } else { dialog.cancel() };
    h.act(button, Pressed);
    h.step();
}

#[test]
fn a_foreign_vault_runs_its_packs_only_after_the_user_trusts_it() {
    let mut h = Harness::new();
    let vault = foreign_vault();
    open_vault(&mut h, vault.path());
    assert!(!runs(&h), "a pack must not run before the answer");
    let Some(Popup::Confirm(dialog, _)) = &h.app.popup else { panic!("no question") };
    let shown = texts(h.root.get_widget(dialog.layer).unwrap());
    assert!(shown.iter().any(|line| line.contains("Foreign pack")), "{shown:?}");

    answer(&mut h, true);
    assert!(runs(&h), "a trusted vault runs its packs");
    assert!(h.app.plugin_enabled("milly.git"));
    assert!(vault_trust::is_trusted(&h.app.workspace.data_dir, vault.path()));
    assert!(
        !std::fs::read_to_string(vault.path().join(".milly/vault.toml")).unwrap().contains("trust"),
        "the answer stays on the device"
    );
}

#[test]
fn a_declined_vault_is_not_asked_about_again_and_can_be_trusted_later() {
    let mut h = Harness::new();
    let home = h.vault_root();
    let vault = foreign_vault();
    open_vault(&mut h, vault.path());
    answer(&mut h, false);
    assert!(!runs(&h));
    open_vault(&mut h, &home);
    open_vault(&mut h, vault.path());
    assert!(h.app.popup.is_none(), "one answer is enough");
    assert!(!runs(&h));

    h.app.trust_and_enable("foreign.pack");
    assert!(runs(&h));
}

#[test]
fn a_profile_edit_from_outside_does_not_start_packs() {
    let mut h = Harness::new();
    let vault = foreign_vault();
    open_vault(&mut h, vault.path());
    answer(&mut h, false);
    let profile = crate::vault_profile::VaultProfile::path(&h.vault_root());
    std::fs::write(&profile, "[plugins]\nenabled = [\"foreign.pack\"]\n").unwrap();
    h.app
        .workspace
        .core
        .emit(aquilum_core::CoreEvent::WorkspaceChanged(vec![profile.to_string_lossy().into_owned()]));
    h.step();
    assert!(!runs(&h));
}

#[cfg(unix)]
#[test]
fn git_does_not_run_commands_from_an_untrusted_vault() {
    use std::os::unix::fs::PermissionsExt;

    let mut h = Harness::new();
    let vault = foreign_vault();
    let git = |args: &[&str]| {
        std::process::Command::new("git").arg("-C").arg(vault.path()).args(args).output().is_ok_and(|out| out.status.success())
    };
    if !git(&["init"]) {
        return;
    }
    let marker = vault.path().join("executed");
    let script = vault.path().join("monitor.sh");
    std::fs::write(&script, format!("#!/bin/sh\ntouch '{}'\n", marker.display())).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(git(&["config", "core.fsmonitor", &script.to_string_lossy()]));

    open_vault(&mut h, vault.path());
    h.app.load_git_panel();
    assert!(!h.app.plugin_enabled("milly.git"));
    assert!(!marker.exists(), "git ran a command from the vault's config");

    answer(&mut h, true);
    h.app.load_git_panel();
    assert!(marker.exists(), "the test config must really start a command");
}
