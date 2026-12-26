# Выпуски / Releases

## Русская версия

1. Обновите версию в npm, обоих пакетах Cargo, lock-файлах, `tauri.conf.json`, `Header.vue`, `AboutModal.vue`, `extractor/version_info.txt` и обоих README.
2. Добавьте непустой раздел `## [X.Y.Z]` в `CHANGELOG.md` и `CHANGELOG.en.md`.
3. Отправьте изменения в `main`. После проверок отправьте тег `vX.Y.Z` на проверенный коммит.

[Release](../../.github/workflows/release.yml) сверяет тег с `tauri.conf.json` и проверяет оба журнала. GitHub Releases публикует установщики Windows, подписи обновлений, `latest.json` и Portable ZIP. Описание содержит русский список изменений и ссылку на английский.

## English

1. Update the version in npm, both Cargo packages, lockfiles, `tauri.conf.json`, `Header.vue`, `AboutModal.vue`, `extractor/version_info.txt` and both READMEs.
2. Add a nonempty `## [X.Y.Z]` section to `CHANGELOG.md` and `CHANGELOG.en.md`.
3. Push the changes to `main`. Once checks pass, tag the tested commit `vX.Y.Z` and push the tag.

The [Release workflow](../../.github/workflows/release.yml) checks the tag against `tauri.conf.json` and validates both changelogs. It publishes Windows installers, update signatures, `latest.json` and a portable ZIP on GitHub Releases. Release notes include the Russian changelog entry and a link to the English version.
