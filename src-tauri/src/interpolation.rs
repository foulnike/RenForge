use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

// Match the same text expressions as the editor's src/interpolation.js.
static CALL_START: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[\p{XID_Start}_]\p{XID_Continue}*(?:[ \t]*\.[ \t]*[\p{XID_Start}_]\p{XID_Continue}*)*[ \t]*\(").unwrap()
});
static KEYWORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([\p{XID_Start}_]\p{XID_Continue}*)[ \t]*=").unwrap());
static ESCAPE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^(?:[\\\"'abfnrtv]|\r\n?|\n|[0-7]{1,3}|x[0-9a-fA-F]{2}|u[0-9a-fA-F]{4}|U[0-9a-fA-F]{8}|N\{[A-Za-z0-9 _-]+\})"#).unwrap()
});
const MAX_DEPTH: usize = 32;

pub(crate) struct Interpolation<'a> {
    raw: &'a str,
    signature: Option<String>,
}

fn trim_space(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\r', '\n', '\x0c'])
}

fn quoted_end(bytes: &[u8], start: usize) -> Option<(usize, usize)> {
    let quote = bytes[start];
    let triple = [quote; 3];
    let ending = if bytes[start..].starts_with(&triple) {
        &triple[..]
    } else {
        &triple[..1]
    };
    let mut pos = start + ending.len();
    while pos < bytes.len() {
        if bytes[pos..].starts_with(ending) {
            return Some((pos + ending.len(), ending.len()));
        }
        pos += if bytes[pos] == b'\\' { 2 } else { 1 };
    }
    None
}

// Keep prefixes, concatenation boundaries and named Unicode escapes in the key.
// A Unicode name must already occur in the source because Python resolves it.
fn literal_signature(text: &str, implicit_continuation: bool) -> Option<String> {
    let mut parts = Vec::new();
    let mut pos = 0;
    let bytes = text.as_bytes();
    while pos < bytes.len() {
        let prefix = match bytes[pos] {
            b'u' | b'U' | b'r' | b'R' => {
                pos += 1;
                Some(bytes[pos - 1].to_ascii_lowercase())
            }
            _ => None,
        };
        if !matches!(bytes.get(pos), Some(b'"' | b'\'')) {
            return None;
        }
        let (end, width) = quoted_end(bytes, pos)?;
        let boundary = end - width;
        let mut part = String::new();
        if let Some(prefix) = prefix {
            part.push(prefix as char);
        }
        part.push('\'');
        let mut i = pos + width;
        while i < boundary {
            let byte = bytes[i];
            if byte == 0 || (width == 1 && matches!(byte, b'\r' | b'\n')) {
                return None;
            }
            if byte == b'\\' {
                if prefix == Some(b'r') {
                    i += 1;
                    if bytes[i] == 0 {
                        return None;
                    }
                    if bytes[i..].starts_with(b"\r\n") {
                        i += 1;
                    }
                } else {
                    let escape = ESCAPE.find(&text[i + 1..boundary])?.as_str();
                    match escape.as_bytes()[0] {
                        b'0'..=b'7' if u16::from_str_radix(escape, 8).ok()? > 0xff => {
                            return None;
                        }
                        b'u' | b'U' => {
                            let code = u32::from_str_radix(&escape[1..], 16).ok()?;
                            char::from_u32(code)?;
                        }
                        b'N' => {
                            part.push('\\');
                            part.push_str(escape);
                        }
                        _ => {}
                    }
                    i += escape.len();
                }
            }
            i += 1;
        }
        part.push('\'');
        parts.push(part);
        pos = end;
        while let Some(b' ' | b'\t' | b'\r' | b'\n' | 0x0c) = bytes.get(pos) {
            if !implicit_continuation && matches!(bytes[pos], b'\r' | b'\n') {
                return None;
            }
            pos += 1;
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" "))
    }
}

