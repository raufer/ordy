// SPDX-License-Identifier: MIT OR Apache-2.0
//! A path as a text writes it, read from the codebase's top (8.15 to 8.18 of `docs/spec/selector.md`).

use super::refusal::Reason;

/// Returns the path from the top that `text` writes, read from the folder at
/// `base` where it does not begin with `//`; or why it writes none.
pub(super) fn from_the_top(text: &str, base: &str) -> Result<String, Reason> {
    let (mut parts, rest): (Vec<&str>, &str) = match text.strip_prefix("//") {
        Some(rest) => (Vec::new(), rest),
        None if text.starts_with('/') => return Err(Reason::OneSlash),
        None => {
            let base = base.split('/').filter(|part| !part.is_empty());
            (base.collect(), text)
        }
    };
    for part in rest.split('/') {
        match part {
            "" | "." => {}
            ".." => match parts.pop() {
                None => return Err(Reason::Climbs),
                Some(last) if last.contains('*') => return Err(Reason::UpFromAGlob),
                Some(_) => {}
            },
            part => parts.push(part),
        }
    }
    Ok(parts.join("/"))
}
