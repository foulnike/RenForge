import { computed, isReactive } from 'vue'
import { extractInterpolations, unmatchedInterpolations } from './interpolation.js'

// Единый реестр диагностик строки перевода + автофиксы (по образцу линтера/code actions).
// Цель: одно место для всех проверок (ошибки/предупреждения) и их починок. Добавить новую
// проверку = дописать объект-правило. Результат diagnose() мемоизируется по содержимому
// блока, чтобы не пересчитывать на каждый ререндер (как кэш подсветки глоссария).

// --- Извлечение токенов ---
function textTags(text, interps) {
  const tags = []
  let interpIndex = 0
  for (const match of text.matchAll(/\{\{|\{[^{}\r\n]*\}/g)) {
    if (match[0] === '{{') continue
    while (interps[interpIndex]?.end <= match.index) interpIndex++
    if (interps[interpIndex]?.start <= match.index) continue
    tags.push({ raw: match[0], start: match.index, end: match.index + match[0].length })
  }
  return tags
}

const markupCache = new WeakMap()
function blockMarkup(block) {
  const original = block.original || ''
  const translation = block.translation || ''
  const cached = markupCache.get(block)
  if (cached?.original === original && cached.translation === translation) return cached
  const sourceInterps =
    cached?.original === original ? cached.sourceInterps : extractInterpolations(original)
  const sourceTags =
    cached?.original === original ? cached.sourceTags : textTags(original, sourceInterps)
  const originalTags =
    cached?.original === original
      ? cached.originalTags
      : [...sourceInterps, ...sourceTags].sort((a, b) => a.start - b.start).map((tag) => tag.raw)
  const targetInterps = extractInterpolations(translation)
  const markup = { original, translation, sourceInterps, sourceTags, originalTags, targetInterps }
  markupCache.set(block, markup)
  return markup
}

export function getOriginalTags(block) {
  return blockMarkup(block).originalTags
}

export function getMissingTags(block) {
  if (!block.original || !block.translation) return []
  const { sourceInterps, sourceTags, targetInterps } = blockMarkup(block)
  const targetTags = new Set(textTags(block.translation, targetInterps).map((tag) => tag.raw))
  return [
    ...unmatchedInterpolations(sourceInterps, targetInterps),
    ...sourceTags.filter((tag) => !targetTags.has(tag.raw)),
  ]
    .sort((a, b) => a.start - b.start)
    .map((tag) => tag.raw)
}

// Лишние интерполяции [var] в переводе, которых НЕТ в оригинале. Почти всегда ошибка
// (несуществующая переменная -> Ren'Py KeyError). {текст-теги} не проверяем (их можно добавлять).
export function getExtraInterps(block) {
  if (!block.original || !block.translation) return []
  const { sourceInterps, targetInterps } = blockMarkup(block)
  return unmatchedInterpolations(targetInterps, sourceInterps).map((tag) => tag.raw)
}

// --- Фикс 1: срезать «прилипший» ведущий префикс-эхо вида [ENGINE]: / [name] ---
// Простая метка считается эхом, если такой интерполяции нет в оригинале.
// Вызовы, индексы, строковые литералы и спецификаторы этот автофикс оставляет редактору.
const LEADING_PREFIX_RE = /^\s*(\[[^[\](){}:!"'\r\n]+\])\s*:?\s*/
export function stripLeadingPrefix(translation, original) {
  const tr = translation || ''
  let match = LEADING_PREFIX_RE.exec(tr)
  if (!match) return null
  const source = new Set(extractInterpolations(original || '').map((token) => token.raw))
  let cur = tr
  while (match && !source.has(match[1])) {
    cur = cur.slice(match[0].length)
    match = LEADING_PREFIX_RE.exec(cur)
  }
  return cur !== tr ? cur : null
}

// --- Фикс 2: восстановить потерянные ВЕДУЩИЕ токены оригинала ({#weekday}, {b}, [var]) ---
// Берём непрерывный ведущий ран токенов оригинала и, если ВСЕ они отсутствуют в переводе,
// подставляем их в начало (сохраняя исходный отступ-разделитель из оригинала).
const LEADING_TOKENS_RE = /^(?:\s*(?:\{[^{}\r\n]*\}|\[[^[\](){}"'\r\n]+\]))+\s*/
export function restoreLeadingToken(translation, original) {
  const tr = translation || ''
  const lead = (original || '').match(LEADING_TOKENS_RE)?.[0]
  if (!lead || !tr.trim()) return null
  const block = { original: lead, translation: tr }
  if (getOriginalTags(block).length !== getMissingTags(block).length) return null
  return lead + tr.replace(/^\s+/, '')
}

// --- Предупреждение о длинном UI-переводе + автоперенос (перенесено из редактора) ---
const _measureCtx = (() => {
  try {
    return document.createElement('canvas').getContext('2d')
  } catch (e) {
    return null
  }
})()
function visibleWidth(line) {
  const visible = (line || '').replace(/\{[^}]*\}/g, '')
  if (!_measureCtx) return visible.length
  _measureCtx.font = '20px sans-serif'
  return _measureCtx.measureText(visible).width
}
export function uiOverflowWarn(block) {
  if (block.block_type !== 'ui') return false
  const o = (block.original || '').trim()
  const tr = (block.translation || '').trim()
  if (!tr || tr === o) return false
  if (tr.includes('\n')) return false
  if (o.length < 6) return false
  return tr.length > o.length * 1.3 && tr.length - o.length >= 4
}
export function wrapToFit(block) {
  const origLines = (block.original || '').replace(/\\n/g, '\n').split('\n')
  let budget = 0
  for (const l of origLines) budget = Math.max(budget, visibleWidth(l))
  if (budget <= 0) return null
  const tr = (block.translation || '').replace(/\\n/g, '\n').replace(/\n/g, ' ').trim()
  if (!tr) return null
  const words = tr.split(/\s+/)
  const lines = []
  let cur = ''
  for (const wd of words) {
    const cand = cur ? cur + ' ' + wd : wd
    if (cur && visibleWidth(cand) > budget) {
      lines.push(cur)
      cur = wd
    } else cur = cand
  }
  if (cur) lines.push(cur)
  const out = lines.join('\n')
  return out !== (block.translation || '') ? out : null
}

// --- Реестр правил ---
// severity: 'error' блокирует сохранение (учитывается в blockStatus); 'warning' — мягко.
// test(block) -> массив «деталей» (пусто = проблемы нет).
// fix(block) -> исправленный перевод или null. Фикс контекстный: напр. у «лишних
// переменных» он срабатывает, только если это прилипший ВЕДУЩИЙ префикс-эхо ([ENGINE]:),
// а у «потерянных тегов» — только если потерян именно ВЕДУЩИЙ токен. Иначе вернёт null
// (чинить вручную) — и кнопка «Исправить» у такой строки не показывается.
// bulk: участвует ли в массовом «Исправить файл».
export const RULES = [
  {
    id: 'missing-tag',
    severity: 'error',
    msgKey: 'tag_error',
    test: getMissingTags,
    fix: (b) => restoreLeadingToken(b.translation, b.original),
    bulk: true,
  },
  {
    id: 'extra-interp',
    severity: 'error',
    msgKey: 'tag_error_extra',
    test: getExtraInterps,
    fix: (b) => stripLeadingPrefix(b.translation, b.original),
    bulk: true,
  },
  {
    id: 'ui-overflow',
    severity: 'warning',
    msgKey: 'ui_length_warn',
    test: (b) => (uiOverflowWarn(b) ? ['ui'] : []),
    fix: (b) => wrapToFit(b),
    bulk: false,
  },
]

const diagnosticCache = new WeakMap()
const blockStateCache = new WeakMap()

export function diagnose(block) {
  const { original, translation, block_type: type } = block
  const cached = diagnosticCache.get(block)
  if (
    cached &&
    cached.original === original &&
    cached.translation === translation &&
    cached.type === type
  ) {
    return cached.diagnostics
  }
  const diagnostics = []
  for (const r of RULES) {
    const items = r.test(block) || []
    if (!items.length) continue
    // fixable = фикс РЕАЛЬНО применим к этой строке (вернул непустой результат), а не
    // просто «у правила есть fix». Так кнопка не висит впустую на неисправимых случаях.
    const canFix = r.fix ? r.fix(block) != null : false
    diagnostics.push({
      id: r.id,
      severity: r.severity,
      msgKey: r.msgKey,
      items,
      fixable: canFix,
      bulkFix: canFix && r.bulk,
    })
  }
  diagnosticCache.set(block, { original, translation, type, diagnostics })
  return diagnostics
}

function calculateBlockState(block, previous) {
  const diagnostics = diagnose(block)
  const hasWarning = diagnostics.some((d) => d.severity === 'warning')
  const hasBulkFix = diagnostics.some((d) => d.bulkFix)
  const status = getStatus(block, diagnostics)
  if (
    previous?.status === status &&
    previous.hasWarning === hasWarning &&
    previous.hasBulkFix === hasBulkFix
  ) {
    return previous
  }
  return { status, hasWarning, hasBulkFix }
}

export function blockState(block) {
  if (!isReactive(block)) return calculateBlockState(block)
  let state = blockStateCache.get(block)
  if (!state) {
    // Keep progress, filters and QA subscribed to the row's state, not each keystroke.
    state = computed((previous) => calculateBlockState(block, previous))
    blockStateCache.set(block, state)
  }
  return state.value
}

// Статус блока: error при любой диагностике severity=error; иначе по содержимому.
// confirmed (ручная отметка) бьёт правило «перевод == оригиналу», но НЕ бьёт ошибки.
function getStatus(block, diagnostics) {
  if (diagnostics.some((d) => d.severity === 'error')) return 'error'
  const hasTr = !!(block.translation && block.translation.trim())
  if (block.confirmed && hasTr) return 'translated'
  if (!hasTr || block.translation === block.original) return 'untranslated'
  if (block.prev_original) return 'outdated'
  return 'translated'
}

export function blockStatus(block) {
  return blockState(block).status
}

// Применить фикс правила к блоку -> исправленный перевод или null.
export function applyFix(block, ruleId) {
  const r = RULES.find((x) => x.id === ruleId)
  if (!r || !r.fix) return null
  return r.fix(block)
}

// Массовая починка файла: применяет все bulk-фиксы ко всем блокам (мутирует translation).
// Возвращает число изменённых строк.
export function fixFile(blocks) {
  let n = 0
  const bulkRules = RULES.filter((r) => r.bulk && r.fix)
  for (const b of blocks) {
    let changed = false
    for (const r of bulkRules) {
      const res = r.fix(b)
      if (res != null && res !== b.translation) {
        b.translation = res
        changed = true
      }
    }
    if (changed) n++
  }
  return n
}
