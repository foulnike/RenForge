# Хранение данных / Storage

## Русская версия

Пути проекта указаны от корня игры.

| Путь | Содержимое |
| --- | --- |
| `.renforge/<source>-<target>.db` | База перевода для языковой пары |
| `.renforge/active`, `.renforge/built` | Пара, открытая в редакторе, и пара, для которой собран мод |
| `renforge.db` | База старого проекта при отсутствии `active` |
| `game/renforge_translations.rpy`, `game/00_renforge_patch.rpy` | Собранный перевод и патч |
| `%APPDATA%\com.foulnike.renforge\tm.db` | Общая память переводов |

WebView хранит настройки, глоссарий, заметки и контекст игры в `localStorage`. Данные проекта привязаны к его пути. Копирование папки игры их не переносит. Ключи API хранятся в Диспетчере учётных данных Windows.

## English

Project paths are relative to the game root.

| Path | Contents |
| --- | --- |
| `.renforge/<source>-<target>.db` | Translation database for one language pair |
| `.renforge/active`, `.renforge/built` | Language pair open in the editor and pair used for the current mod |
| `renforge.db` | Legacy database used when `active` is absent |
| `game/renforge_translations.rpy`, `game/00_renforge_patch.rpy` | Generated translation and patch |
| `%APPDATA%\com.foulnike.renforge\tm.db` | Shared translation memory |

WebView stores settings, the glossary, notes and game context in `localStorage`. Project entries are keyed by path. Copying the game folder does not transfer them. Windows Credential Manager stores API keys.
