import { quotedEnd } from './interpolation.js'

const escapes = {
  n: '\n',
  t: '\t',
  r: '\r',
  a: '\x07',
  b: '\b',
  f: '\f',
  v: '\v',
  '\\': '\\',
  '"': '"',
  "'": "'",
  '\n': '',
}

// Decode string data only. Never evaluate expressions or format strings from a game.
function decode(body, prefix) {
  if (/^(?:r|ur|ru)$/i.test(prefix)) return body
  if (!/^u?$/i.test(prefix) || /\\N\{/.test(body)) return null
  return body.replace(
    /\\(x[\da-fA-F]{2}|u[\da-fA-F]{4}|U[\da-fA-F]{8}|[0-7]{1,3}|[\s\S])/g,
    (match, code) => {
      if (Object.hasOwn(escapes, code)) return escapes[code]
      const value = /^[0-7]/.test(code) ? parseInt(code, 8) : parseInt(code.slice(1), 16)
      return value <= 0x10ffff && !(value >= 0xd800 && value <= 0xdfff)
        ? String.fromCodePoint(value)
        : match
    },
  )
}

// Preserve the original spelling and line numbers for display. Multiline fragments
// share the same decoded value and point to the opening quote.
export function sourceLiterals(lines) {
  const text = lines.join('\n')
  const rows = lines.map(() => [])
  const scan = /#[^\n]*|["']/g
  let at = 0,
    line = 0
  function append(raw, value = null) {
    const start = line + 1
    const parts = raw.split('\n')
    for (let i = 0; i < parts.length; i++) {
      if (i) line++
      if (parts[i]) rows[line].push({ raw: parts[i], value, start })
    }
  }
  for (let match; (match = scan.exec(text));) {
    if (match[0][0] === '#') continue
    const pos = match.index
    append(text.slice(at, pos))
    const quoted = quotedEnd(text, pos)
    if (!quoted) {
      at = pos
      break
    }
    const { end, width } = quoted
    const body = text.slice(pos + width, end - width)
    const prefix = text.slice(Math.max(0, pos - 4), pos).match(/\b[brfu]{1,3}$/i)?.[0] || ''
    const value = width === 1 && /(^|[^\\])\n/.test(body) ? null : decode(body, prefix)
    append(text.slice(pos, end), value?.trim() ? value : null)
    at = scan.lastIndex = end
  }
  append(text.slice(at))
  return rows
}
