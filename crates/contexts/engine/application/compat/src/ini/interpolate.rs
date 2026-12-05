// SPDX-License-Identifier: MIT OR Apache-2.0
//! A value's `%` read as Python's `BasicInterpolation` reads it: `%%` is `%`, `%(key)s` the value of that key of the same section, read again where it holds a `%`, ten deep at most.

use super::Unread;

/// How deep one value may name another, as Python's
/// `MAX_INTERPOLATION_DEPTH`.
const DEEPEST: usize = 10;

/// Returns `value`, of the key `key`, with each `%` read against `keys`,
/// the keys of its section.
///
/// # Errors
///
/// Returns [`Unread`] where Python refuses it: a `%` followed by neither
/// `%` nor `(`, a `%(` that no `)s` closes, a key that the section does
/// not hold, or values that name each other more than ten deep.
pub(super) fn read(key: &str, value: &str, keys: &[(String, String)]) -> Result<String, Unread> {
    let mut read = String::new();
    some(key, value, keys, &mut read, 1)?;
    Ok(read)
}

/// Reads `rest` onto `read`, at the depth `depth`.
fn some(
    key: &str,
    mut rest: &str,
    keys: &[(String, String)],
    read: &mut String,
    depth: usize,
) -> Result<(), Unread> {
    if depth > DEEPEST {
        return Err(Unread(format!(
            "the value of `{key}` names values more than {DEEPEST} deep"
        )));
    }
    while !rest.is_empty() {
        let Some(at) = rest.find('%') else {
            read.push_str(rest);
            return Ok(());
        };
        read.push_str(rest.get(..at).unwrap_or_default());
        rest = rest.get(at..).unwrap_or_default();
        let after = rest.get(1..).unwrap_or_default();
        if let Some(more) = after.strip_prefix('%') {
            read.push('%');
            rest = more;
        } else if let Some(open) = after.strip_prefix('(') {
            let named = open.find(')').filter(|end| *end > 0);
            let Some(end) = named.filter(|end| open.get(end + 1..end + 2) == Some("s")) else {
                return Err(Unread(format!(
                    "the value of `{key}` holds a bad reference: {rest}"
                )));
            };
            let name = open.get(..end).unwrap_or_default().to_lowercase();
            rest = open.get(end + 2..).unwrap_or_default();
            let Some((_, named)) = keys.iter().find(|(held, _)| *held == name) else {
                return Err(Unread(format!(
                    "the value of `{key}` names the key `{name}`, which its section does not hold"
                )));
            };
            if named.contains('%') {
                some(key, named, keys, read, depth + 1)?;
            } else {
                read.push_str(named);
            }
        } else {
            return Err(Unread(format!(
                "the value of `{key}` holds a `%` followed by neither `%` nor `(`: {rest}"
            )));
        }
    }
    Ok(())
}
