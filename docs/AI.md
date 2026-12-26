# ИИ-перевод / AI translation

## Русская версия

Откройте файл в редакторе и выберите «Ассистент». При необходимости заранее сохраните глоссарий и контекст игры. Они входят в промпт во всех трёх режимах.

- **Ollama.** Запустите сервер. Укажите адрес без `/api` (обычно `http://localhost:11434`) и имя модели из `ollama list`.
- **Облачный API.** Укажите базовый URL OpenAI-совместимого сервиса, идентификатор модели и ключ, если он нужен. Нажмите «Проверить настройки модели». Если параметры неизвестны, используются настройки провайдера.
- **Ручной режим.** Скопируйте промпт в чат и вставьте ответ в Ассистент. Сохраните нумерацию строк.

Проверьте теги и переменные, сохраните файл. При пропусках уменьшите число строк за запрос.

## English

Open a file in the editor and select **AI Assistant**. Save the glossary and game context first if needed. All three modes include them in the prompt.

- **Ollama.** Start the server. Enter its URL without `/api` (usually `http://localhost:11434`) and a model name from `ollama list`.
- **Cloud API.** Enter the OpenAI-compatible service’s base URL, model ID and API key if required. Check the model settings. If capabilities are unknown, provider defaults apply.
- **Manual.** Copy the prompt into a chat and paste the response into the Assistant. Keep the line numbers.

Check tags and variables, then save the file. If lines are missing, reduce the batch size.
