use super::*;

#[test]
fn the_builtin_plugin_activates_through_the_kernel() {
    let h = Harness::new();
    assert_eq!(h.app.plugin_registry.len(), 1);
    assert!(
        h.app.plugin_log.messages().iter().any(|(_, message)| message == "Milly API 0 ready"),
        "встроенный плагин не активировался"
    );
}
