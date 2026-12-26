# Механизм перевода / Translation pipeline

## Русская версия

1. **Извлечение.** `unrpa` распаковывает архивы. [Экстрактор](../../src-tauri/tools/extractor/main.py) обходит синтаксическое дерево `.rpyc` и собирает диалоги, варианты выбора, строки интерфейса и Python.
2. **Хранение.** Rust импортирует строки в [SQLite](STORAGE.md) для выбранной языковой пары. Редактор сохраняет переводы в эту же базу.
3. **Сборка.** [Генератор](../../src-tauri/src/lib.rs) создаёт отдельные словари для диалогов и меню, а также для интерфейса. Переводы с [лишними подстановками](../../src-tauri/src/interpolation.rs) пропускаются.
4. **Выполнение.** В `game/` скрипт `renforge_translations.rpy` подставляет перевод через `say_menu_text_filter` и механизмы перевода интерфейса. Патч `00_renforge_patch.rpy` проверяет язык игры при запуске и применяет замены шрифтов.

## English

1. **Extraction.** `unrpa` unpacks archives. The [extractor](../../src-tauri/tools/extractor/main.py) walks the `.rpyc` syntax tree to collect dialogue, menu choices, UI strings and Python strings.
2. **Storage.** Rust imports strings into the selected language pair’s [SQLite database](STORAGE.md). The editor saves translations to the same database.
3. **Build.** The [generator](../../src-tauri/src/lib.rs) separates dialogue and menu text from UI strings. It skips translations with [unmatched placeholders](../../src-tauri/src/interpolation.rs).
4. **Runtime.** In `game/`, `renforge_translations.rpy` applies translations through `say_menu_text_filter` and the UI translation system. The `00_renforge_patch.rpy` patch checks the game language at startup and applies font replacements.
