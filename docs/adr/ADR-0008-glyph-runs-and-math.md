# ADR-0008: Neutral glyph runs and the Math plugin

**Статус:** Принято
**Дата:** 13 декабря 2026
**Автор:** Пользователь + агент

## Контекст

Mermaid отдаёт текст строками (спаны), а RaTeX — позиционированные глифы:
шрифт, размер и координаты каждого знака. Строкой это не выразить без потери
качества, поэтому для Math в API вводится нейтральный glyph run.

## Решение

1. `SceneItem::Glyphs(GlyphRun)`:
   - `GlyphFont { data: Arc<[u8]>, index: u32 }` — байты шрифта без
     зависимости от peniko/skrifa;
   - `Glyph { id: u32, x: f32, y: f32 }`;
   - `GlyphRun { font, size, glyphs, color: Option<Color> }`; `None` — цвет
     текста темы.
2. Нативные адаптеры рисуют run через `Painter::glyphs` (plugin view) и
   `Item::Glyphs` (блоки). Позиции прогоняются через трансформации сцены,
   размер — через общий fit-масштаб; границы для раскладки оцениваются по
   глифам.
3. Новый плагин `plugins/math`:
   - зависит от `ratex-parser`/`ratex-layout`/`ratex-types`/`ratex-font`/
     `ratex-katex-fonts` и `skrifa`;
   - парсит и раскладывает формулу, затем переводит `DisplayItem`:
     `GlyphPath` → `GlyphRun` (кегль `em * scale`, цвет из RaTeX; соседние
     глифы одного шрифта/кегля/цвета сливаются в один run),
     `Line`/`Rect` → `SceneItem::Rect`, `Path` → `SceneItem::Path`
     (заливка либо обводка `0.0375 em`);
   - узоры шрифтов KaTeX кешируются по `FontId`; глиф ищется через
     `skrifa::charmap`.
4. Editor считает язык для `Lang::Math` равным `math`, поэтому `$$...$$`
   попадает в тот же `RendererRegistrar`, что и ограды.

## Границы v0

- Пунктир RaTeX (`dashed`) рисуется сплошной линией: в `api::Stroke` пока нет
  `dash array`.
- Если глифа нет в шрифте KaTeX, он пропускается: у плагина нет доступа к
  упакованным шрифтам native (фолбэк на Inter/DejaVu появится вместе с
  публичным списком шрифтов в API).
- Цвет чёрного текста RaTeX означает «цвет темы» (`color: None`), как и в
  нативном рендерере.

## Последствия

- Math больше не требует изменений editor: встроенный нативный путь остаётся
  запасным, пока его не удалят.
- Mermaid и Math теперь оба проверяют `RendererRegistrar` на трёх формах
  плагинов (команда, модальная сцена, блочный рендерер) — API v0 выдержал
  проверку перед W4.
- `API_VERSION` по-прежнему `0`: внешних плагинов нет.

## Связанные документы

- [ADR-0007](ADR-0007-text-spans-and-mermaid.md) — спаны, measure_text, Mermaid.
- [ADR-0006](ADR-0006-plugin-block-renderers.md) — блочные рендереры.
