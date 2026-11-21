// SPDX-License-Identifier: MIT OR Apache-2.0
//! What one Rust file names of the tree's files, from the matches of the
//! rules that [`crate::affected::reads`] sends and from its text.
//!
//! **The rule.** A path is followed as far as its literals go, in one of
//! the forms below, where it stands. A read that no form follows is taken
//! for the repository's top, every file, so that no change to what it reads
//! passes with the crate's tests unrun; and the stage `source` refuses it
//! where it stands ([`crate::stages::source::followed`]), so that the tree
//! holds none. A folder that a crate reads is every file under it.
//!
//! **What a match means.** A match of `rust-called` is a call of one of six
//! macros ([`crate::syntax::rust::CALLED`]), and a match of `rust-joined` a
//! call of `join` on a value that holds one ([`crate::syntax::rust::JOINED`]).
//! From them a file names a path in these forms, and in no other:
//!
//! - **A file that it brings in:** `include_str!`, `include_bytes!` or
//!   `include!`, given one string literal, plain or raw: the path leads from
//!   the folder of the file that holds the call. Given
//!   `concat!(env!("CARGO_MANIFEST_DIR"), …)` with literals alone after it,
//!   it leads from the crate's folder.
//! - **The crate's folder and literals, as one text:**
//!   `concat!(env!("CARGO_MANIFEST_DIR"), …)` with at least one literal
//!   after it and literals alone, where it stands as an expression: the path
//!   that they spell, also where it is bound to a `const`. With no literal
//!   after the folder it is the folder alone.
//! - **A chain of `join`:** `Path::new` or `PathBuf::from`, given
//!   `env!("CARGO_MANIFEST_DIR")` or that `concat!`, and then calls of
//!   `join`, each on the one before it. The chain is followed while each
//!   `join` is given one string literal. A later `join` that is given
//!   anything else ends it, at the folder where the literals before it end:
//!   this takes such a step to descend, which the reader cannot check. A
//!   literal after it that climbs, by `..` or from the machine's root, is
//!   seen, and makes the read one that no form follows.
//!
//! Everything else that holds the crate's folder is followed nowhere: the
//! `env!` alone, or bound by `let`, `const` or `static` to a name that is
//! built on later; `option_env!` of it; the folder given to `push`, to a
//! function or to another macro, added to or formatted; a first `join` that
//! is given no literal; a call of another method between two of `join`; a
//! chain among the tokens that another macro is given; and a chain in whose
//! statement a method of the standard library that gives another path is
//! named, before the chain or after it ([`MOVES`]). So is an including macro that is given anything but the two
//! forms above, and an `env!` whose variable is no one literal. An `env!`
//! of another variable names no path.
//!
//! The crate's folder is refused in every such place, also where it is
//! taken for what is no path, printed in a message or compared in an
//! assertion: for a use that reads no file there is no form today, and one
//! arrives with the first crate that needs it, stated where the map states
//! a crate's exceptions.
//!
//! No crate has an exception today: what a build script writes has no way
//! in, for text and bytes as for code, so an including macro that is given
//! `concat!(env!("OUT_DIR"), …)` is followed nowhere. A crate with a build
//! script is given its exception in the change that brings it, where the
//! map states a crate's exceptions.
//!
//! **In a doc test** nothing is followed: a call of `include_str!` or
//! `include_bytes!`, the name `CARGO_MANIFEST_DIR`, an `env!` or an
//! `option_env!` that is not given one plain string literal which names
//! another variable, and a `use` that gives one of the six macros another
//! name are each a read of the top, found as text
//! ([`crate::stages::source::doctest::reads`]).
//!
//! A path that leaves the repository, by an absolute literal or by more
//! `..` than there are folders above it, names no file of the tree.
//!
//! **What a reader of syntax does not see,** and this judgment therefore
//! does not hold: what a later expression does with a name that a followed
//! path is bound to, so that a path which climbs out of it afterwards, by a
//! `join` or by a method of [`MOVES`], is not followed. That is the one way
//! in which a moved path is written: the followed chain bound in a
//! statement of its own, and moved in another. Nor does it hold a path
//! given relative to the directory that a test runs in, or read from the
//! environment as the program runs; `CARGO_MANIFEST_PATH`; and a call that
//! a macro's expansion writes. A file whose name differs from the path's by
//! the case of a letter is read only where the disk ignores case, which
//! CI's does not: such a path is resolved to the name that the disk holds
//! ([`crate::affected::reads`]), and nothing more is made of it.

