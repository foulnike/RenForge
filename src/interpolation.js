const CALL_START = /^\[[ \t]*[A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*[ \t]*\(/;
const STRING_ARGUMENT = /^([ \t]*(?:[A-Za-z_]\w*[ \t]*=[ \t]*)?[uU]?)(?:"(?:\\[\\"'abfnrtv]|[^"\\\r\n\x00])*"|'(?:\\[\\"'abfnrtv]|[^'\\\r\n\x00])*')([ \t]*)$/;

function quotedEnd(text, start) {
  const quote = text[start];
  const ending = text.startsWith(quote.repeat(3), start) ? quote.repeat(3) : quote;
  let pos = start + ending.length;
  while (pos < text.length) {
    if (text.startsWith(ending, pos)) return pos + ending.length;
    pos += text[pos] === '\\' ? 2 : 1;
  }
  return text.length;
}

function interpolationEnd(text, start) {
  let brackets = 0;
  let parens = 0;
  for (let pos = start + 1; pos < text.length; pos++) {
    const char = text[pos];
    if (char === '"' || char === "'") pos = quotedEnd(text, pos) - 1;
    else if (char === '[') brackets++;
    else if (char === ']') {
      if (!brackets) return pos + 1;
      brackets--;
    } else if (char === '(') parens++;
    else if (char === ')') parens--;
    else if (!brackets && !parens && (char === ':' || (char === '!' && text[pos + 1] !== '='))) {
      // A conversion or format specifier ends at the next closing bracket.
      const close = text.indexOf(']', pos + 1);
      return close === -1 ? text.length : close + 1;
    }
  }
  return text.length;
}

function callSignature(raw) {
  const head = CALL_START.exec(raw);
  if (!head || !raw.endsWith(']')) return null;
  let argStart = head[0].length;
  let copied = 0;
  let signature = '';
  const nesting = [];
  for (let pos = argStart; pos < raw.length - 1; pos++) {
    const char = raw[pos];
    if (char === '"' || char === "'") pos = quotedEnd(raw, pos) - 1;
    else if (char === '(' || char === '[' || char === '{') nesting.push(char);
    else if (!nesting.length && (char === ',' || char === ')')) {
      const arg = STRING_ARGUMENT.exec(raw.slice(argStart, pos));
      if (arg?.[0].length === pos - argStart) {
        signature += raw.slice(copied, argStart) + arg[1] + "''" + arg[2];
        copied = pos;
      }
      argStart = pos + 1;
      if (char === ')') {
        // Keep conversion/format specifiers and all non-literal arguments verbatim.
        return copied && /^[ \t]*(?:[!:][^\r\n]*)?\]$/.test(raw.slice(pos + 1))
          ? signature + raw.slice(copied) : null;
      }
    } else if (char === ')' || char === ']' || char === '}') {
      if (nesting.pop() !== { ')': '(', ']': '[', '}': '{' }[char]) return null;
    }
  }
  return null;
}

export function extractInterpolations(text) {
  const tokens = [];
  for (let start = text.indexOf('['); start !== -1;) {
    if (text[start + 1] === '[') {
      start = text.indexOf('[', start + 2);
      continue;
    }
    const end = interpolationEnd(text, start);
    const raw = text.slice(start, end);
    tokens.push({ start, end, raw, signature: callSignature(raw) });
    start = text.indexOf('[', end);
  }
  return tokens;
}

export function unmatchedInterpolations(expected, actual) {
  if (!expected.length) return [];
  const raw = new Set();
  const calls = new Map();
  for (const token of actual) {
    if (token.signature === null) raw.add(token.raw);
    else calls.set(token.signature, (calls.get(token.signature) || 0) + 1);
  }
  return expected.filter(token => {
    if (token.signature === null) return !raw.has(token.raw);
    const count = calls.get(token.signature) || 0;
    if (!count) return true;
    calls.set(token.signature, count - 1);
    return false;
  });
}
