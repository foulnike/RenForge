// Match the same text expressions as src-tauri/src/interpolation.rs.
const CALL_START = /^[\p{XID_Start}_]\p{XID_Continue}*(?:[ \t]*\.[ \t]*[\p{XID_Start}_]\p{XID_Continue}*)*[ \t]*\(/u;
const KEYWORD = /^([\p{XID_Start}_]\p{XID_Continue}*)[ \t]*=/u;
const SPACE = /^[ \t\r\n\f]+|[ \t\r\n\f]+$/g;
const ESCAPE = /(?:[\\"'abfnrtv]|\r\n?|\n|[0-7]{1,3}|x[0-9a-fA-F]{2}|u[0-9a-fA-F]{4}|U[0-9a-fA-F]{8}|N\{[A-Za-z0-9 _-]+\})/y;
const CLOSING = { '(': ')', '[': ']', '{': '}' };
const MAX_DEPTH = 32;

function trimSpace(text) { return text.replace(SPACE, ''); }

export function quotedEnd(text, start) {
  const quote = text[start];
  const ending = text.startsWith(quote.repeat(3), start) ? quote.repeat(3) : quote;
  let pos = start + ending.length;
  while (pos < text.length) {
    if (text.startsWith(ending, pos)) return { end: pos + ending.length, width: ending.length };
    pos += text[pos] === '\\' ? 2 : 1;
  }
  return null;
}

// A string signature keeps prefixes, concatenation boundaries and named Unicode
// escapes. The name must already exist in the source, since Python resolves it.
function literalSignature(text, implicitContinuation) {
  const parts = [];
  let pos = 0;
  while (pos < text.length) {
    const prefix = /[uUrR]/.test(text[pos]) ? text[pos++].toLowerCase() : '';
    if (text[pos] !== '"' && text[pos] !== "'") return null;
    const quoted = quotedEnd(text, pos);
    if (!quoted) return null;
    const boundary = quoted.end - quoted.width;
    let names = '';
    for (let i = pos + quoted.width; i < boundary; i++) {
      const char = text[i];
      if (char === '\0' || (quoted.width === 1 && (char === '\n' || char === '\r'))) return null;
      if (char !== '\\') continue;
      if (prefix === 'r') {
        if (text[++i] === '\0') return null;
        if (text[i] === '\r' && text[i + 1] === '\n') i++;
        continue;
      }
      ESCAPE.lastIndex = i + 1;
      const escape = ESCAPE.exec(text)?.[0];
      if (!escape || ESCAPE.lastIndex > boundary) return null;
      if (/[0-7]/.test(escape[0]) && parseInt(escape, 8) > 0xff) return null;
      if (escape[0] === 'u' || escape[0] === 'U') {
        const code = parseInt(escape.slice(1), 16);
        if (code > 0x10ffff || (code >= 0xd800 && code <= 0xdfff)) return null;
      }
      if (escape[0] === 'N') names += '\\' + escape;
      i = ESCAPE.lastIndex - 1;
    }
    parts.push(`${prefix}'${names}'`);
    pos = quoted.end;
    while (pos < text.length && ' \t\r\n\f'.includes(text[pos])) {
      if (!implicitContinuation && (text[pos] === '\r' || text[pos] === '\n')) return null;
      pos++;
    }
  }
  return parts.length ? parts.join(' ') : null;
}

function interpolationBounds(text, start) {
  let brackets = 0;
  let parens = 0;
  for (let pos = start + 1; pos < text.length; pos++) {
    const char = text[pos];
    if (char === '"' || char === "'") {
      const quoted = quotedEnd(text, pos);
      if (!quoted) break;
      pos = quoted.end - 1;
    } else if (char === '[') brackets++;
    else if (char === ']') {
      if (!brackets) return { expressionEnd: pos, end: pos + 1 };
      brackets--;
    } else if (char === '(') parens++;
    else if (char === ')') parens--;
    else if (!brackets && !parens && (char === ':' || (char === '!' && text[pos + 1] !== '='))) {
      // A conversion or format specifier ends at the next closing bracket.
      const close = text.indexOf(']', pos + 1);
      if (close !== -1) return { expressionEnd: pos, end: close + 1 };
      break;
    }
  }
  return { expressionEnd: -1, end: text.length };
}

function expressionSignature(raw, depth = 0) {
  const expression = trimSpace(raw);
  // These expressions start with a quote or an optional raw/Unicode prefix.
  const literal = literalSignature(expression, depth > 0);
  if (literal !== null) return literal;
  if (depth >= MAX_DEPTH || !expression.endsWith(')')) return null;
  if (expression.startsWith('(')) {
    const inner = expressionSignature(expression.slice(1, -1), depth + 1);
    return inner === null ? null : `(${inner})`;
  }
  const head = CALL_START.exec(expression);
  if (!head) return null;
  let argStart = head[0].length;
  let edited = false;
  let signature = head[0].replace(/[ \t]/g, '');
  const nesting = [];
  for (let pos = argStart; pos < expression.length; pos++) {
    const char = expression[pos];
    if (char === '"' || char === "'") {
      const prefix = expression.slice(Math.max(0, pos - 2), pos);
      // Format/template strings may contain executable expressions and their own quotes.
      if (/[ft]r?$/i.test(prefix)) return null;
      const quoted = quotedEnd(expression, pos);
      if (!quoted) return null;
      pos = quoted.end - 1;
    } else if (char === '#') {
      return null;
    } else if (CLOSING[char]) {
      nesting.push(CLOSING[char]);
    } else if (!nesting.length && (char === ',' || char === ')')) {
      const arg = expression.slice(argStart, pos);
      const trimmed = trimSpace(arg);
      if (!trimmed && char === ',') return null;
      const keyword = KEYWORD.exec(trimmed);
      const value = keyword ? trimmed.slice(keyword[0].length) : trimmed;
      const replacement = expressionSignature(value, depth + 1);
      if (replacement !== null) {
        signature += (keyword ? `${keyword[1]}=` : '') + replacement;
        edited = true;
      } else {
        signature += arg;
      }
      signature += char;
      argStart = pos + 1;
      if (char === ')') return edited && argStart === expression.length ? signature : null;
    } else if (char === ')' || char === ']' || char === '}') {
      if (nesting.pop() !== char) return null;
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
    const { end, expressionEnd } = interpolationBounds(text, start);
    const raw = text.slice(start, end);
    const expression = expressionEnd < 0 ? null : expressionSignature(text.slice(start + 1, expressionEnd));
    const signature = expression === null ? null : '[' + expression + text.slice(expressionEnd, end);
    tokens.push({ start, end, raw, signature });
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