use crate::affected::given::{called, literal, split, unbracketed};
use crate::stages::source::doctest;
use crate::syntax::copy::slice;
use crate::syntax::found::Match;

/// The variable of the build that holds the folder of a crate's manifest.
const FOLDER: &str = "CARGO_MANIFEST_DIR";

/// The methods of the standard library's paths that give another path
/// than their receiver, or its parts: a chain in whose statement one is
/// named, as a method or by a path, is followed nowhere. It is what the
/// reader knows, and no more: a method that this list does not hold is
/// taken to leave the path where it is.
pub const MOVES: [&str; 8] = [
    "parent",
    "ancestors",
    "with_file_name",
    "with_extension",
    "with_added_extension",
    "strip_prefix",
    "components",
    "iter",
];

/// Names where a path that a file names leads.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reach {
    /// To this file or folder, from the root; empty for the repository's
    /// top. A folder is every file under it.
    To(String),
    /// Nowhere that a form follows, for the reason given: the read is taken
    /// for the repository's top.
    Unfollowed(Unfollowed),
    /// Out of the repository.
    Out,
}

/// Names why a read is followed nowhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unfollowed {
    /// The crate's folder is taken in a place where no followed form
    /// consumes it.
    Folder,
    /// An including macro is given what is neither one literal nor the
    /// `concat!` of the crate's folder with literals.
    Included,
    /// A doc test reads a file or takes the crate's folder.
    DocTest,
    /// The path is followed, and leads out of the repository through a
    /// link, or cannot be resolved inside it.
    Unresolved,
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

impl Call<'_> {
    /// Whether the call stands among the tokens of another macro, where the
    /// match is its name alone and ends before what it is given: nothing of
    /// what is done with it there is read.
    fn among_tokens(&self) -> bool {
        self.found.end <= self.given.0
    }

    /// Whether the macro brings a file in.
    fn includes(&self) -> bool {
        matches!(
            self.name.as_str(),
            "include" | "include_str" | "include_bytes"
        )
    }

    /// Whether what this call is given holds `other`.
    fn holds(&self, other: &Call<'_>) -> bool {
        self.found.start != other.found.start
            && self.given.0 <= other.found.start
            && other.given.1 <= self.given.1
    }
}

/// Returns each place where the file at `path`, of the crate in the folder
/// `own`, both from the root, names a path, from the matches of the file
/// and its text: its calls in the order of the matches, then its doc tests
/// in the order of their lines. `own` is empty for a crate at the root.
#[must_use]
pub fn named(path: &str, own: &str, matches: &[Match], source: &str) -> Vec<Named> {
    let calls: Vec<Call<'_>> = matches
        .iter()
        .filter(|found| found.is("called"))
        .filter_map(|found| call(found, source))
        .collect();
    let joins: Vec<&Match> = matches.iter().filter(|found| found.is("joined")).collect();
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    let of_calls = calls.iter().filter_map(|call| {
        let reach = if call.includes() {
            Some(brought(folder, own, call.inner))
        } else if matches!(call.name.as_str(), "env" | "option_env") {
            rooted(call, &calls, &joins, own, source)
        } else {
            // `concat!` names a path only through what stands in it.
            None
        };
        reach.map(|reach| Named {
            line: call.found.line,
            reach,
        })
    });
    let of_doc_tests = doctest::reads(matches, source)
        .into_iter()
        .map(|line| Named {
            line,
            reach: Reach::Unfollowed(Unfollowed::DocTest),
        });
    of_calls.chain(of_doc_tests).collect()
}

