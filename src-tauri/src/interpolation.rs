use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

// Keep these rules in sync with the editor's src/interpolation.js.
static CALL_START: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\[[ \t]*[A-Za-z_][A-Za-z_0-9]*(?:\.[A-Za-z_][A-Za-z_0-9]*)*[ \t]*\(").unwrap()
});
static STRING_ARGUMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"^([ \t]*(?:[A-Za-z_][A-Za-z_0-9]*[ \t]*=[ \t]*)?[uU]?)(?:"(?:\\[\\"'abfnrtv]|[^"\\\r\n\x00])*"|'(?:\\[\\"'abfnrtv]|[^'\\\r\n\x00])*')([ \t]*)$"#,
    )
    .unwrap()
});
static CALL_END: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[ \t]*(?:[!:][^\r\n]*)?\]$").unwrap());

pub(crate) struct Interpolation<'a> {
    raw: &'a str,
    signature: Option<String>,
}

fn quoted_end(bytes: &[u8], start: usize) -> usize {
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
            return pos + ending.len();
        }
        pos += if bytes[pos] == b'\\' { 2 } else { 1 };
    }
    bytes.len()
}

fn interpolation_end(bytes: &[u8], start: usize) -> usize {
    let mut brackets = 0;
    let mut parens = 0;
    let mut pos = start + 1;
    while pos < bytes.len() {
        match bytes[pos] {
            b'"' | b'\'' => pos = quoted_end(bytes, pos) - 1,
            b'[' => brackets += 1,
            b']' if brackets == 0 => return pos + 1,
            b']' => brackets -= 1,
            b'(' => parens += 1,
            b')' => parens -= 1,
            b':' | b'!'
                if brackets == 0
                    && parens == 0
                    && (bytes[pos] == b':' || bytes.get(pos + 1) != Some(&b'=')) =>
            {
                return bytes[pos + 1..]
                    .iter()
                    .position(|&byte| byte == b']')
                    .map_or(bytes.len(), |offset| pos + offset + 2);
            }
            _ => {}
        }
        pos += 1;
    }
    bytes.len()
}

fn call_signature(raw: &str) -> Option<String> {
    let mut arg_start = CALL_START.find(raw)?.end();
    if !raw.ends_with(']') {
        return None;
    }
    let mut copied = 0;
    let mut signature = String::new();
    let mut nesting = Vec::new();
    let mut pos = arg_start;
    let bytes = raw.as_bytes();
    while pos < bytes.len() - 1 {
        match bytes[pos] {
            b'"' | b'\'' => pos = quoted_end(bytes, pos) - 1,
            b'(' => nesting.push(b')'),
            b'[' => nesting.push(b']'),
            b'{' => nesting.push(b'}'),
            b',' | b')' if nesting.is_empty() => {
                if let Some(arg) = STRING_ARGUMENT.captures(&raw[arg_start..pos]) {
                    signature.push_str(&raw[copied..arg_start]);
                    signature.push_str(&arg[1]);
                    signature.push_str("''");
                    signature.push_str(&arg[2]);
                    copied = pos;
                }
                arg_start = pos + 1;
                if bytes[pos] == b')' {
                    if copied == 0 || !CALL_END.is_match(&raw[pos + 1..]) {
                        return None;
                    }
                    signature.push_str(&raw[copied..]);
                    return Some(signature);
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
        pos = interpolation_end(bytes, start);
        let raw = &text[start..pos];
        tokens.push(Interpolation {
            raw,
            signature: call_signature(raw),
        });
    }
    tokens
}

pub(crate) fn is_call_with_string_argument(text: &str) -> bool {
    call_signature(text).is_some()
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

    #[test]
    fn scans_renpy_interpolations_and_skips_literal_brackets() {
        let tokens = extract("[[literal] {b}Привет, [name]!{/b} [items[0]!q] [number:'>8]");
        let raw: Vec<_> = tokens.iter().map(|token| token.raw).collect();
        assert_eq!(raw, ["[name]", "[items[0]!q]", "[number:'>8]"]);
        assert!(extract("{b}жирный{/b}").is_empty());
    }

    #[test]
    fn translates_literal_arguments_without_changing_the_call() {
        assert!(is_call_with_string_argument("[caption('Start')]"));
        assert!(!is_call_with_string_argument("[items['key']]"));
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
