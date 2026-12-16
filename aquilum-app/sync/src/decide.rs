#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Absent,
    Same,
    Changed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Push,
    Pull,
    DeleteLocal,
    DeleteRemote,
    Conflict,
    Match,
    Forget,
}

/// Pure sync decision table: compare local/remote sides and equality.
pub fn decide(local: Side, remote: Side, equal: bool) -> Option<Action> {
    match (local, remote) {
        (Side::Same, Side::Same) => None,
        (Side::Absent, Side::Absent) => Some(Action::Forget),
        (Side::Changed, Side::Changed) if equal => Some(Action::Match),
        (Side::Changed, Side::Changed) => Some(Action::Conflict),
        (Side::Changed, _) => Some(Action::Push),
        (_, Side::Changed) => Some(Action::Pull),
        (Side::Absent, Side::Same) => Some(Action::DeleteRemote),
        (Side::Same, Side::Absent) => Some(Action::DeleteLocal),
    }
}

use crate::records::Record;
use crate::remote::RemoteFile;
use crate::scan::LocalFile;

/// Remap a decision when the vault is a backup copy of its cloud.
pub fn copied(action: Action, local_present: bool, record_present: bool) -> Option<Action> {
    match action {
        Action::Pull if !local_present => record_present.then_some(Action::DeleteRemote),
        Action::Pull | Action::Conflict | Action::DeleteLocal => Some(Action::Push),
        action => Some(action),
    }
}

/// Whether a remote file is the same version as the recorded one.
pub fn same_version(file: &RemoteFile, recorded: &RemoteFile) -> bool {
    file.rev == recorded.rev || !file.checksum.is_empty() && file.checksum == recorded.checksum
}

/// Whether local/remote metadata drifted from the recorded sync state.
pub fn drifted(record: Option<&Record>, local: Option<&LocalFile>, remote: Option<&RemoteFile>) -> bool {
    match (record, local, remote) {
        (Some(record), Some(local), Some(remote)) => {
            local.size != record.size || local.modified != record.modified || remote.rev != record.remote.rev
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_decision_table_covers_every_side_combination() {
        use Action::*;
        use Side::*;
        assert_eq!(decide(Same, Same, false), None);
        assert_eq!(decide(Absent, Absent, false), Some(Forget));
        assert_eq!(decide(Changed, Changed, true), Some(Match));
        assert_eq!(decide(Changed, Changed, false), Some(Conflict));
        assert_eq!(decide(Changed, Same, false), Some(Push));
        assert_eq!(decide(Changed, Absent, false), Some(Push));
        assert_eq!(decide(Same, Changed, false), Some(Pull));
        assert_eq!(decide(Absent, Changed, false), Some(Pull));
        assert_eq!(decide(Absent, Same, false), Some(DeleteRemote));
        assert_eq!(decide(Same, Absent, false), Some(DeleteLocal));
    }

    #[test]
    fn backup_remapping_and_version_helpers_match_sync_rules() {
        use Action::*;
        assert_eq!(copied(Pull, false, true), Some(DeleteRemote));
        assert_eq!(copied(Pull, false, false), None);
        assert_eq!(copied(Pull, true, true), Some(Push));
        assert_eq!(copied(Conflict, true, true), Some(Push));
        assert_eq!(copied(DeleteLocal, true, true), Some(Push));
        assert_eq!(copied(Push, false, true), Some(Push));
        let file = RemoteFile { path: "a".into(), id: "i".into(), rev: "r1".into(), checksum: "c1".into(), size: 1, modified: 2 };
        let mut other = file.clone();
        assert!(same_version(&file, &other));
        other.rev = "r2".into();
        other.checksum = "c2".into();
        assert!(!same_version(&file, &other));
        other.checksum = "c1".into();
        assert!(same_version(&file, &other));
        let record = Record { hash: "h".into(), size: 3, modified: 4, remote: file.clone() };
        let local = LocalFile { path: "a".into(), size: 3, modified: 4 };
        assert!(!drifted(Some(&record), Some(&local), Some(&file)));
        let changed = LocalFile { modified: 5, ..local.clone() };
        assert!(drifted(Some(&record), Some(&changed), Some(&file)));
        assert!(!drifted(None, Some(&local), Some(&file)));
    }
}
