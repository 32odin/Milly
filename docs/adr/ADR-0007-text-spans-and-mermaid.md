# ADR-0007: Text spans, host text measurement and the Mermaid plugin

**Статус:** Принято (изменено [ADR-0074](ADR-0074-native-mermaid-without-plugin.md): Mermaid рисуется нативным рендерером, встроенный Rust-плагин удалён)
**Дата:** 13 декабря 2026
**Автор:** Пользователь + агент

## Контекст

Для Mermaid плагину нужен не только `Scene`, но и способ измерить текст без
доступа к шрифтам, а также текст, собранный из нескольких стилизованных
участков (SVG `<tspan>`). Кроме того, движок в `native/vendor` умеет только
разбирать Mermaid; SVG-рендер есть в upstream `mermaid-rs-renderer`.

## Решение

1. `SceneItem::Text` теперь хранит `spans: Vec<TextSpan>` плюс базовый
   `brush`. `TextSpan { text, brush: Option<Brush> }`; `TextSpan::brushed`
   задаёт цвет участка. Отрисовщики ведут курсор по ширине каждого спана.
2. `TextMeasure` в `api`: `measure_text(text, size, max_width) -> TextMetrics`.
   `Approximate` — нейтральная оценка (0.6 em на символ, 1.3 em строка);
   `Host::measure_text` по умолчанию использует её.
3. `RenderRequest` получает `measure: &dyn TextMeasure`, поэтому блочные
   рендереры меряют текст без собственных шрифтов.
4. `kernel` хранит `Arc<dyn TextMeasure>`: `KernelHost::set_text_measure`
   обновляет и хост, и `RendererRegistry`; запросы строятся с текущим
   измерителем.
5. `native` устанавливает `text_measure::Native` — Parley с упакованными
   шрифтами (контексты в thread-local, потому что `TextMeasure: Send + Sync`,
   а контексты Parley — нет).
6. Новый плагин `plugins/mermaid`:
   - зависит от `milly-api` и crates.io `mermaid-rs-renderer 0.3.1`
     (`default-features = false`), который отдаёт SVG;
   - `svg.rs` — адаптер SVG → `Scene`: группы/трансформации (translate, scale,
     rotate, matrix), rect, path (M/L/H/V/C/Q/Z, абсолютные и относительные),
     line, polyline/polygon, circle/ellipse, image; `<text>`/`<tspan>` →
     спаны с учётом `text-anchor`, `font-size`, `dy`, inline-style, сущностей;
   - регистрирует язык `mermaid` через `RendererRegistrar`; native-рендерер
     Mermaid остаётся запасным путём, пока его не удалят.

## Границы v0

- Маркеры (наконечники стрелок), градиенты, CSS-классы из `<style>` и
  `clip-path` не разбираются: рёбра рисуются без стрелок, стили берутся из
  атрибутов, а не из классов.
- `Path` не поддерживает дуги `A` и сглаженные `S/T`: такие пути пропускаются
  целиком.
- Адаптер терпим к неизвестным тегам, но не является общим SVG-парсером.
- Плагин Mermaid — UI-плагин: он зависит от движка, что разрешено ROADMAP §8.
  Шаблон `hello` остаётся api-only.

## Последствия

- Mermaid больше не требует правок editor: следующий срез переносит Math на
  тот же контракт и добавляет нейтральный `GlyphRun` (RaTeX отдаёт глифы, а не
  строки).
- `measure_text` доступен и командам плагинов, и блочным рендерерам.
- `API_VERSION` остаётся `0`: внешних плагинов ещё нет.

## Связанные документы

- [ADR-0005](ADR-0005-scene-rendering.md) — Scene-адаптер и plugin view.
- [ADR-0006](ADR-0006-plugin-block-renderers.md) — блочные рендереры.
