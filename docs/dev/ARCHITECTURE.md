# Архитектура / Architecture

## Русская версия

- **Vue** — интерфейс в [src/](../../src/). `store.js` хранит состояние, `actions.js` вызывает команды Tauri.
- **Rust** — [ядро приложения](../../src-tauri/src/). Управляет файлами, базами SQLite, запросами к API и сборкой мода.
- **Python** — [вспомогательные программы](../../src-tauri/tools/). `unrpa` распаковывает архивы `.rpa`, `rpyc_extractor` извлекает строки из `.rpyc` и использует `unrpyc` для просмотра исходников.

Редактор сохраняет перевод в [базе проекта](STORAGE.md). При сборке RenForge записывает в `game/` [скрипт перевода и патч](TRANSLATION.md).

## English

- **Vue** — the interface lives in [src/](../../src/). `store.js` holds state and `actions.js` invokes Tauri commands.
- **Rust** — the [application core](../../src-tauri/src/) handles files, SQLite databases, API requests and mod builds.
- **Python** — two [helper programs](../../src-tauri/tools/). `unrpa` unpacks `.rpa` archives. `rpyc_extractor` extracts strings from `.rpyc` files and uses `unrpyc` for the source viewer.

The editor saves translations to the [project database](STORAGE.md). Building a mod writes the [translation script and patch](TRANSLATION.md) to `game/`.