/// Reads one match of `rust-called` as a call: the macro's name, from the
/// match's own field and never from the text between the name and the
/// brackets, and what it is given.
fn call<'a>(found: &'a Match, source: &'a str) -> Option<Call<'a>> {
    let given = found.value?;
    // Where the call stands among another macro's tokens, the match is the
    // name itself.
    let written = if found.name.is_empty() {
        slice(source, found.start, found.end)
    } else {
        found.name.as_str()
    };
    let named: String = written
        .chars()
        .filter(|letter| !letter.is_whitespace())
        .collect();
    let own = named.rsplit("::").next().unwrap_or(&named);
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
    let Some(given) = split(inner) else {
        return Reach::Unfollowed(Unfollowed::Included);
    };
    let [one] = given.as_slice() else {
        return Reach::Unfollowed(Unfollowed::Included);
    };
    if let Some(file) = literal(one) {
        return walked(folder, &[file.as_str()]);
    }
    match called(one) {
        Some((name, inner)) if name == "concat" => concatenated(inner)
            .map_or(Reach::Unfollowed(Unfollowed::Included), |after| {
                glued(own, &after)
            }),
        Some(_) | None => Reach::Unfollowed(Unfollowed::Included),
    }
}

/// Where a call of `env!` or `option_env!` leads, when it names the crate's
/// folder: `None` for one that names another variable, and for one that an
/// including macro holds, which judges all that it is given itself.
fn rooted(
    root: &Call<'_>,
    calls: &[Call<'_>],
    joins: &[&Match],
    own: &str,
    source: &str,
) -> Option<Reach> {
    let variable = split(root.inner).and_then(|given| given.first().and_then(|one| literal(one)));
    if variable.as_deref().is_some_and(|name| name != FOLDER) {
        return None;
    }
    if calls
        .iter()
        .any(|other| other.includes() && other.holds(root))
    {
        return None;
    }
    let innermost = |held: &Call<'_>| {
        calls
            .iter()
            .filter(|other| other.holds(held))
            .min_by_key(|other| other.given.1 - other.given.0)
    };
    // What starts the path: the call itself, or the `concat!` that holds it
    // with literals after it.
    match innermost(root) {
        Some(holder) if holder.name == "concat" => {
            let after = concatenated(holder.inner).filter(|after| !after.is_empty());
            // Among another macro's tokens, nothing of what is done with
            // the text is read.
            let Some(after) = after.filter(|_| !holder.among_tokens()) else {
                return Some(Reach::Unfollowed(Unfollowed::Folder));
            };
            let place = Place {
                span: (holder.found.start, holder.found.end),
                statement: root.found.item,
            };
            Some(chained(
                &Start::Text(glued(own, &after)),
                place,
                joins,
                source,
            ))
        }
        Some(_) => Some(Reach::Unfollowed(Unfollowed::Folder)),
        // A variable that is no one literal may be the folder.
        None if variable.is_none() => Some(Reach::Unfollowed(Unfollowed::Folder)),
        None => {
            let place = Place {
                span: (root.found.start, root.found.end),
                statement: root.found.item,
            };
            Some(chained(&Start::Folder(own), place, joins, source))
        }
    }
}

/// Names what a path starts from.
enum Start<'a> {
    /// The crate's folder by itself, which names no path until a `join` is
    /// given a literal.
    Folder(&'a str),
    /// The crate's folder with literals after it, as one text: where they
    /// lead.
    Text(Reach),
}

/// Holds where a path starts in the file.
#[derive(Clone, Copy)]
struct Place {
    /// The call that it starts from.
    span: (u64, u64),
    /// The statement that holds that call, when the rule gave one.
    statement: Option<(u64, u64)>,
}

