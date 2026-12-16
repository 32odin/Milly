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
}
