# Зависимости / Dependencies

## Русская версия

Версии пакетов интерфейса зафиксированы в [package-lock.json](../../package-lock.json), приложения и CLI — в [Cargo.lock](../../src-tauri/Cargo.lock).

[Dependabot](../../.github/dependabot.yml) проверяет npm, Cargo и GitHub Actions по понедельникам. Минорные и патч-обновления группируются по экосистеме.

После обновления зависимостей выполните `npm run third-party` и проверьте изменения в [THIRD-PARTY.md](../THIRD-PARTY.md). Сведения о вспомогательных программах и установщиках обновляйте вручную.

## English

[package-lock.json](../../package-lock.json) pins frontend packages. [Cargo.lock](../../src-tauri/Cargo.lock) pins dependencies for the app and CLI.

[Dependabot](../../.github/dependabot.yml) checks npm, Cargo and GitHub Actions on Mondays. It groups minor and patch updates by ecosystem.

After updating dependencies, run `npm run third-party` and review the changes to [THIRD-PARTY.md](../THIRD-PARTY.md). Update helper program and installer details manually.
