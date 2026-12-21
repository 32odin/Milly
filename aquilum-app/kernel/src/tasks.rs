use std::path::Path;

use aquilum_core::search::dataview::execute::{CellPart, QueryOutput};
use milly_api::TaskEntry;

/// Convert a Dataview `TASK` result into the neutral task list handed to
/// renderers (ADR-0060). Rows without a checkbox are ignored.
pub fn task_entries(output: QueryOutput) -> Vec<TaskEntry> {
    let mut tasks = Vec::new();
    for cell in output.rows {
        let Some(check) = cell.parts.iter().find_map(|part| match part {
            CellPart::Check { done, target, line } => Some((*done, target, *line)),
            _ => None,
        }) else {
            continue;
        };
        let (done, path, line) = check;
        if path.is_empty() || line == 0 {
            continue;
        }
        let text = cell
            .parts
            .iter()
            .filter_map(|part| match part {
                CellPart::Text { text } | CellPart::Link { text, .. } => Some(text.as_str()),
                CellPart::Check { .. } | CellPart::Progress { .. } => None,
            })
            .collect::<String>();
        tasks.push(TaskEntry {
            title: aquilum_core::search::paths::title(Path::new(path)),
            path: path.clone(),
            line,
            done,
            text,
        });
    }
    tasks
}

#[cfg(test)]
mod tests {
    use super::*;
    use aquilum_core::search::dataview::execute::Cell;

    #[test]
    fn task_rows_become_renderer_entries() {
        let output = QueryOutput {
            shape: "tasks",
            title: None,
            refresh_seconds: None,
            columns: Vec::new(),
            rows: vec![
                Cell {
                    parts: vec![
                        CellPart::Check {
                            done: false,
                            target: "Notes/Plan.md".into(),
                            line: 3,
                        },
                        CellPart::Text {
                            text: "Ship tasks".into(),
                        },
                    ],
                },
                Cell {
                    parts: vec![CellPart::Text {
                        text: "not a task".into(),
                    }],
                },
            ],
            width: 1,
            total: 2,
            truncated: false,
        };
        let tasks = task_entries(output);
        assert_eq!(
            tasks,
            vec![TaskEntry {
                path: "Notes/Plan.md".into(),
                title: "Plan".into(),
                line: 3,
                done: false,
                text: "Ship tasks".into(),
            }]
        );
    }
}
