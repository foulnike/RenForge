# Конфиденциальность / Privacy

## Русская версия

**Хранение.** RenForge хранит проекты, память переводов и настройки на устройстве. В Windows программа сохраняет ключи API в Диспетчере учётных данных. Удаление проекта не удаляет память переводов и ключи.

**ИИ.** При переводе через API или Ollama RenForge отправляет выбранному серверу текст и промт. В промт могут входить глоссарий и контекст игры. При переводе и проверке возможностей модели программа может передавать ключ API для авторизации. При копировании промт попадает в буфер обмена.

**Обновления.** При запуске и по запросу RenForge обращается к GitHub для проверки обновлений. Данные проектов в запрос не входят.

## English

**Storage.** RenForge stores projects, translation memory and settings on your device. On Windows, it saves API keys in Credential Manager. Deleting a project does not delete translation memory or API keys.

**AI.** When translating via an API or Ollama, RenForge sends the text and prompt to the selected server, including any glossary and game context you added. It may send the API key to authenticate translation and model capability requests. Copying a prompt places it on the clipboard.

**Updates.** RenForge contacts GitHub at startup and on request to check for updates. These requests contain no project data.

---

[foulnike@protonmail.com](mailto:foulnike@protonmail.com)
