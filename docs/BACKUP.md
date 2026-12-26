# Резервное копирование / Backups

## Русская версия

1. Сохраните изменения. Закройте игру и RenForge.
2. Скопируйте папку игры целиком, включая `.renforge/`, папку `game/` с заменёнными ресурсами и `renforge.db`, если он есть.
3. Отдельно скопируйте общую память переводов `%APPDATA%\com.foulnike.renforge\tm.db`. Сохраните глоссарий и контекст игры отдельно. Они привязаны к пути проекта в [хранилище WebView](dev/STORAGE.md).

**Восстановление.** Откройте копию в RenForge и выберите нужную языковую пару. Для переноса на новую версию игры сначала извлеките в ней текст, затем выберите «Обновление» и укажите папку старой версии.

## English

1. Save your changes. Close the game and RenForge.
2. Copy the entire game folder, including `.renforge/`, the `game/` folder with replacement assets and `renforge.db` if present.
3. Separately copy the shared translation memory at `%APPDATA%\com.foulnike.renforge\tm.db`. Save the glossary and game context separately. [WebView storage](dev/STORAGE.md) associates them with the project path.

**Restore.** Open the copy in RenForge and select the language pair. To migrate to a newer game version, extract its text first, then select **Update** and choose the old game folder.
