// SPDX-License-Identifier: MIT OR Apache-2.0
//! What one Rust file names of the tree's files, from the matches of the
//! rules that [`crate::affected::reads`] sends and from its text.
//!
//! **The rule.** A path is followed as far as its literals go. A read that
//! cannot be followed to its end is a read of the folder where its literals
//! end, and of the crate's own folder where there are none. And a folder
//! that a crate reads is every file under it. So a path that is followed
//! nowhere past the repository's top is a read of every file.
//!
//! **What a match means.** A match of `rust-called` is a call of one of six
//! macros ([`crate::syntax::rust::CALLED`]), and a match of `rust-joined` a
//! call of `join` on a value that holds `env!` or `option_env!`
//! ([`crate::syntax::rust::JOINED`]). From them a file names a path in two
//! ways:
//!
//! - **By a file that it brings in:** `include_str!`, `include_bytes!` or
//!   `include!`, given one string literal, plain or raw. The path leads from
//!   the folder of the file that holds the call. Given
//!   `concat!(env!("CARGO_MANIFEST_DIR"), …)` with literals after it, it
//!   leads from the crate's folder. Given anything else, it is followed
//!   nowhere, and reads the top.
//! - **From the crate's folder:** `env!("CARGO_MANIFEST_DIR")`, or
//!   `option_env!` of it. Alone, it is the crate's own folder. As the first
//!   thing that `concat!` is given, with literals after it, it is the path
//!   that they spell. Given to `Path::new` or `PathBuf::from`, with calls of
//!   `join` on the value, each of one string literal, it is the path that
//!   they lead to; the first `join` that is given anything else ends it, at
//!   the folder reached so far. In any other place it is followed nowhere,
//!   and reads the top: among the tokens that another macro is given, under
//!   a call that is neither of those two, or with a call of another method
//!   between two of `join`. An `env!` that names another variable names no
//!   path; one whose variable is no one literal may name this one, and
//!   reads the top.
//!
//! A path that leaves the repository, by an absolute literal or by more
//! `..` than there are folders above it, names no file of the tree.
//!
//! **What a reader of syntax does not see,** and this judgment therefore
//! does not hold: a path that a variable is joined to later, or that a
//! method other than `join` changes after its last literal, such as
//! `parent`; a `join` written as a call of a function, `Path::join(…)`; a
//! path given relative to the directory that a test runs in, or read from
//! the environment as the program runs; `CARGO_MANIFEST_PATH`; a call that a
//! macro's expansion writes; and one of the six macros under another name
//! that a `use` gives it.

use crate::syntax::copy::slice;
use crate::syntax::found::Match;

/// The variable of the build that holds the folder of a crate's manifest.
const FOLDER: &str = "CARGO_MANIFEST_DIR";

/// Names where a path that a file names leads.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reach {
    /// To this file or folder, from the root, followed to its end; empty
    /// for the repository's top.
    To(String),
    /// Into this folder, from the root, and followed no further; empty for
    /// the repository's top.
    Under(String),
    /// Out of the repository.
    Out,
}

/// Holds one place where a file names a path.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Named {
    /// The line of the call that names it, counted from 1.
    pub line: u32,
    /// Where the path leads.
    pub reach: Reach,
}

/// Holds one call of a macro that `rust-called` matched.
struct Call<'a> {
    /// The match: the whole call, or the macro's name where the call stands
    /// among the tokens of another macro.
    found: &'a Match,
    /// The macro's own name, without its path and its raw mark.
    name: String,
    /// Where what it is given starts and ends, with its brackets.
    given: (u64, u64),
    /// What it is given, without its brackets.
    inner: &'a str,
}

/// Returns each place where the file at `path`, of the crate in the folder
/// `own`, both from the root, names a path, from the matches of the file
/// and its text, in the order of the matches. `own` is empty for a crate at
/// the root.
#[must_use]
pub fn named(path: &str, own: &str, matches: &[Match], source: &str) -> Vec<Named> {
    let calls: Vec<Call<'_>> = matches
        .iter()
        .filter(|found| found.is("called"))
        .filter_map(|found| call(found, source))
        .collect();
    let joins: Vec<&Match> = matches.iter().filter(|found| found.is("joined")).collect();
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    calls
        .iter()
        .filter_map(|call| {
            let reach = match call.name.as_str() {
                "include" | "include_str" | "include_bytes" => {
                    Some(brought(folder, own, call.inner))
                }
                "env" | "option_env" => rooted(call, &calls, &joins, own, source),
                // `concat!` names a path only through what stands in it.
                _ => None,
            };
            reach.map(|reach| Named {
                line: call.found.line,
                reach,
            })
        })
        .collect()
}

