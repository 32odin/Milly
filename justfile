# Fast commands for local/AI development. Run from the repository root.
# Requires `just`; the same commands are in docs/TESTING.md.

default: check

check:
    cd aquilum-app && cargo check --workspace

test-fast:
    cd aquilum-app && cargo test -p milly-api && cargo test -p milly-content && cargo test -p milly-graph && cargo test -p milly-fling && cargo test -p milly-ime && cargo test -p milly-time && cargo test -p milly-keymap && cargo test -p milly-secrets && cargo test -p milly-reader && cargo test -p milly-cover && cargo test -p milly-theme && cargo test -p milly-motion && cargo test -p milly-replay && cargo test -p milly-i18n && cargo test -p milly-kernel lua && cargo test -p milly-plugin-bases && cargo test -p milly-plugin-system && cargo test -p milly-editor && cargo test -p milly-cli

# Architecture boundary and dependency checks (fast; run on architecture slices).
architecture:
    cd aquilum-app && cargo test -p aquilum-health --test architecture --test dependencies

# Full source-health audit (includes duplicate-code debt; see docs/ARCHITECTURE.md).
health:
    cd aquilum-app && cargo test -p aquilum-health

# Narrow per-slice loop. Example: just test-slice aquilum-native app::search
test-slice crate filter:
    cd aquilum-app && cargo check -p {{crate}} --tests && cargo test -p {{crate}} --lib {{filter}}

test-native:
    cd aquilum-app && cargo test -p aquilum-native plugins && cargo test -p aquilum-native snapshot

test-slow:
    cd aquilum-app && cargo test -p aquilum-native settings

# Full workspace gate: run at the end of a series of slices or before release.
test-release:
    cd aquilum-app && cargo test --workspace --locked

test-all: test-release

clippy-new:
    cd aquilum-app && cargo clippy -p milly-api -p milly-content -p milly-export -p milly-graph -p milly-fling -p milly-ime -p milly-time -p milly-keymap -p milly-secrets -p milly-reader -p milly-cover -p milly-theme -p milly-motion -p milly-replay -p milly-i18n -p milly-cli -p milly-plugin-hello -p milly-plugin-books -p milly-plugin-dataview -p milly-plugin-speech -p milly-plugin-mermaid -p milly-plugin-math -p milly-plugin-bases --no-deps -- -D warnings

deny:
    cd aquilum-app && cargo deny check
