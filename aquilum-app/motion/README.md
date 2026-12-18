# milly-motion

Pure UI animation profile runtime for Milly.

## Responsibilities

- `Style`: transition character (`Swift`, `Balanced`, `Gentle`, `Off`) parsed
  from the `ui.animations` master switch and `ui.motion` setting.
- `apply` / `style` / `on`: thread-local active profile.
- `travel`, `progress`, `running`, `step`, `eased`, `approach`: duration and
  travel scaling plus progress helpers used by widgets, dialogs, settings
  reveal and scrolling.

## Boundaries

- Dependencies: `std` only. The crate must not depend on `aquilum-core`,
  `milly-kernel`, `milly-export`, `milly-plugin-system`, plugins, Masonry,
  winit, vello or `aquilum-native`.
- Design-token timings/easing constants (`ui::tokens::motion`), `ui::lint`
  rules and actual widget animation code stay in `aquilum-native`;
  `native/src/ui/motion.rs` re-exports this crate alongside the token
  constants so existing `crate::ui::motion::*` paths stay source-compatible.
- No plugin API or persistence format change is involved.

## Tests

```bash
cargo test -p milly-motion
```

The architecture gate (`aquilum-health`) classifies `milly-motion` as a pure
leaf crate, scans its sources and rejects host/UI imports under `motion/`.
