# Решение проблем / Troubleshooting

## Русская версия

| Проблема | Что проверить |
| --- | --- |
| Нет доступа на запись | Скопируйте игру в пользовательскую папку и откройте каталог с файлом `.exe`. |
| Строки нет в редакторе | Выберите «Открыть исходник…» → «По тексту». Найдите фразу, выделите текст в кавычках, нажмите «Добавить» и сохраните файл. |
| В игре остался оригинал | Проверьте языковую пару, сохраните перевод, пересоберите мод и перезапустите игру. |
| Вместо букв квадраты | В разделе «Шрифты» выберите шрифт с поддержкой языка перевода и пересоберите мод. |

Для диагностики включите проверку покрытия, соберите мод, пройдите нужную сцену и обновите отчёт. «Кандидаты» отсутствуют в базе. «Сбои доставки» имеют сохранённый перевод. Перед публикацией отключите диагностику и пересоберите мод.

## English

| Problem | What to check |
| --- | --- |
| Write access denied | Copy the game to a user-writable folder and open the directory containing the `.exe`. |
| Missing line in the editor | Choose **Open source… → Source text**. Find the phrase, select the quoted text, click **Add** and save the file. |
| Original text still appears | Check the language pair, save the translation, rebuild the mod and restart the game. |
| Squares instead of letters | In **Fonts**, choose a font that supports the target language and rebuild the mod. |

To diagnose missing translations, enable coverage diagnostics, build the mod, play through the scene and refresh the report. **Candidates** are missing from the database. **Delivery gaps** have saved translations. Disable diagnostics and rebuild before distribution.
