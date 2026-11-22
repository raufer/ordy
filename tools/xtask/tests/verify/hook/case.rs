// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded cases of the hooks, and how a case is cut into its parts:
//! at each line that opens with `=== `, the word after it naming the part.

pub(crate) const STOP: &str = include_str!("../cases/hook/stop.txt");
pub(crate) const SHELL: &str = include_str!("../cases/hook/shell.txt");
pub(crate) const EDIT: &str = include_str!("../cases/hook/edit.txt");
pub(crate) const START: &str = include_str!("../cases/hook/start.txt");

/// The parts of a case, each with the words after `=== ` and its text.
pub(crate) fn parts(case: &'static str) -> Vec<(&'static str, String)> {
    let mut parts: Vec<(&'static str, String)> = Vec::new();
    for line in case.lines() {
        if let Some(name) = line.strip_prefix("=== ") {
            parts.push((name, String::new()));
        } else if let Some((_, text)) = parts.last_mut() {
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(line);
        }
    }
    parts
}

/// The one part of a case that is named `name`.
pub(crate) fn part(case: &'static str, name: &str) -> String {
    let found: Vec<String> = parts(case)
        .into_iter()
        .filter(|(part, _)| *part == name)
        .map(|(_, text)| text)
        .collect();
    assert_eq!(found.len(), 1, "one part is named `{name}`");
    found.into_iter().next().unwrap_or_default()
}

/// Each call of a case with the reply under it: no line for a call that goes
/// ahead.
pub(crate) fn calls(case: &'static str) -> Vec<(String, Vec<String>)> {
    let parts = parts(case);
    let names: Vec<&str> = parts.iter().map(|(name, _)| *name).collect();
    assert!(
        names.chunks(2).all(|pair| pair == ["call", "reply"]),
        "each call has its reply under it"
    );
    parts
        .chunks(2)
        .filter_map(|pair| match pair {
            [(_, call), (_, reply)] => {
                Some((call.clone(), reply.lines().map(str::to_owned).collect()))
            }
            _ => None,
        })
        .collect()
}
