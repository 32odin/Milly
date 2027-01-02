use super::*;
use crate::app::confirm::Confirmed;
use crate::links::Target;
use crate::ui::widgets::Pressed;

fn harness(files: &[&str]) -> Harness {
    let mut h = Harness::new();
    for name in files {
        std::fs::write(h.vault_root().join(name), "#!/bin/sh\n").unwrap();
    }
    h.write_note("note.md", "text");
    h.open(h.vault.path().join("note.md"));
    h
}

fn answer(h: &mut Harness, open: bool) {
    let Some(Popup::Confirm(dialog, Confirmed::LaunchFile(_))) = &h.app.popup else {
        panic!("the file must be asked about");
    };
    let button = if open { dialog.confirm() } else { dialog.cancel() };
    h.act(button, Pressed);
}

#[test]
fn a_link_to_a_program_starts_it_only_after_an_answer() {
    let mut h = harness(&["run.sh"]);
    let file = aquilum_core::search::paths::canonical_path(&h.vault_root().join("run.sh"));
    h.app.open_relative_link(&mut h.root, "run.sh", false);
    assert!(h.app.launched.is_empty(), "nothing starts before the answer");
    let Some(Popup::Confirm(dialog, _)) = &h.app.popup else { panic!("no question") };
    let shown = texts(h.root.get_widget(dialog.layer).unwrap());
    assert!(shown.iter().any(|line| line.contains(&*file.to_string_lossy())), "{shown:?}");
    answer(&mut h, false);
    assert!(h.app.launched.is_empty());

    h.app.open_target(&mut h.root, Target::Wiki("run.sh".into()), false);
    answer(&mut h, true);
    assert_eq!(h.app.launched, [file]);
}

#[test]
fn a_document_in_the_vault_opens_at_once() {
    let mut h = harness(&["contract.docx"]);
    h.app.open_relative_link(&mut h.root, "contract.docx", false);
    assert!(h.app.popup.is_none());
    assert_eq!(h.app.launched.len(), 1);
}

#[test]
fn a_file_outside_the_vault_is_asked_about_whatever_its_type() {
    let outside = crate::test_dir::tempdir();
    let file = outside.path().join("contract.docx");
    std::fs::write(&file, "text").unwrap();
    let mut h = harness(&[]);
    h.app.open_relative_link(&mut h.root, &file.to_string_lossy(), false);
    answer(&mut h, false);
    assert!(h.app.launched.is_empty());
}

#[cfg(unix)]
#[test]
fn a_document_name_does_not_hide_a_program_behind_a_link() {
    let mut h = harness(&["run.sh"]);
    let root = h.vault_root();
    std::os::unix::fs::symlink(root.join("run.sh"), root.join("contract.docx")).unwrap();
    h.app.open_relative_link(&mut h.root, "contract.docx", false);
    answer(&mut h, false);
    assert!(h.app.launched.is_empty());
}
