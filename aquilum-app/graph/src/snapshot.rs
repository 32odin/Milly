use super::Graph;

const HEADER: usize = 16;

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn f32_at(bytes: &[u8], at: usize) -> Option<f32> {
    Some(f32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// A decoded core graph snapshot, before paths are attached.
pub struct Snapshot {
    pub positions: Vec<[f32; 2]>,
    pub created: Vec<f32>,
    pub modified: Vec<f32>,
    pub degrees: Vec<u32>,
    pub edges: Vec<[u32; 2]>,
}

impl Snapshot {
    /// Decode the little-endian binary snapshot produced by `aquilum-core`.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let nodes = u32_at(bytes, 0)? as usize;
        let edges = u32_at(bytes, 4)? as usize;
        let mut at = HEADER;
        let mut next_f32 = |count: usize| -> Option<Vec<f32>> {
            let values = (0..count)
                .map(|i| f32_at(bytes, at + i * 4))
                .collect::<Option<Vec<_>>>()?;
            at += count * 4;
            Some(values)
        };
        let flat = next_f32(nodes * 2)?;
        let created = next_f32(nodes)?;
        let modified = next_f32(nodes)?;
        let degrees = (0..nodes)
            .map(|i| u32_at(bytes, at + i * 4))
            .collect::<Option<Vec<_>>>()?;
        at += nodes * 4;
        let pairs = (0..edges)
            .map(|i| Some([u32_at(bytes, at + i * 8)?, u32_at(bytes, at + i * 8 + 4)?]))
            .collect::<Option<Vec<_>>>()?;
        let positions = flat
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&[x, y]| [x, y])
            .collect();
        Some(Snapshot {
            positions,
            created,
            modified,
            degrees,
            edges: pairs,
        })
    }

    /// Build the queryable graph from this snapshot and its note paths.
    pub fn into_graph(self, paths: Vec<String>) -> Graph {
        Graph::new(
            self.positions,
            self.created,
            self.modified,
            self.degrees,
            self.edges,
            paths,
        )
    }
}
