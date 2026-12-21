# Vim mode

E5 adds an optional, disabled-by-default built-in plugin `milly.vim`: modal
Vim-style editing over the normal Milly editor model. Enable it in
**Settings -> Plugins -> Built-in -> Vim mode**. Live preview, Markdown source
mode and reading mode keep working; single-line fields and table cells keep
their regular input behavior.

## Keys

- **Normal mode**: `h j k l`, `w b e W B E`, `0 ^ $`, `gg G`, `f/F/t/T` with
  `;`/`,`, `%`, `{ }`, `+`/`-`, arrows and Home/End.
- **Operators**: `d`, `c`, `y` with motions, doubled lines (`dd`, `cc`, `yy`)
  and text objects `iw`/`aw`, `iW`/`aW`, `i"`/`a"`, `i'`/`a'`,
  ``i` ``/``a` ``, `i(`/`a(`, `i[`/`a[`, `i{`/`a{`, `ip`/`ap`.
- **Edits**: `x`, `X`, `s`, `S`, `D`, `C`, `r`, `~`, `J`, `p`, `P`, `u`,
  `Ctrl+R`, and `.` to repeat the last change.
- **Insert mode**: `i`, `a`, `I`, `A`, `o`, `O`, `Esc`, Enter, Tab (honors
  `expandtab`/`tabstop`), Backspace, Delete and arrow navigation.
- **Visual**: `v`, `V`, `o`, `d`/`x`, `c`/`s`, `y`, `p`, `>`/`<`.
- **Registers and macros**: `"` registers (`"a`, uppercase append), `q{reg}`
  to record and `@{reg}` / `@@` to replay.
- **Search**: `/pattern`, `?pattern`, `n`, `N` (literal, case-insensitive by
  default; wrap-around).
- **Ex commands**: `:w`, `:q`, `:wq`, `:q!` and `:set` with the options below.

## `.milly/vimrc`

The file is read from the vault when a note is rendered. Only a small safe
subset is interpreted:

```vim
" tab width and indentation
set tabstop=4 shiftwidth=4 expandtab
set ignorecase
set noignorecase

" normal and insert mappings (single or multi-key, <Esc>/<CR>/<Tab>/<BS>)
nnoremap jk <Esc>
inoremap jk <Esc>
```

Unknown options and commands are ignored. `:set` can change the same options
for the current editor session. The file never executes shell commands or
Lua; mappings expand only into key presses handled by the modal engine.

## Boundaries

- The pure state machine and `.milly/vimrc` parser live in
  `aquilum-app/editor/src/vim.rs` (`milly-editor::vim`) and are tested without
  widgets.
- `native/src/ui/editor/widget/vim.rs` is the thin adapter over
  `TextEditor`'s document/history; edits remain undoable and flow through the
  normal dirty/save path.
- The built-in plugin is listed in the plugin hub, disabled by default like
  Speech (`DEFAULT_OFF`), and exposes `vim.help` when enabled.
- Tests: `cargo test -p milly-editor --lib vim`,
  `cargo test -p aquilum-native --lib vim_mode_is_opt_in`.