/// Reads one match of `rust-called` as a call: the macro's name, and what
/// it is given.
fn call<'a>(found: &'a Match, source: &'a str) -> Option<Call<'a>> {
    let given = found.value?;
    let named: String = slice(source, found.start, given.0)
        .chars()
        .filter(|letter| !letter.is_whitespace())
        .collect();
    let named = named.strip_suffix('!').unwrap_or(&named);
    let own = named.rsplit("::").next().unwrap_or(named);
    Some(Call {
        found,
        name: own.strip_prefix("r#").unwrap_or(own).to_owned(),
        given,
        inner: unbracketed(slice(source, given.0, given.1))?,
    })
}

/// Where the file that an `include…!` is given leads: `inner` is what the
/// call is given, `folder` the folder of the file that holds the call and
/// `own` its crate's folder.
fn brought(folder: &str, own: &str, inner: &str) -> Reach {
    let top = Reach::Under(String::new());
    let Some(given) = split(inner) else {
        return top;
    };
    let [one] = given.as_slice() else {
        return top;
    };
    if let Some(file) = literal(one) {
        return walked(folder, &[file.as_str()]);
    }
    match called(one) {
        Some((name, inner)) if name == "concat" => {
            concatenated(inner).map_or(top, |after| glued(own, &after))
        }
        Some(_) | None => top,
    }
}

/// Where a call of `env!` or `option_env!` leads, when it names the crate's
/// folder: `None` for one that names another variable, and for one that an
/// `include…!` holds, which judges what it is given itself.
fn rooted(
    root: &Call<'_>,
    calls: &[Call<'_>],
    joins: &[&Match],
    own: &str,
    source: &str,
) -> Option<Reach> {
    let top = Reach::Under(String::new());
    let variable = split(root.inner).and_then(|given| given.first().and_then(|one| literal(one)));
    if variable.as_deref().is_some_and(|name| name != FOLDER) {
        return None;
    }
    let holder = calls
        .iter()
        .filter(|other| other.found.start != root.found.start)
        .filter(|other| other.given.0 <= root.found.start && root.given.1 <= other.given.1)
        .min_by_key(|other| other.given.1 - other.given.0);
    if let Some(holder) = holder {
        return match holder.name.as_str() {
            "include" | "include_str" | "include_bytes" => None,
            "concat" => Some(concatenated(holder.inner).map_or(top, |after| glued(own, &after))),
            _ => Some(top),
        };
    }
    // A call among the tokens of another macro ends before what it is
    // given: nothing of what is done with it there is read.
    let among_tokens = root.found.end <= root.given.0;
    if variable.is_none() || among_tokens {
        return Some(top);
    }
    let mine = (root.found.start, root.found.end);
    let mut holders: Vec<&Match> = joins
        .iter()
        .copied()
        .filter(|join| {
            join.item
                .is_some_and(|(start, end)| start <= mine.0 && mine.1 <= end)
        })
        .collect();
    holders.sort_by_key(|join| join.item.map_or(0, |(start, end)| end - start));
    let Some(first) = holders.first() else {
        return Some(Reach::To(own.to_owned()));
    };
    let base = first
        .item
        .map_or("", |(start, end)| slice(source, start, end));
    if !makes_a_path(base, slice(source, mine.0, mine.1)) {
        return Some(top);
    }
    let mut steps: Vec<String> = Vec::new();
    let mut before = first.item;
    for join in holders {
        if join.item != before {
            return Some(top);
        }
        let given = join
            .value
            .and_then(|(start, end)| unbracketed(slice(source, start, end)))
            .and_then(split);
        let step = match given.as_deref() {
            Some([one]) => literal(one),
            Some(_) | None => None,
        };
        let Some(step) = step else {
            let so_far: Vec<&str> = steps.iter().map(String::as_str).collect();
            return Some(match walked(own, &so_far) {
                Reach::To(folder) | Reach::Under(folder) => Reach::Under(folder),
                Reach::Out => Reach::Out,
            });
        };
        steps.push(step);
        before = Some((join.start, join.end));
    }
    let steps: Vec<&str> = steps.iter().map(String::as_str).collect();
    Some(walked(own, &steps))
}

/// Whether `base`, the value that the first `join` is called on, is the
/// crate's folder as a path: `Path::new` or `PathBuf::from`, by any path,
/// given `root` alone, with or without a `&`.
fn makes_a_path(base: &str, root: &str) -> bool {
    let squeezed = |text: &str| -> String {
        text.chars()
            .filter(|letter| !letter.is_whitespace())
            .collect()
    };
    let (base, root) = (squeezed(base), squeezed(root));
    let Some(maker) = base
        .strip_suffix(')')
        .and_then(|rest| rest.strip_suffix(root.as_str()))
        .map(|rest| rest.strip_suffix('&').unwrap_or(rest))
        .and_then(|rest| rest.strip_suffix('('))
    else {
        return false;
    };
    ["Path::new", "PathBuf::from"].iter().any(|known| {
        maker
            .strip_suffix(known)
            .is_some_and(|path| path.is_empty() || path.ends_with("::"))
    })
}

/// What stands after `env!("CARGO_MANIFEST_DIR")` in what a `concat!` is
/// given, `inner`, when that call comes first and only string literals
/// follow it: the literals, as one text.
fn concatenated(inner: &str) -> Option<String> {
    let given = split(inner)?;
    let (first, rest) = given.split_first()?;
    let (name, of) = called(first)?;
    if name != "env" || literal(split(of)?.first()?)? != FOLDER {
        return None;
    }
    let after: Option<Vec<String>> = rest.iter().map(|one| literal(one)).collect();
    after.map(|after| after.concat())
}

/// Where the crate's folder `own` leads with the text `after` written
/// directly behind it, as `concat!` writes it.
fn glued(own: &str, after: &str) -> Reach {
    if own.is_empty() {
        // The folder is the repository's top: what follows names a file in
        // it only behind a `/`.
        return match after.strip_prefix('/') {
            Some(rest) => walked("", &[rest]),
            None if after.is_empty() => Reach::To(String::new()),
            None => Reach::Out,
        };
    }
    walked("", &[format!("{own}{after}").as_str()])
}

/// Returns where `steps` lead from the folder `start`, a path from the
/// root: each step is joined as a path is, so that `..` climbs and `.`
/// stays. A step that opens with `/`, and a `..` above the root, lead out
/// of the repository.
pub(super) fn walked(start: &str, steps: &[&str]) -> Reach {
    let mut at: Vec<&str> = start.split('/').filter(|part| !part.is_empty()).collect();
    for step in steps {
        if step.starts_with('/') {
            return Reach::Out;
        }
        for part in step.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    if at.pop().is_none() {
                        return Reach::Out;
                    }
                }
                name => at.push(name),
            }
        }
    }
    Reach::To(at.join("/"))
}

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
fn called(text: &str) -> Option<(String, &str)> {
    let (named, given) = text.split_once('!')?;
    let named: String = named
        .chars()
        .filter(|letter| !letter.is_whitespace())
        .collect();
    let own = named.rsplit("::").next().unwrap_or(&named);
    let own = own.strip_prefix("r#").unwrap_or(own);
    let is_a_name = !own.is_empty()
        && own
            .chars()
            .all(|letter| letter.is_alphanumeric() || letter == '_');
    if !is_a_name {
        return None;
    }
    Some((own.to_owned(), unbracketed(given)?))
}

