mod inline;
mod table;

use super::blocks::{Block, classify};

fn blocks(text: &str) -> Vec<Block> {
    classify(text.split('\n')).into_iter().map(|(_, block)| block).collect()
}