/// Where the chain of `join` leads that starts at `place`, the place of
/// what it starts from.
fn chained(start: &Start<'_>, place: Place, joins: &[&Match], source: &str) -> Reach {
    let span = place.span;
    let mut holders: Vec<&Match> = joins
        .iter()
        .copied()
        .filter(|join| {
            join.item
                .is_some_and(|(start, end)| start <= span.0 && span.1 <= end)
        })
        .collect();
    holders.sort_by_key(|join| join.item.map_or(0, |(start, end)| end - start));
    let (Some(first), Some(last)) = (holders.first(), holders.last()) else {
        // No `join` is called on it where it stands.
        return match start {
            Start::Text(led) if !moved(source, place.statement, span) => led.clone(),
            Start::Text(_) | Start::Folder(_) => Reach::Unfollowed(Unfollowed::Folder),
        };
    };
    let from = match start {
        Start::Folder(own) => *own,
        Start::Text(Reach::To(path)) => path.as_str(),
        Start::Text(led) => return led.clone(),
    };
    let base = first
        .item
        .map_or("", |(start, end)| slice(source, start, end));
    // The chain: from what the first `join` is called on to the last.
    let chain = (first.item.map_or(span.0, |(start, _)| start), last.end);
    if !makes_a_path(base, slice(source, span.0, span.1)) || moved(source, place.statement, chain) {
        return Reach::Unfollowed(Unfollowed::Folder);
    }
    let mut steps: Vec<String> = Vec::new();
    // Whether a step that is no literal has ended what is followed.
    let mut ended = false;
    let mut before = first.item;
    for join in holders {
        if join.item != before {
            // Another method stands between two of `join`.
            return Reach::Unfollowed(Unfollowed::Folder);
        }
        before = Some((join.start, join.end));
        let given = join
            .value
            .and_then(|(start, end)| unbracketed(slice(source, start, end)))
            .and_then(split);
        let step = match given.as_deref() {
            Some([one]) => literal(one),
            Some(_) | None => None,
        };
        match step {
            Some(step) if !ended => steps.push(step),
            // A literal after the end that climbs is seen, and is no step
            // that descends.
            Some(step) if climbs(&step) => return Reach::Unfollowed(Unfollowed::Folder),
            Some(_) => {}
            // No literal stands before a first step from the folder alone.
            None if steps.is_empty() && matches!(start, Start::Folder(_)) => {
                return Reach::Unfollowed(Unfollowed::Folder);
            }
            None => ended = true,
        }
    }
    let steps: Vec<&str> = steps.iter().map(String::as_str).collect();
    walked(from, &steps)
}

/// Whether the step `step` may lead out of the folder that it is joined
/// to: one of its parts is `..`, or it is absolute and starts anew.
fn climbs(step: &str) -> bool {
    step.starts_with('/') || step.split('/').any(|part| part == "..")
}

/// Whether a method of [`MOVES`] is named in the statement at `statement`,
/// before the chain at `chain` or after it: as a method, `.name`, or by a
/// path, `::name`, called or not. What stands in the chain itself, its
/// literals among it, is not read; and with no statement known, none is
/// named.
fn moved(source: &str, statement: Option<(u64, u64)>, chain: (u64, u64)) -> bool {
    let Some((start, end)) = statement else {
        return false;
    };
    let named = |text: &str, name: &str| {
        text.match_indices(name).any(|(at, found)| {
            let before = text.get(..at).unwrap_or_default().trim_end();
            let before = before.strip_suffix("r#").unwrap_or(before);
            let after = text.get(at + found.len()..).unwrap_or_default();
            let whole =
                !after.starts_with(|letter: char| letter.is_alphanumeric() || letter == '_');
            whole && (before.ends_with('.') || before.ends_with("::"))
        })
    };
    [slice(source, start, chain.0), slice(source, chain.1, end)]
        .iter()
        .any(|text| MOVES.iter().any(|name| named(text, name)))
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
