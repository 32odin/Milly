//! Pure sync status model: connection, human description and severity order.

use crate::progress::Progress;

#[derive(Clone, Debug, PartialEq)]
pub enum SyncStatus {
    Off(Option<String>),
    Login,
    Ready,
    Running(Progress),
    Deletions { planned: usize, synced: usize },
    Offline,
    Unsynced { files: usize, first: String },
    Failed(String),
}

impl SyncStatus {
    pub fn connected(&self) -> bool {
        !matches!(self, Self::Off(_) | Self::Login)
    }

    pub fn describe(&self) -> String {
        match self {
            Self::Deletions { planned, synced } => {
                format!("ждёт разрешения удалить {planned} из {synced} файлов")
            }
            Self::Offline => "нет сети".to_owned(),
            Self::Unsynced { files, first } => {
                format!("не синхронизировано файлов: {files}, первый — {first}")
            }
            Self::Failed(error) => error.clone(),
            other => format!("{other:?}"),
        }
    }

    pub fn failed(&self) -> Option<&String> {
        match self {
            Self::Failed(error) => Some(error),
            _ => None,
        }
    }

    pub fn severity(&self) -> u8 {
        match self {
            Self::Off(_) | Self::Login | Self::Ready | Self::Running(_) => 0,
            Self::Offline => 1,
            Self::Unsynced { .. } => 2,
            Self::Failed(_) => 3,
            Self::Deletions { .. } => 4,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::Count;

    #[test]
    fn connection_and_descriptions_cover_the_status_variants() {
        assert!(!SyncStatus::Off(None).connected());
        assert!(!SyncStatus::Login.connected());
        assert!(SyncStatus::Ready.connected());
        assert_eq!(SyncStatus::Offline.describe(), "нет сети");
        assert_eq!(SyncStatus::Failed("boom".into()).describe(), "boom");
        assert_eq!(
            SyncStatus::Unsynced {
                files: 2,
                first: "a.md: bad".into()
            }
            .describe(),
            "не синхронизировано файлов: 2, первый — a.md: bad"
        );
        assert_eq!(
            SyncStatus::Deletions {
                planned: 3,
                synced: 10
            }
            .describe(),
            "ждёт разрешения удалить 3 из 10 файлов"
        );
    }

    #[test]
    fn severity_orders_problems_and_failed_is_exposed() {
        let order = [
            SyncStatus::Ready,
            SyncStatus::Offline,
            SyncStatus::Unsynced {
                files: 1,
                first: String::new(),
            },
            SyncStatus::Failed("x".into()),
            SyncStatus::Deletions {
                planned: 1,
                synced: 2,
            },
        ];
        for pair in order.windows(2) {
            assert_eq!(pair[0].severity() + 1, pair[1].severity());
        }
        assert_eq!(
            SyncStatus::Failed("x".into()).failed(),
            Some(&"x".to_owned())
        );
        assert_eq!(
            SyncStatus::Running(Progress {
                down: Count { done: 0, total: 1 },
                ..Default::default()
            })
            .failed(),
            None
        );
    }
}