fn interpolation_bounds(bytes: &[u8], start: usize) -> Option<(usize, usize)> {
    let mut brackets = 0;
    let mut parens = 0;
    let mut pos = start + 1;
    while pos < bytes.len() {
        match bytes[pos] {
            b'"' | b'\'' => pos = quoted_end(bytes, pos)?.0 - 1,
            b'[' => brackets += 1,
            b']' if brackets == 0 => return Some((pos, pos + 1)),
            b']' => brackets -= 1,
            b'(' => parens += 1,
            b')' => parens -= 1,
            b':' | b'!'
                if brackets == 0
                    && parens == 0
                    && (bytes[pos] == b':' || bytes.get(pos + 1) != Some(&b'=')) =>
            {
                let close = bytes[pos + 1..].iter().position(|&byte| byte == b']')?;
                return Some((pos, pos + close + 2));
            }
            _ => {}
        }
        pos += 1;
    }
    None
}

fn expression_signature(raw: &str, depth: usize) -> Option<String> {
    let expression = trim_space(raw);
    if let Some(literal) = literal_signature(expression, depth > 0) {
        return Some(literal);
    }
    if depth >= MAX_DEPTH || !expression.ends_with(')') {
        return None;
    }
    if let Some(group) = expression.strip_prefix('(') {
        let inner = expression_signature(&group[..group.len() - 1], depth + 1)?;
        return Some(format!("({inner})"));
    }
    let head = CALL_START.find(expression)?;
    let mut arg_start = head.end();
    let mut edited = false;
    let mut signature = head.as_str().replace([' ', '\t'], "");
    let mut nesting = Vec::new();
    let mut pos = arg_start;
    let bytes = expression.as_bytes();
    while pos < bytes.len() {
        match bytes[pos] {
            b'"' | b'\'' => {
                let prefix = &bytes[pos.saturating_sub(2)..pos];
                let prefix = if matches!(prefix.last(), Some(b'r' | b'R')) {
                    &prefix[..prefix.len() - 1]
                } else {
                    prefix
                };
                // Format/template strings can contain expressions and their own quotes.
                if matches!(prefix.last(), Some(b'f' | b'F' | b't' | b'T')) {
                    return None;
                }
                pos = quoted_end(bytes, pos)?.0 - 1;
            }
            b'#' => return None,
            b'(' => nesting.push(b')'),
            b'[' => nesting.push(b']'),
            b'{' => nesting.push(b'}'),
            b',' | b')' if nesting.is_empty() => {
                let arg = &expression[arg_start..pos];
                let trimmed = trim_space(arg);
                if trimmed.is_empty() && bytes[pos] == b',' {
                    return None;
                }
                let keyword = KEYWORD.captures(trimmed);
                let value = keyword
                    .as_ref()
                    .map_or(trimmed, |matched| &trimmed[matched.get(0).unwrap().end()..]);
                if let Some(replacement) = expression_signature(value, depth + 1) {
                    if let Some(keyword) = keyword {
                        signature.push_str(&keyword[1]);
                        signature.push('=');
                    }
                    signature.push_str(&replacement);
                    edited = true;
                } else {
                    signature.push_str(arg);
                }
                signature.push(bytes[pos] as char);
                arg_start = pos + 1;
                if bytes[pos] == b')' {
                    return (edited && arg_start == expression.len()).then_some(signature);
                }
            }
            close @ (b')' | b']' | b'}') => {
                if nesting.pop() != Some(close) {
                    return None;
                }
            }
            _ => {}
        }
        pos += 1;
    }
    None
}

pub(crate) fn extract(text: &str) -> Vec<Interpolation<'_>> {
    let mut tokens = Vec::new();
    let mut pos = 0;
    let bytes = text.as_bytes();
    while let Some(offset) = text[pos..].find('[') {
        let start = pos + offset;
        if bytes.get(start + 1) == Some(&b'[') {
            pos = start + 2;
            continue;
        }
        let bounds = interpolation_bounds(bytes, start);
        pos = bounds.map_or(bytes.len(), |(_, end)| end);
        let signature = bounds.and_then(|(expression_end, end)| {
            let expression = expression_signature(&text[start + 1..expression_end], 0)?;
            Some(format!("[{expression}{}", &text[expression_end..end]))
        });
        tokens.push(Interpolation {
            raw: &text[start..pos],
            signature,
        });
    }
    tokens
}