/// Returns `text` without the one pair of brackets around it.
fn unbracketed(text: &str) -> Option<&str> {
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
            b'"' => at = closing(bytes, at, 0)?,
            b'r' if opens_raw(bytes, at) => {
                let fence = bytes
                    .get(at + 1..)?
                    .iter()
                    .take_while(|next| **next == b'#')
                    .count();
                at = closing(bytes, at + 1 + fence, fence)?;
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

/// Whether the `r` at `at` opens a raw string: no name runs into it, and
/// `"` follows it, behind any `#`s.
fn opens_raw(bytes: &[u8], at: usize) -> bool {
    let in_a_name = at
        .checked_sub(1)
        .and_then(|before| bytes.get(before))
        .is_some_and(|before| before.is_ascii_alphanumeric() || *before == b'_');
    let after = bytes.get(at + 1..).unwrap_or_default();
    let opened = after.iter().find(|next| **next != b'#');
    !in_a_name && opened == Some(&b'"')
}

/// Returns where the string that opens with the `"` at `open` closes: at
/// the next `"` that `fence` `#`s follow; in a plain string, where `fence`
/// is 0, a `\` takes the byte after it.
fn closing(bytes: &[u8], open: usize, fence: usize) -> Option<usize> {
    let mut at = open + 1;
    while let Some(byte) = bytes.get(at) {
        if fence == 0 && *byte == b'\\' {
            at += 2;
            continue;
        }
        let fenced = bytes
            .get(at + 1..at + 1 + fence)
            .is_some_and(|after| after.iter().all(|next| *next == b'#'));
        if *byte == b'"' && fenced {
            return Some(at + fence);
        }
        at += 1;
    }
    None
}
