# Milly

Нативное приложение: Rust, Masonry, winit и vello_cpu, без WebView. Окно и платформенная интеграция — `native/`; ядро (файлы, поиск, история, MCP) — `core/`; чистые крейты (`milly-api`, `milly-kernel`, `milly-editor`, `milly-reader`, `milly-plugin-system` и другие) — соседние каталоги workspace.

## Разработка

```powershell
native\run.bat
```

Собирает release и запускает окно. Если окно уже открыто, оно закрывается штатно, с сохранением, и запускается новая сборка.

Пересборка на лету при правке кода: `native\scripts\watch.ps1`.

## Проверка

```powershell
cargo test --workspace --locked
cargo test -p aquilum-health
```

Быстрые команды и точечные фильтры описаны в корневом `justfile` и `docs/TESTING.md`.

## Релиз

Пакеты собирает workflow `Release` в публичном репозитории (запуск руками). Сборка с фичей `installed` (автообновление, автозапуск), упаковка:
- [cargo-packager](https://github.com/crabnebula-dev/cargo-packager) по `[package.metadata.packager]` в `native/Cargo.toml`: установщик NSIS, `.app` и DMG, AppImage;
- [nfpm](https://nfpm.goreleaser.com) по `native/packaging/nfpm.yaml`: `.deb` и `.rpm` с явным списком зависимостей.

Milly использует собственный канал обновлений `github.com/32odin/Milly` и собственный ключ minisign; пакеты deb/rpm называются `milly`, артефакты — `Milly_*`. Перед выгрузкой workflow проверяет подписи и запускает установку/обновление/удаление на чистой машине. Данные прежнего Aquilum (`com.dmitriy.aquilum-app`) переносятся в `dev.milly.app` при первом запуске, если новый каталог пуст.

Локально установщик Windows без подписи:

```powershell
cargo install cargo-packager --version 0.11.8 --locked
cargo build --release -p aquilum-native --features installed
copy ..\.artifacts\cargo-native\release\aquilum-native.exe ..\.artifacts\cargo-native\release\milly.exe
cargo packager -p aquilum-native --release --formats nsis --out-dir ..\.artifacts\packages
```

Версия приложения указана в `core/Cargo.toml`, `native/Cargo.toml`, `android/Cargo.toml` и `package.json` (одинаковая во всех).

Кэш сборки: `../.artifacts/cargo-native/`.

Прежняя версия на Tauri лежит в `../tauri-version/` и нужна только для сверки возможностей.
