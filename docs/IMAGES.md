# Image captions and automatic figure numbers

Milly keeps the Markdown source Obsidian-compatible: **the image alt text is the
caption**. Parameters (size, alignment, crop) stay in the same alt field and are
recognised by their shape, so the remaining text becomes the caption.

## Standard Markdown

```md
![Схема архитектуры](attachments/arch.png)
![Схема|300|right](attachments/arch.png)
![|300](attachments/arch.png)
```

- `![Схема](...)` → caption "Схема", auto number.
- `![Схема|300|right](...)` → caption + width + alignment.
- `![|300](...)` → no caption, only a size.
- Recognised tokens: `left`, `right`, `center`, a number (`300`), `300x200`,
  `crop=l,t,r,b`. Everything else in the alt field is caption text.

## Wiki embeds

```md
![[arch.png|300|left|Схема]]
```

The image path stays first; the same size/alignment/crop tokens are recognised;
the remaining label is the caption. Spaces around the label are trimmed, so
`![[aaa.png| подпись под картинкой]]` and `![[aaa.png|300|left| подпись]]` work
as well; the canonical writer emits the compact form without the leading space.

## Editor controls

Right-click an image block to open its context menu: **Add caption** (or
**Edit caption** when one exists) opens a small dialog with the current caption,
and **Remove caption** clears it. Save with the button or Enter, cancel with Esc
or the backdrop. Changing a caption is one undoable edit and leaves the image
embedded (the source line is not revealed). The menu actions apply to images,
not videos.

In live preview and reading view a caption is drawn **under the image frame**:
centered on the image width (wrapping there), in the editor font at 86% size
(minimum 10px), muted and italic. The automatic "Рис. N." / "Figure N." number
prefix is kept. Image alignment (`left`/`center`/`right` tokens or the image
toolbar) moves the image and its centered caption together, so the caption
stays centered under the picture in every alignment. The same layout is used
by PDF export; DOCX and HTML keep their own caption markup.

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
- `[[#fig:arch]]` becomes "Рис. N" / "Figure N" in **HTML and DOCX exports**.
- Labels are computed per rendered document; reordering images renumbers both
  captions and references.
- Duplicate labels resolve to the first figure with that label; unknown labels
  stay literal so a typo is visible.
- Images inside fenced code are never numbered or substituted, including code
  inside a blockquote.
- Captioned images inside a blockquote (`> ![Caption](a.png)`) are numbered as
  figures in the editor, Figures panel, exports and references; HTML keeps the
  surrounding `<blockquote>`.
- Inline captioned images (`Text ![Caption](a.png)`) are not numbered figures
  in the editor, panel or exports; DOCX embeds them without a figure caption.
- Wiki page embeds (`![[note]]`, `![[note|alias]]`) are page cards, not
  figures; they never take a number or appear in the figure list. Figure
  recognition is shared through `milly_content::figure_image` so the editor,
  Figures panel and exports agree.

## Figure list

HTML and DOCX append a localized figure list after the note ("Figures" /
"Список рисунков"). Each entry uses the numbered caption; in HTML a labeled
figure gets an anchor (`#fig-name`) and the list entry links to it. The list is
omitted when there are no figures.

In the app, the right panel has a **Figures** mode. It lists the open note's
figures as "N — caption"; clicking a row jumps to the image line. It refreshes
when the note text settles after typing. Clicking a `[[#fig:name]]` reference in
the editor also jumps to that figure; hovering it previews "Рис. N. Caption" /
"Figure N. Caption".

## Numbering

Numbers are **computed, never written into the note**. A captioned image gets
"Рис. N. …" / "Figure N. …" in document order. Inserting, removing or reordering
captioned images renumbers the rest automatically.

- Editor live/reading: caption is painted under the image; a reference paints as
  "Рис. N" / "Figure N" and reveals its source when selected.
- PDF: uses the same editor layout, so captions and references are included.
- DOCX: caption is a separate line after the drawing.
- HTML: standalone captioned image lines become `<figure><figcaption>`.

Only standalone captioned images are numbered; inline images inside a paragraph
keep their inline behaviour.

## Limitations / next

- Editor live/reading and PDF now paint `[[#fig:arch]]` as "Рис. N" / "Figure N";
  selecting the reference reveals the raw source, like other inline markup.
- Numbering is per rendered document; HTML/DOCX also append a figure list.
- Captions inside table cells and callouts may not be numbered.

Labels and references use the same source syntax as captions, so reordering still
renumbers automatically.
