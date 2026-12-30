# Участие в разработке RenForge

Вопросы и идеи — в [Discussions](https://github.com/foulnike/RenForge/discussions), ошибки — в [Issues](https://github.com/foulnike/RenForge/issues/new/choose). Об уязвимостях [сообщайте приватно](../SECURITY.md#политика-безопасности).

1. Создайте ветку от `main`. Установите [инструменты сборки](../README.ru.md#сборка-из-исходников) и выполните `npm ci`, затем `npm run tauri dev`.
2. Выполните [проверки кода](dev/LINTING.md#русская-версия) и подходящие тесты из списка ниже. Изменения в работе с играми проверяйте на копии.
3. Откройте PR в `main`. Опишите результат проверки. Не публикуйте ключи API, файлы игр или закрытые переводы.

Соблюдайте [правила поведения](CODE_OF_CONDUCT.md).

# Contributing to RenForge

Use [Discussions](https://github.com/foulnike/RenForge/discussions) for questions and ideas, and [Issues](https://github.com/foulnike/RenForge/issues/new/choose) for bugs. [Report vulnerabilities privately](../SECURITY.md#report-a-vulnerability).

1. Branch from `main`. Install the [build tools](../README.md#building-from-source), then run `npm ci` and `npm run tauri dev`.
2. Run the [code checks](dev/LINTING.md#english) and relevant tests below. Test game-related changes on a copy of the game.
3. Open a PR against `main`. Describe the test results. Keep API keys, game files and private translations out of the PR.

Follow the [Code of Conduct](CODE_OF_CONDUCT.md#renforge-code-of-conduct).

## Тесты / Tests

| Компонент / Component | Команда / Command |
| --- | --- |
| JavaScript | `node --test tests/*.test.js` |
| Rust | `cargo test --manifest-path src-tauri/Cargo.toml --workspace --locked` |
| Python | `python tests/test_coverage_logger.py` |
