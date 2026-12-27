# Image captions, sizes and alignment

Milly keeps the Markdown source Obsidian-compatible: **the image alt text is the
caption**. Parameters (size, alignment, crop) stay in the same alt field and are
recognised by their shape, so the remaining text becomes the caption.

## Insertion default

Inserting an image, dropping it or pasting a screenshot writes the Obsidian wiki
embed:

```md
![[image.png]]
![[photo.png|640]]
```

The explicit width is added only when the image is wider than the editor column;
an image that already fits stays the plain `![[image.png]]` form.

## Wiki embeds

The image path stays first; size/alignment/crop tokens and the caption can be
written in either order:

```md
![[image.jpg|This is a caption]]
![[image.jpg|This is a caption|150]]
![[image.jpg|This is a caption|center]]
![[image.jpg|This is a caption|left]]
![[image.jpg|This is a caption|right|150]]
![[arch.png|300|left|Схема]]
```

Spaces around the label are trimmed, so `![[aaa.png| подпись]]` and
`![[aaa.png|300|left| подпись]]` work as well; the writer emits the compact form
without the leading space. The first form with a numeric token is also the
standard Obsidian size syntax.

## Standard Markdown

```md
![This is a caption](image.jpg)
![This is a caption|150](image.jpg)
![Схема|300|right](attachments/arch.png)
![|300](attachments/arch.png)
```

- `![Схема](...)` → caption "Схема".
- `![Схема|300|right](...)` → caption + width + alignment.
- `![|300](...)` → no caption, only a size.
- Recognised tokens: `left`, `right`, `center`, a number (`300`), `300x200`,
  `crop=l,t,r,b`. Everything else in the alt field is caption text.

## Editor controls

Right-click an image block to open its context menu: **Add caption** (or
**Edit caption** when one exists) opens a small dialog with the current caption,
and **Remove caption** clears it. Save with the button or Enter, cancel with Esc
or the backdrop. Changing a caption is one undoable edit and leaves the image
embedded (the source line is not revealed). The menu actions apply to images,
not videos.

In live preview and reading view a caption is drawn **under the image frame**:
centered on the image width (wrapping there), in the editor font at 86% size
(minimum 10px), muted and italic. Captions are shown **without automatic figure
numbers**. Image alignment (`left`/`center`/`right` tokens or the image toolbar)
moves the image and its centered caption together, so the caption stays centered
under the picture in every alignment. The same layout is used by PDF export;
DOCX and HTML keep their own caption markup.

## HTML images

`<img alt="Схема" src="arch.png" width="300">` uses `alt` as the caption.

## Labels and cross-references

Add a `{#fig:name}` token to the caption. It is metadata: it never appears in the
caption and is stripped before the editor or exporters see the text.

```md
![Схема архитектуры {#fig:arch}](attachments/arch.png)

Как видно из [[#fig:arch]], …
```

- The label lives in the caption field, so size/alignment/crop tokens keep
  working: `![Схема {#fig:arch}|300|right](arch.png)`.
- `[[#fig:arch]]` displays the figure's plain caption in the editor and in
  **HTML and DOCX exports** — there is no automatic figure number.
- Labels resolve to the first figure with that label; unknown labels stay
  literal so a typo is visible.
- Images inside fenced code are never substituted, including code inside a
  blockquote.
- Captioned images inside a blockquote (`> ![Caption](a.png)`) work in the
  editor, Figures panel and exports; HTML keeps the surrounding
  `<blockquote>`.
- Inline captioned images (`Text ![Caption](a.png)`) keep their inline
  behaviour; DOCX embeds them without a figure caption.
- Wiki page embeds (`![[note]]`, `![[note|alias]]`) are page cards, not
  figures; they never appear in the Figures panel. Figure recognition is shared
  through `milly_content::figure_image` so the editor, Figures panel and exports
  agree.

## Figures panel

In the app, the right panel can show a **Figures** mode (off by default; enable
it in Settings -> Interface -> Right panel tabs). It lists captioned images of
the open note by caption, without numbers; clicking a row jumps to the image
line. It refreshes when the note text settles after typing. Clicking a
`[[#fig:name]]` reference in the editor also jumps to that figure; hovering it
previews the plain caption.

## Exports

- Editor live/reading: caption is painted under the image; a reference paints
  as the plain caption and reveals its source when selected.
- PDF: uses the same editor layout, so captions and references are included.
- DOCX: caption is a separate line after the drawing; no numbered caption and
  no appended figure list.
- HTML: standalone captioned image lines become `<figure><figcaption>` with the
  plain caption; labeled figures keep an `id="fig-name"` anchor, and no numbered
  figure list is appended.

Automatic figure numbering has been removed end to end: there are no
"Рис. N." / "Figure N." prefixes in captions, panels, exports or references.

## Limitations / next

- Editor live/reading and PDF paint `[[#fig:arch]]` as the plain caption;
  selecting the reference reveals the raw source, like other inline markup.
- Captions inside table cells and callouts may not render under an image frame.
