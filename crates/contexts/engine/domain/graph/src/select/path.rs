// SPDX-License-Identifier: MIT OR Apache-2.0
//! A path as a text writes it, read from the codebase's top (8.15 to 8.18 of `docs/spec/selector.md`).

use super::refusal::Reason;

/// Returns the path from the top that `text` writes, read from the folder at
/// `home` where it does not begin with `//`; or why it writes none.
pub(super) fn from_the_top(text: &str, home: &str) -> Result<String, Reason> {
    let (mut parts, rest): (Vec<&str>, &str) = match text.strip_prefix("//") {
        Some(rest) => (Vec::new(), rest),
        None if text.starts_with('/') => return Err(Reason::OneSlash),
        None => (folder(home).ok_or(Reason::HomeClimbs)?, text),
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

/// Returns the parts of the folder `home` from the top, read as a path's
/// are (8.16, 8.17): a part `.` and an empty part add nothing, and a part
/// `..` takes away the part before it; or none where it climbs above the
/// top.
fn folder(home: &str) -> Option<Vec<&str>> {
    let mut parts = Vec::new();
    for part in home.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts)
}

/// Returns whether `path`, a glob or not, names the file at `file`: whether
/// it stands for the file's own path or for that of a folder above it, the
/// codebase's top among them (1.2, 1.8, 1.11). It reads both in place, and
/// keeps nothing for the file that it tests.
pub(super) fn names(path: &str, file: &str) -> bool {
    let after = end(path);
    let glob = |at: usize| part(path, at).or_else(|| (at == after).then_some(("**", after + 1)));
    parts_stand_for(glob, file)
}

/// Returns whether `glob`, a name or a glob over names, stands for the whole
/// of `name` (1.3, 1.13).
pub(super) fn is_named(glob: &str, name: &str) -> bool {
    parts_stand_for(|at| part(glob, at), name)
}

/// Returns whether the external package `package` is the one of the dotted
/// name `name`, or stands under it, by whole parts (1.14).
pub(super) fn holds_package(name: &str, package: &str) -> bool {
    let mut under = package.split('.');
    name.split('.').all(|part| under.next() == Some(part))
}

/// Returns the part of `path` that begins at the byte `at` and the byte at
/// which the next begins; or none at its end, and none at all for the
/// codebase's top.
fn part(path: &str, at: usize) -> Option<(&str, usize)> {
    let rest = path.get(at..).filter(|_| !path.is_empty())?;
    let length = rest.find('/').unwrap_or(rest.len());
    Some((rest.get(..length)?, at + length + 1))
}

/// Returns the byte at which the parts of `path` end: where its part after
/// its last would begin.
const fn end(path: &str) -> usize {
    if path.is_empty() { 0 } else { path.len() + 1 }
}

/// Returns whether the parts that `glob` gives, from its byte 0 on, stand
/// for the parts of `path`: each `**` for any number of parts, and any other
/// part for one part where [`run`] says that it stands for it (1.9, 1.10).
fn parts_stand_for<'glob>(glob: impl Fn(usize) -> Option<(&'glob str, usize)>, path: &str) -> bool {
    stands_for(glob, |at| part(path, at), |sign| sign == "**", run)
}

/// Returns whether `glob`, one byte of a part after another, stands for
/// `part`: each `*` for any run of characters, and any other character for
/// itself (1.9, 1.12). A character that is not ASCII is several bytes, none
/// of which begins another character, so that bytes stand for bytes as
/// characters for characters.
fn run(glob: &str, part: &str) -> bool {
    let byte = |text: &str, at: usize| text.as_bytes().get(at).map(|byte| (*byte, at + 1));
    stands_for(
        |at| byte(glob, at),
        |at| byte(part, at),
        |sign| sign == b'*',
        |sign, character| sign == character,
    )
}

/// Returns whether the items that `glob` gives stand for those that `text`
/// gives, each from place 0 on, the next place given with each item: each
/// item of `glob` that `many` says stands for any number of items, and any
/// other for one item where `one` says so.
///
/// It reads both in place and keeps two places to return to: after the
/// glob's last `many` and the text's item that it next takes in. An item
/// that `many` stands for may be any, so that what follows a later `many`
/// never asks an earlier one to take in more; it takes the product of the
/// two lengths at most, and never more for the stars of a glob.
fn stands_for<G: Copy, T: Copy>(
    glob: impl Fn(usize) -> Option<(G, usize)>,
    text: impl Fn(usize) -> Option<(T, usize)>,
    many: impl Fn(G) -> bool,
    one: impl Fn(G, T) -> bool,
) -> bool {
    let (mut sign, mut item) = (0, 0);
    let mut back: Option<(usize, usize)> = None;
    loop {
        match glob(sign) {
            Some((star, after)) if many(star) => {
                back = Some((after, item));
                sign = after;
                continue;
            }
            Some((wanted, after)) => {
                if let Some((_, next)) = text(item).filter(|(read, _)| one(wanted, *read)) {
                    (sign, item) = (after, next);
                    continue;
                }
            }
            None if text(item).is_none() => return true,
            None => {}
        }
        let Some((after, from)) = back else {
            return false;
        };
        let Some((_, next)) = text(from) else {
            return false;
        };
        back = Some((after, next));
        (sign, item) = (after, next);
    }
}
