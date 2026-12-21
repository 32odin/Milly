//! JSON Canvas 1.0 parser and lossless editing helpers.

mod edit;
mod parse;

pub use edit::{
    add_edge, add_file_node, add_link_node, add_text_node, delete_edge, delete_node, move_node,
    rename_file_links,
};
pub use parse::{Canvas, Edge, End, Node, NodeKind, Side, parse};
