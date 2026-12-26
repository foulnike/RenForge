import { execFileSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const root = fileURLToPath(new URL('../', import.meta.url))
process.chdir(root)
const output = 'docs/THIRD-PARTY.md'
const read = (path) => readFileSync(path, 'utf8').replaceAll('\r\n', '\n')
const npm = new Map(),
  rust = new Map()
function add(packages, name, version, license) {
  if (!name || !version || !license)
    throw new Error(`Incomplete package metadata: ${name} ${version}`)
  packages.set(`${name}@${version}`, { name, version, license })
}
for (const [path, pkg] of Object.entries(JSON.parse(read('package-lock.json')).packages)) {
  if (!path || pkg.dev || pkg.devOptional) continue
  add(npm, pkg.name ?? path.split('node_modules/').at(-1), pkg.version, pkg.license)
}
const tree = execFileSync(
  'cargo',
  [
    'tree',
    '--manifest-path',
    'src-tauri/Cargo.toml',
    '--locked',
    '--package',
    'renforge',
    '--target',
    'x86_64-pc-windows-msvc',
    '--edges',
    'normal',
    '--prefix',
    'none',
    '--format',
    '{p}|{l}',
    '--color',
    'never',
  ],
  { encoding: 'utf8' },
)
for (const line of tree.trim().split(/\r?\n/).slice(1)) {
  const [pkg, license] = line.replace(/ \(\*\)$/, '').split('|')
  const [name, version] = pkg.split(' ')
  add(rust, name, version.slice(1), license)
}
const unrpa = read('src-tauri/tools/unrpa/meta.py').match(/^version = "([^"]+)"/m)[1]
const native = [...rust.keys()].sort().map((key) => rust.get(key))
const mpl = native.filter((p) => p.license.includes('MPL-2.0'))
const lines = [
  `# Сторонние компоненты

<!-- Файл создаётся командой npm run third-party. Изменения вносите в scripts/third-party.mjs. -->

RenForge распространяется под [GNU GPL v3.0](../LICENSE). Сторонние компоненты сохраняют свои лицензии.

## Что входит в выпуски

| Платформа | Форматы | Интерфейс (npm) | Нативная часть (Rust) | Вспомогательные программы |
| --- | --- | ---: | ---: | --- |
| Windows x64 | MSI, NSIS, Portable ZIP | ${npm.size} | ${rust.size} | \`unrpa.exe\`, \`rpyc_extractor.exe\` |

Установщики и портативный архив содержат одну и ту же программу. В установщики также входит
[автономный установщик Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).
Портативная версия использует WebView2 из системы.

Перечень относится к коду в этой ветке. Для конкретного выпуска откройте файл в соответствующем теге.
Числа в таблице показывают количество уникальных пар «пакет и версия» в деревьях зависимостей.

- **Интерфейс** — зависимости из [package-lock.json](../package-lock.json) без пакетов, нужных только для разработки. Сборщик может исключить неиспользуемый код, например компилятор шаблонов Vue.
- **Нативная часть** — обычные зависимости приложения из [Cargo.lock](../src-tauri/Cargo.lock) для Windows x64, включая процедурные макросы. Тестовые и сборочные зависимости, а также отдельный CLI исключены.

## Другие компоненты

| Компонент | Назначение | Лицензия или условия |
| --- | --- | --- |
| [unrpa ${unrpa}](https://github.com/Lattyware/unrpa) | [Распаковка архивов .rpa](../src-tauri/tools/unrpa) | [GPL-3.0](../src-tauri/licenses/GPL-3.0.txt) |
| [unrpyc](https://github.com/CensoredUsername/unrpyc) | [Декомпиляция .rpyc](../src-tauri/tools/unrpyc) для просмотра исходников в \`rpyc_extractor.exe\` | [MIT и уведомление BSD-3-Clause для codegen.py](../src-tauri/licenses/unrpyc.LICENSE.txt) |
| CPython 3.14 | Интерпретатор внутри обеих вспомогательных программ | [Лицензия PSF и сопутствующие уведомления](https://docs.python.org/3.14/license.html) |
| PyInstaller | Загрузчик вспомогательных программ | [GPL с исключением для собранных приложений](https://pyinstaller.org/en/stable/license.html) |
| SQLite | Встроенная база данных через \`rusqlite\` | [Общественное достояние](https://sqlite.org/copyright.html) |

Исходный код [экстрактора RenForge](../src-tauri/tools/extractor) хранится вместе с проектом.
[Уведомления об авторах и лицензиях unrpa и unrpyc](../src-tauri/licenses/THIRD_PARTY_NOTICES.txt)
также доступны в приложении через «О программе» → «Открыть папку лицензий».

## MPL-2.0

Исходники пакетов под MPL-2.0 доступны для каждой используемой версии.

| Пакет | Версия | Исходники |
| --- | --- | --- |`,
]
for (const { name, version } of mpl) {
  lines.push(`| ${name} | ${version} | [crates.io](https://crates.io/crates/${name}/${version}) |`)
}
lines.push(
  '',
  '## Состав',
  '',
  'Обновить список npm и Rust можно командой `npm run third-party`, проверить без записи — `npm run third-party -- --check`.',
  'Сведения о вспомогательных программах и установщиках сверяются вручную.',
)
for (const [title, packages] of [
  ['Интерфейс', npm],
  ['Нативная часть', rust],
]) {
  lines.push('', `### ${title} — ${packages.size}`)
  const groups = new Map()
  for (const key of [...packages.keys()].sort()) {
    const { name, version, license } = packages.get(key)
    if (!groups.has(license)) groups.set(license, [])
    groups.get(license).push(`| ${name} | ${version} |`)
  }
  for (const license of [...groups.keys()].sort()) {
    const rows = groups.get(license)
    lines.push(
      '',
      `#### ${license} (${rows.length})`,
      '',
      '| Пакет | Версия |',
      '| --- | --- |',
      ...rows,
    )
  }
}
const document = lines.join('\n') + '\n'
if (process.argv.includes('--check')) {
  if (read(output) !== document) {
    console.error(`${output} устарел. Выполните npm run third-party.`)
    process.exitCode = 1
  }
} else {
  writeFileSync(output, document)
}
