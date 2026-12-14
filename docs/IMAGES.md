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
the remaining label is the caption.

## HTML images

`<img alt="Схема" src="arch.png" width="300">` uses `alt` as the caption.

## Numbering

Numbers are **computed, never written into the note**. A captioned image gets
"Рис. N. …" / "Figure N. …" in document order. Inserting, removing or reordering
captioned images renumbers the rest automatically.

- Editor live/reading: caption is painted under the image.
- PDF: uses the same editor layout, so the number is included.
- DOCX: caption is a separate line after the drawing.
- HTML: standalone captioned image lines become `<figure><figcaption>`.

Only standalone captioned images are numbered; inline images inside a paragraph
keep their inline behaviour.

## Limitations / next

- No explicit labels yet (`{#fig:arch}`) and no cross-reference syntax
  (`[[#fig:arch]]` → "Рис. 3").
- Numbering is per rendered document; there is no figure list/TOC yet.
- Captions inside table cells and callouts may not be numbered.

Labels and references are the next step: keep the caption syntax above and add
an invisible/optional label, so reordering still renumbers automatically.
