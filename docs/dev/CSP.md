# Политика безопасности контента / Content Security Policy

## Русская версия

Политика WebView задана в [конфигурации Tauri](../../src-tauri/tauri.conf.json). Для разработки [Vite](../../vite.config.js) передаёт `devCsp` в HTTP-заголовке.

- Галереи загружают локальные изображения и аудио через `assetProtocol`. Область доступа `["**"]` не ограничена папкой проекта.
- Скрипты загружаются из приложения. Встроенные стили разрешены. Фреймы, плагины и отправка форм запрещены.
- Сетевые подключения WebView ограничены источником приложения и IPC Tauri. В разработке также разрешён локальный WebSocket Vite на портах 1420 и 1421.
- Запросы к Ollama и API перевода выполняет Rust. CSP WebView на них не распространяется.
- [Разрешения главного окна](../../src-tauri/capabilities/default.json) задаются отдельно. В списке `shell:allow-execute` указаны `unrpa` и `rpyc_extractor`.

## English

The [Tauri configuration](../../src-tauri/tauri.conf.json) defines the WebView policy. In development, [Vite](../../vite.config.js) sends `devCsp` as an HTTP header.

- Galleries load local images and audio through `assetProtocol`. Its `["**"]` scope extends beyond the project folder.
- Scripts load from the app. Inline styles are allowed. Frames, plugins and form submissions are blocked.
- WebView connections are limited to the app origin and Tauri IPC. Development also allows local Vite WebSocket connections on ports 1420 and 1421.
- Rust handles Ollama and translation API requests outside the WebView CSP.
- [Main window permissions](../../src-tauri/capabilities/default.json) are configured separately. The `shell:allow-execute` list contains `unrpa` and `rpyc_extractor`.
