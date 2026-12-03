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

/// Returns whether `path`, a glob or not, names the file at `file`: whether
/// it stands for the file's own path or for that of a folder above it, the
/// codebase's top among them (1.2, 1.8, 1.11).
pub(super) fn names(path: &str, file: &str) -> bool {
    let glob: Vec<&str> = parts(path).collect();
    stands_for(
        &glob,
        parts(file),
        |part| *part == "**",
        |glob, part| run(glob, part),
        Ends::Anywhere,
    )
}

/// Returns whether `glob`, a name or a glob over names, stands for the whole
/// of `name` (1.3, 1.13).
pub(super) fn is_named(glob: &str, name: &str) -> bool {
    let glob: Vec<&str> = parts(glob).collect();
    stands_for(
        &glob,
        parts(name),
        |part| *part == "**",
        |glob, part| run(glob, part),
        Ends::AtTheEnd,
    )
}

/// Returns whether the external package `package` is the one of the dotted
/// name `name`, or stands under it, by whole parts (1.14).
pub(super) fn holds_package(name: &str, package: &str) -> bool {
    let mut under = package.split('.');
    name.split('.').all(|part| under.next() == Some(part))
}

/// Returns the parts of `path`, and none for the codebase's top.
fn parts(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(move |_| !path.is_empty())
}

/// Returns whether `glob`, one character of a part after another, stands
/// for `part`: each `*` for any run of characters, and any other character
/// for itself (1.9, 1.12).
fn run(glob: &str, part: &str) -> bool {
    let glob: Vec<char> = glob.chars().collect();
    stands_for(
        &glob,
        part.chars(),
        |sign| *sign == '*',
        |sign, character| sign == character,
        Ends::AtTheEnd,
    )
}

/// Where what a glob stands for may end.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ends {
    /// At the end of the text alone: the glob stands for the whole of it.
    AtTheEnd,
    /// After any of its items, or before the first: the glob stands for the
    /// text or for some of its first items.
    Anywhere,
}

/// Returns whether `glob` stands for `text`, or, where it `ends` anywhere,
/// for some of its first items: each item of `glob` that `many` says stands for any
/// number of items, and any other for one item where `one` says so (1.9,
/// 1.10).
///
/// It reads `text` once, keeping the places of `glob` that the items read so
/// far may end at, so that it takes the product of the two lengths at most,
/// and never more for the stars of a glob.
fn stands_for<G, T>(
    glob: &[G],
    text: impl Iterator<Item = T>,
    many: impl Fn(&G) -> bool,
    one: impl Fn(&G, &T) -> bool,
    ends: Ends,
) -> bool {
    let mut at = vec![false; glob.len() + 1];
    if let Some(start) = at.first_mut() {
        *start = true;
    }
    spread(&mut at, glob, &many);
    let mut found = ends == Ends::Anywhere && at.last() == Some(&true);
    for item in text {
        if found {
            break;
        }
        let mut next = vec![false; glob.len() + 1];
        let mut carried = false;
        for ((slot, &here), sign) in next.iter_mut().zip(&at).zip(glob) {
            let stays = here && many(sign);
            *slot = carried || stays;
            carried = here && !stays && one(sign, &item);
        }
        if let Some(last) = next.last_mut() {
            *last = carried;
        }
        spread(&mut next, glob, &many);
        at = next;
        found = ends == Ends::Anywhere && at.last() == Some(&true);
    }
    found || at.last() == Some(&true)
}

/// Marks in `at` each place of `glob` that a marked place reaches over items
/// that stand for no item at all.
fn spread<G>(at: &mut [bool], glob: &[G], many: impl Fn(&G) -> bool) {
    let mut carried = false;
    for (slot, sign) in at.iter_mut().zip(glob) {
        *slot |= carried;
        carried = *slot && many(sign);
    }
    if let Some(last) = at.last_mut() {
        *last |= carried;
    }
}
