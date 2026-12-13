use aquilum_core::search::dataview::execute::{CellPart, QueryOutput};
use milly_api::DataviewResult;

/// Plain text view of a core Dataview result for plugin renderers.
pub fn result(output: QueryOutput) -> DataviewResult {
    DataviewResult {
        title: output.title,
        columns: output.columns,
        rows: output
            .rows
            .into_iter()
            .map(|cell| cell.parts.into_iter().map(part).collect())
            .collect(),
        truncated: output.truncated,
    }
}

fn part(part: CellPart) -> String {
    match part {
        CellPart::Text { text } => text,
        CellPart::Link { text, .. } => text,
        CellPart::Progress { percent } => format!("{percent:.0}%"),
        CellPart::Check { done, .. } => {
            if done {
                "☑".to_owned()
            } else {
                "☐".to_owned()
            }
        }
    }
}
