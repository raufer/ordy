// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a macro is given, read as text: its arguments, a string literal
//! among them, and a call of a macro among them. The reader of syntax gives
//! what a macro is given as one range of the file, since it is tokens and no
//! tree; so its arguments are split here, by the commas that stand in no
//! bracket and no string.

/// Returns the text of a string literal, `"…"` or a raw one, `r"…"` and
/// `r#"…"#`; `None` for a plain one that holds an escape, which names no
/// path that is followed, and for anything else.
pub(super) fn literal(text: &str) -> Option<String> {
    let text = text.trim();
    if let Some(raw) = text.strip_prefix('r') {
        let fence: String = raw.chars().take_while(|letter| *letter == '#').collect();
        let inner = raw
            .strip_prefix(fence.as_str())?
            .strip_prefix('"')?
            .strip_suffix(fence.as_str())?
            .strip_suffix('"')?;
        let closes_early = inner.contains(&format!("\"{fence}"));
        return (!closes_early).then(|| inner.to_owned());
    }
    let inner = text.strip_prefix('"')?.strip_suffix('"')?;
    (!inner.contains(['"', '\\'])).then(|| inner.to_owned())
}

/// Reads `text` as a call of a macro: its own name, without its path and
/// its raw mark, and what it is given, without its brackets.
pub(super) fn called(text: &str) -> Option<(String, &str)> {
    let (named, given) = text.split_once('!')?;
    let named: String = named
        .chars()
        .filter(|letter| !letter.is_whitespace())
        .collect();
    let own = named.rsplit("::").next().unwrap_or(&named);
    let own = own.strip_prefix("r#").unwrap_or(own);
    Some((own.to_owned(), unbracketed(given)?))
}

/// Returns `text` without the one pair of brackets around it.
pub(super) fn unbracketed(text: &str) -> Option<&str> {
    let text = text.trim();
    [('(', ')'), ('[', ']'), ('{', '}')]
        .iter()
        .find_map(|(open, close)| text.strip_prefix(*open)?.strip_suffix(*close))
}

/// Returns what a macro is given, `inner`, as its arguments: the texts
/// between the commas that stand in no bracket and no string, each trimmed,
/// a comma after the last admitted. `None` for what is not read: a comment,
/// a character, an argument that is empty, or brackets that do not close.
pub(super) fn split(inner: &str) -> Option<Vec<&str>> {
    let bytes = inner.as_bytes();
    let mut parts = Vec::new();
    let (mut start, mut depth, mut at) = (0_usize, 0_usize, 0_usize);
    while let Some(byte) = bytes.get(at) {
        match byte {
            b'"' => at = closing(bytes, at, None)?,
            b'r' if opens_raw(bytes, at) => {
                let fence = bytes
                    .get(at + 1..)?
                    .iter()
                    .take_while(|next| **next == b'#')
                    .count();
                at = closing(bytes, at + 1 + fence, Some(fence))?;
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.checked_sub(1)?,
            b',' if depth == 0 => {
                parts.push(inner.get(start..at)?.trim());
                start = at + 1;
            }
            b'/' if matches!(bytes.get(at + 1), Some(b'/' | b'*')) => return None,
            b'\'' => return None,
            _ => {}
        }
        at += 1;
    }
    let last = inner.get(start..)?.trim();
    if !last.is_empty() {
        parts.push(last);
    }
    (depth == 0 && parts.iter().all(|part| !part.is_empty())).then_some(parts)
}

/// Whether the `r` at `at` opens a raw string, of text or of bytes: `"`
/// follows it, behind any `#`s.
fn opens_raw(bytes: &[u8], at: usize) -> bool {
    let after = bytes.get(at + 1..).unwrap_or_default();
    after.iter().find(|next| **next != b'#') == Some(&b'"')
}

/// Returns where the string that opens with the `"` at `open` closes. A
/// plain one, whose `fence` is `None`, closes at the next `"`, and a `\`
/// takes the byte after it. A raw one closes at the next `"` that the
/// `#`s of its `fence` follow, and a `\` is a byte like any other.
fn closing(bytes: &[u8], open: usize, fence: Option<usize>) -> Option<usize> {
    let hashes = fence.unwrap_or(0);
    let mut at = open + 1;
    while let Some(byte) = bytes.get(at) {
        if fence.is_none() && *byte == b'\\' {
            at += 2;
            continue;
        }
        let fenced = bytes
            .get(at + 1..at + 1 + hashes)
            .is_some_and(|after| after.iter().all(|next| *next == b'#'));
        if *byte == b'"' && fenced {
            return Some(at + hashes);
        }
        at += 1;
    }
    None
}
