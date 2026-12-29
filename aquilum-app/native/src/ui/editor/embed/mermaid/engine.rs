//! Engine boundary for the single built-in Mermaid module.
//!
//! Classic keeps the current renderer behaviour. Next is the future shared
//! parser/model backend; it is internal until it can render a real family, so
//! no user-facing setting is exposed yet.

use masonry::core::BrushIndex;
use masonry::parley::Layout;

use super::super::{Drawing, Spec};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Engine {
    #[default]
    Classic,
    Next,
}

pub(crate) fn render(engine: Engine, source: &str, available: f64, print: bool, make: &mut dyn FnMut(&Spec) -> Layout<BrushIndex>) -> Option<Drawing> {
    match engine {
        Engine::Classic => super::classic::render(source, available, print, make),
        Engine::Next => super::next::render(source, available, print, make),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_is_the_default_engine_and_matches_the_public_entrypoint() {
        assert_eq!(Engine::default(), Engine::Classic);
        let source = "flowchart LR\n    Start --> Finish";
        let mut make = |_: &Spec| Layout::default();
        let public = super::super::mermaid(source, 600.0, false, &mut make).expect("public render");
        let classic = render(Engine::Classic, source, 600.0, false, &mut make).expect("classic render");
        assert_eq!(public.height, classic.height);
        assert_eq!(public.hits.len(), classic.hits.len());
        let next = render(Engine::Next, source, 600.0, false, &mut make).expect("Next now renders flowchart");
        assert!(next.height > 0.0);
        assert!(render(Engine::Next, "sequenceDiagram\n    A->>B: hi", 600.0, false, &mut make).is_none(), "unmigrated families stay on Classic until Next supports them");
    }
}
