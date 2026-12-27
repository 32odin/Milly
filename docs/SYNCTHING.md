# Syncthing conflicts

Milly recognises Syncthing conflict copies created when two devices edit the
same file while offline or concurrently:

```
Note.sync-conflict-20261227-123456-ABCDEFG.md
```

The original note stays `Note.md`; the copy keeps the original extension.

## What Milly shows

- **File tree:** conflict copies get a warning triangle on the row and a
  `Syncthing conflict copy` accessibility description.
- **Notice:** existing conflict copies found on vault load/rescan and new ones
  arriving through the vault watcher raise a queued notice
  (`Syncthing conflict: Note.md`) with an **Open** action that opens the copy
  in a tab. Each path is announced once until it disappears and reappears.
- **Note banner:** opening a conflict copy shows a warning banner explaining
  that it is a Syncthing conflict copy of the original. Actions:
  - **Open original** — opens the original note in a new tab next to the copy
    for comparison; the copy tab stays open.
  - **Make main** — puts the copy's content into the original note and moves
    the copy to the vault trash. The original hash is checked before writing;
    if the write fails the copy is restored from trash and an error is shown.
    When the original is missing, the copy is simply renamed to the original
    name. The whole resolution is one undo step.
  - **Delete copy** — moves the conflict copy to the vault trash and switches
    to the original note if it exists. Also undoable.

Both resolution actions raise an undo notice ("Conflict copy moved to trash" /
"Main version updated") bound to the file journal version, so Undo restores
the original content and the conflict copy together and stale notices cannot
revert an unrelated change. `Ctrl/Cmd+Z` outside the editor and the file
context menu undo clear the notice as well.

## Notes

- Conflict copies are ordinary Markdown files and can still be edited before
  resolving. Saving one does not overwrite the original; resolving with
  **Make main** commits the copy's saved content.
- Only the standard Syncthing conflict-copy name is recognised
  (`<name>.sync-conflict-YYYYMMDD-HHMMSS-<device>.<ext>`); malformed or
  unrelated names stay ordinary notes.
