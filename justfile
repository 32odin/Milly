# Fast commands for local/AI development. Run from the repository root.
# Requires `just`; the same commands are in docs/TESTING.md.

default: check

check:
    cd aquilum-app && cargo check --workspace

test-fast:
    cd aquilum-app && cargo test -p milly-api && cargo test -p milly-content && cargo test -p milly-kernel lua && cargo test -p milly-plugin-bases

test-native:
    cd aquilum-app && cargo test -p aquilum-native plugins && cargo test -p aquilum-native snapshot

test-slow:
    cd aquilum-app && cargo test -p aquilum-native settings

test-all:
    cd aquilum-app && cargo test --workspace --locked

clippy-new:
    cd aquilum-app && cargo clippy -p milly-api -p milly-content -p milly-export -p milly-plugin-hello -p milly-plugin-books -p milly-plugin-dataview -p milly-plugin-speech -p milly-plugin-mermaid -p milly-plugin-math -p milly-plugin-bases -- -D warnings

deny:
    cd aquilum-app && cargo deny check
