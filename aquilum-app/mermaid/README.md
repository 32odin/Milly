# milly-mermaid

Pure Mermaid syntax/model layer for Milly's Next engine. No Masonry, theme or
platform dependencies: native UI and export consume the same normalized scene.

## Invariants

- Parsers only build the neutral model; layout and painting stay outside.
- Frontmatter, `title`, `%%` comments, `%%{...}%%` directives and basic
  `@{...}` node metadata are accepted before diagram statements.
- Unknown syntax is reported as a parse miss or stored as an explicit statement,
  never silently turned into a fake node.
- `flowchart` / `graph` is the first family; new families are added here one
  slice at a time and wired into `native` through the Classic/Next engine seam.
