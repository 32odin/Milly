<p align="center">
  <img src="docs/assets/branding/milly-logo.png" alt="Milly" width="112">
</p>

<h1 align="center">Milly</h1>

<p align="center">
  Тихая локальная среда для заметок в Markdown на Windows, macOS, Linux и Android.<br>
  Обычные файлы на диске, нативный редактор на Rust и инструменты для связей между заметками.
</p>

<p align="center">
  <a href="https://github.com/32odin/Milly/releases"><b>Скачать</b></a>
  · <a href="#установка">Установка</a>
  · <a href="#разработка">Разработка</a>
  · <a href="README.md">English</a>
</p>

> [!NOTE]
> Milly — молодой, активно развивающийся проект в статусе публичной беты. Он ещё не стабилен: возможности, форматы файлов, поведение и API плагинов могут меняться между релизами. Делайте резервные копии важных хранилищ и сообщайте о проблемах в [Issues](https://github.com/32odin/Milly/issues).

Milly — открытый (AGPL-3.0-only) форк [Aquilum](https://github.com/Freaction/Aquilum) Дмитрия Чаплинского.

<p align="center">
  <img src="docs/assets/screenshots/readme/editor.png" alt="Редактор Milly" width="880">
</p>

## Ключевое

- **Редактор:** Live, Source и Reading; таблицы, задачи, callout-блоки, сноски, формулы и Mermaid.
- **Bases и Dataview:** живые таблицы, списки, Kanban, календарь, карточки, свойства и шаблоны.
- **Поиск и связи:** локальный полнотекстовый индекс, вики-ссылки, обратные ссылки, граф и оглавление.
- **Порядок и сохранность:** история версий, корзина с восстановлением, копии конфликтов Syncthing.
- **Чтение и экспорт:** EPUB/MOBI/AZW3/FB2, PDF, DOCX и HTML.
- **Расширения:** `.millypack`, необязательный MCP для ИИ, несколько окон, тёмная/светлая темы, Android.
- **Файлы:** `.md` открываются из Проводника/Finder/Android «Открыть с помощью» как отдельные заметки.

## Свойства и поиск

<p align="center">
  <img src="docs/assets/screenshots/readme/properties.png" alt="Панель свойств с тегами" width="440">
  &nbsp;
  <img src="docs/assets/screenshots/readme/search-ru.png" alt="Глобальный поиск" width="440">
</p>

## История и настройки

<p align="center">
  <img src="docs/assets/screenshots/readme/history.png" alt="История версий заметки" width="440">
  &nbsp;
  <img src="docs/assets/screenshots/readme/settings-ru.png" alt="Настройки Milly" width="440">
</p>

## Установка

Скачайте сборку для своей платформы в [Releases](https://github.com/32odin/Milly/releases):

- **Windows 10/11:** установщик x64/ARM64 или portable ZIP (данные в `data` рядом с `milly.exe`).
- **macOS 12+:** `.dmg` для Apple Silicon или Intel.
- **Linux x86_64:** `.deb`, `.rpm`, AppImage или Flatpak.
- **Android 8+:** APK для arm64.

Windows/macOS бета-сборки не подписаны ОС: в Windows выберите **Подробнее → Выполнить в любом случае**, в macOS — ПКМ по `Milly.app` → **Открыть**. Хэши — в `SHA256SUMS.txt`, автообновления подписаны minisign.

Независимые профили настроек и списков баз: `milly --profile stable` и `milly --profile beta` (данные в `<app-data>/profiles/<name>`).

## Разработка

Rust-workspace: API и ядро, редактор, editor-ui, синхронизация, плагины и нативный shell на Masonry/winit/vello_cpu. Команды — в [DEVELOPMENT.md](DEVELOPMENT.md) и [aquilum-app/README.md](aquilum-app/README.md), архитектура — в [docs](docs/).

## Обратная связь

Ошибки и предложения — в [Issues](https://github.com/32odin/Milly/issues) или [Discussions](https://github.com/32odin/Milly/discussions). Версия приложения — в **Настройки → Система → О программе**.

## Лицензия

Milly распространяется под [AGPL-3.0-only](LICENSE). См. [NOTICE](NOTICE), [AUTHORS](AUTHORS) и [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Milly основана на [Aquilum](https://github.com/Freaction/Aquilum) Дмитрия Чаплинского. Название и логотип Aquilum обозначают оригинальный проект и не передаются по лицензии изменённым версиям.
