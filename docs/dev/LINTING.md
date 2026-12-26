# Проверки кода / Code checks

## Русская версия

Выполните `npm ci` в корне репозитория. [ESLint](../../eslint.config.mjs) проверяет JavaScript и Vue. [Prettier](../../.prettierrc.mjs) задаёт форматирование. Проверки Rust выполняются локально.

Для PR и пушей в `main` [CI](../../.github/workflows/ci.yml) запускает ESLint без допуска предупреждений, проверяет форматирование, сборку интерфейса и перечень компонентов. [Gitleaks](../../.github/workflows/gitleaks.yml) ищет секреты в коммитах.

## English

Run `npm ci` at the repository root. [ESLint](../../eslint.config.mjs) checks JavaScript and Vue. [Prettier](../../.prettierrc.mjs) handles formatting. Rust checks run locally.

On pull requests and pushes to `main`, [CI](../../.github/workflows/ci.yml) runs ESLint with zero warnings allowed, checks formatting, builds the frontend and verifies the component list. [Gitleaks](../../.github/workflows/gitleaks.yml) scans commits for secrets.

## Команды / Commands

| Проверка / Check | Команда / Command |
| --- | --- |
| ESLint | `npm run lint` |
| Prettier | `npm run format:check` |
| Автоисправление / Auto-fix | `npm run lint:fix`, `npm run format` |
| Сборка / Build | `npm run build` |
| rustfmt | `cargo fmt --manifest-path src-tauri/Cargo.toml --all --check` |
| Clippy | `cargo clippy --manifest-path src-tauri/Cargo.toml --workspace --locked` |
| THIRD-PARTY.md | `npm run third-party -- --check` |
| Gitleaks | `gitleaks git --redact .` |