pub(crate) fn has_translatable_literal(text: &str) -> bool {
    extract(text).iter().any(|token| token.signature.is_some())
}

pub(crate) fn has_unmatched(expected: &[Interpolation<'_>], actual: &[Interpolation<'_>]) -> bool {
    if expected.is_empty() {
        return false;
    }
    let mut raw = HashSet::new();
    let mut calls = HashMap::new();
    for token in actual {
        if let Some(key) = token.signature.as_deref() {
            *calls.entry(key).or_insert(0) += 1;
        } else {
            raw.insert(token.raw);
        }
    }
    expected.iter().any(|token| {
        let Some(key) = token.signature.as_deref() else {
            return !raw.contains(token.raw);
        };
        match calls.get_mut(key) {
            Some(count) if *count > 0 => {
                *count -= 1;
                false
            }
            _ => true,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    struct TranslationCase {
        name: String,
        original: String,
        translation: String,
        accepted: bool,
    }

    #[test]
    fn matches_the_editors_interpolation_cases() {
        let cases: Vec<TranslationCase> =
            serde_json::from_str(include_str!("../../tests/interpolation-cases.json")).unwrap();
        for case in cases {
            let original = extract(&case.original);
            let translation = extract(&case.translation);
            assert_eq!(
                !has_unmatched(&translation, &original),
                case.accepted,
                "{}",
                case.name
            );
            if case.accepted {
                assert!(!has_unmatched(&original, &translation), "{}", case.name);
            }
        }
    }

    #[test]
    fn scans_renpy_interpolations_and_skips_literal_brackets() {
        let tokens = extract("[[literal] {b}Привет, [name]!{/b} [items[0]!q] [number:'>8]");
        let raw: Vec<_> = tokens.iter().map(|token| token.raw).collect();
        assert_eq!(raw, ["[name]", "[items[0]!q]", "[number:'>8]"]);
        assert!(extract("{b}жирный{/b}").is_empty());
    }

    #[test]
    fn translates_literal_arguments_without_changing_the_call() {
        assert!(has_translatable_literal("[caption('Start')]"));
        assert!(has_translatable_literal("['Start']"));
        assert!(!has_translatable_literal("[items['key']]"));
        let original = extract("[format_choice_caption(color_like, '🤍', 'Share your portion')]");
        let translated =
            extract("[format_choice_caption(color_like, '🤍', 'Поделиться порцией ')]");
        assert!(!has_unmatched(&translated, &original));
        assert!(!has_unmatched(&original, &translated));

        let nested = extract(r#"[ui.label(items[0], caption='A [choice]: say "yes"')!q]"#);
        let translated = extract(r#"[ui.label(items[0], caption="L'enfant: dit \"oui\" !")!q]"#);
        assert!(!has_unmatched(&translated, &nested));
    }

    #[test]
    fn rejects_changed_code_and_unmatched_interpolations() {
        let original = extract("[format(items['key'], 'Continue')!q] [name]");
        for translation in [
            "[other(items['key'], 'Дальше')!q] [name]",
            "[format(items['other'], 'Дальше')!q] [name]",
            "[format(items['key'], 'Дальше')!s] [name]",
            "[format(items['key'], label)!q] [name]",
            "[format(items['key'], 'Дальше')!q] [invented]",
            "[format(items['key'], 'Дальше')!q] [format(items['key'], 'Ещё')!q] [name]",
            "[format(items['key'], 'Дальше')!q",
            r"[format(items['key'], '\xZZ')!q] [name]",
        ] {
            assert!(
                has_unmatched(&extract(translation), &original),
                "{translation}"
            );
        }
    }
}
