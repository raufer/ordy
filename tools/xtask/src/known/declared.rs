// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which file a `mod <name>;` names, and which files a change leaves with no
//! `mod` line that stands: their tests are no longer compiled, though no
//! line of them changed.
//!
//! **The file of a declared `mod`** is `<name>.rs` or `<name>/mod.rs`. It
//! lies beside the declaring file when that is `mod.rs`, `lib.rs` or
//! `main.rs`, or a target's root: by its place in its crate (`build.rs`, a
//! file of `tests/`, `benches/`, `examples/` or `src/bin/`), or as the
//! source that `cargo metadata` gives a target, as a library's `[lib] path`
//! names it; else in the folder of the declaring file's own name, or beside
//! it when that folder holds neither. A `#[path]` names the one file, from
//! the declaring file's folder.
//!
//! **A line is taken away** when the change removes it, puts it under a skip
//! that the base does not hold, or deletes the file that holds it. The file
//! it named is left without a line unless a file of the change still
//! declares it: one that the base holds and that is not itself left without
//! a line, or one that the change adds and that is a target's root, is
//! declared by such a file, or takes the place of a file that the change
//! deletes, `name.rs` for `name/mod.rs` or the reverse, while that file is
//! not itself left without a line. So a root of tests that is renamed out of
//! its place takes the files it declares with it, a library's root renamed
//! with its `[lib] path` keeps them, and a `mod.rs` renamed to the file of
//! its folder's name keeps them too. Every file left without a line takes
//! the files it declares in turn.
//!
//! **Only a line in the file itself counts,** on both sides: a line of the
//! base is matched with the lines of the change that stand in the file
//! itself, so one moved into a `mod` with a body, or into a function's body,
//! is taken away, and a nested line declares nothing here.
//!
//! **A file where cargo runs no test declares nothing of its own:**
//! `build.rs`, and a file of `examples/` or `benches/`, whose tests cargo
//! does not run unless a manifest says so. Such a file counts only when a
//! file that counts declares it.
//!
//! **What this does not read** is a file that the change does not touch. A
//! file left without a line here may still be declared by one, so a finding
//! says that its tests "may not be compiled".

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::context::Context;
use crate::finding::Outcome;
use crate::known::facts::{Declared, Facts};
use crate::known::reader::Reader;

/// Holds the folder of each crate of the workspace and the source of each
/// target that cargo builds, by which a file is a target's root or not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Roots {
    folders: Vec<String>,
    sources: Vec<String>,
}

impl Roots {
    /// Returns the crates' folders and the targets' sources that the
    /// context names, as `cargo metadata` gave them.
    #[must_use]
    pub fn new(context: &Context) -> Self {
        Self {
            sources: context
                .packages
                .iter()
                .flat_map(|package| &package.built)
                .map(|built| built.source.clone())
                .collect(),
            folders: context
                .packages
                .iter()
                .map(|package| {
                    package
                        .manifest
                        .trim_end_matches("Cargo.toml")
                        .trim_end_matches('/')
                        .to_owned()
                })
                .collect(),
        }
    }

    /// The place of the file at `path` in the crate nearest to it; none when
    /// no crate holds it.
    fn place<'a>(&self, path: &'a str) -> Option<&'a str> {
        self.folders
            .iter()
            .filter_map(|folder| {
                if folder.is_empty() {
                    Some(path)
                } else {
                    path.strip_prefix(folder.as_str())?.strip_prefix('/')
                }
            })
            .min_by_key(|inner| inner.len())
    }

    /// Returns whether cargo runs no test of the file at `path` by default,
    /// by its place in its crate: `build.rs`, and a file of `examples/` or
    /// `benches/`.
    #[must_use]
    pub fn untested(&self, path: &str) -> bool {
        self.place(path).is_some_and(|inner| {
            inner == "build.rs" || inner.starts_with("examples/") || inner.starts_with("benches/")
        })
    }

    /// Returns whether the file at `path` is a target's root: a target's
    /// source as cargo names it, or a root by its place in its crate,
    /// `src/lib.rs`, `src/main.rs`, `build.rs`, or `<name>.rs` or
    /// `<name>/main.rs` in `tests/`, `benches/`, `examples/` or `src/bin/`.
    #[must_use]
    pub fn is_root(&self, path: &str) -> bool {
        if self.sources.iter().any(|source| source == path) {
            return true;
        }
        let Some(inner) = self.place(path) else {
            return false;
        };
        if matches!(inner, "src/lib.rs" | "src/main.rs" | "build.rs") {
            return true;
        }
        ["tests/", "benches/", "examples/", "src/bin/"]
            .iter()
            .filter_map(|place| inner.strip_prefix(place))
            .any(|rest| match rest.split_once('/') {
                None => holds_rust(rest),
                Some((_, file)) => file == "main.rs",
            })
    }
}

/// Whether a file of this name is a Rust source.
fn holds_rust(name: &str) -> bool {
    std::path::Path::new(name)
        .extension()
        .is_some_and(|extension| extension == "rs")
}

/// Names how a change takes a `mod` line away.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Taken {
    /// The change removes the line from its file.
    Removed,
    /// The change deletes the file that holds the line.
    Deleted,
    /// The change puts the line under this skip.
    Skipped(String),
}

/// Holds a `mod` line that a change takes away: its name, the file that
/// held it, and how it was taken.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unhooked {
    /// The `mod`'s name.
    pub name: String,
    /// The file that declares it, or declared it.
    pub parent: String,
    /// How the change takes the line away.
    pub how: Taken,
}

/// The first skip of `now` that `was` does not hold.
#[must_use]
pub fn gained(was: &[String], now: &[String]) -> Option<String> {
    now.iter().find(|skip| !was.contains(skip)).cloned()
}

/// Returns the files that `declared` may name when `parent` declares it, in
/// groups: the first group that holds a file is the place. A group is the
/// one file that its `#[path]` names, or `<name>.rs` and `<name>/mod.rs` in
/// one folder.
#[must_use]
pub fn places(roots: &Roots, parent: &str, declared: &Declared) -> Vec<Vec<String>> {
    let (folder, file) = parent.rsplit_once('/').unwrap_or(("", parent));
    let under = |folder: &str, rest: &str| {
        let mut parts: Vec<&str> = Vec::new();
        for part in folder.split('/').chain(rest.split('/')) {
            match part {
                "" | "." => {}
                ".." => drop(parts.pop()),
                part => parts.push(part),
            }
        }
        parts.join("/")
    };
    if let Some(path) = &declared.path {
        return vec![vec![under(folder, path)]];
    }
    let name = &declared.name;
    let pair = |folder: &str| {
        vec![
            under(folder, &format!("{name}.rs")),
            under(folder, &format!("{name}/mod.rs")),
        ]
    };
    if matches!(file, "mod.rs" | "lib.rs" | "main.rs") || roots.is_root(parent) {
        return vec![pair(folder)];
    }
    let own = under(folder, file.strip_suffix(".rs").unwrap_or(file));
    vec![pair(&own), pair(folder)]
}

/// Returns each `mod <name>;` of `base` that `head` removes or puts under a
/// skip that the base does not hold. A `mod` is matched by its name and its
/// `#[path]`, two of one name in their order, among the lines that stand in
/// the file itself: a nested one is not followed, and matches none.
#[must_use]
pub fn unhooked(parent: &str, base: &Facts, head: &Facts) -> Vec<(Declared, Unhooked)> {
    let mut left: Vec<&Declared> = head
        .declared
        .iter()
        .filter(|now| !now.nested)
        .rev()
        .collect();
    let mut found = Vec::new();
    for was in base.declared.iter().filter(|was| !was.nested) {
        let at = left
            .iter()
            .rposition(|now| now.name == was.name && now.path == was.path);
        let how = match at.map(|at| left.remove(at)) {
            None => Taken::Removed,
            Some(now) => match gained(&was.skips, &now.skips) {
                None => continue,
                Some(skip) => Taken::Skipped(skip),
            },
        };
        let line = Unhooked {
            name: was.name.clone(),
            parent: parent.to_owned(),
            how,
        };
        found.push((was.clone(), line));
    }
    found
}

/// Returns each file that the change leaves with no `mod` line that stands,
/// with the line that it lost, the files it declares in turn among them.
/// `head` holds the facts of the change's side of each changed file that the
/// base holds, and `deleted` the files that the change deletes.
///
/// # Errors
///
/// Returns the failure of git or of ast-grep, when a file cannot be read.
pub fn orphaned(
    reader: &mut Reader<'_>,
    roots: &Roots,
    head: &BTreeMap<String, Facts>,
    deleted: &[&str],
) -> Result<BTreeMap<String, Unhooked>, Outcome> {
    let mut lines = Vec::new();
    for (path, base) in &reader.base {
        if deleted.contains(&path.as_str()) {
            lines.extend(base.declared.iter().filter(|was| !was.nested).map(|was| {
                let line = Unhooked {
                    name: was.name.clone(),
                    parent: path.clone(),
                    how: Taken::Deleted,
                };
                (was.clone(), line)
            }));
        } else if let Some(now) = head.get(path) {
            lines.extend(unhooked(path, base, now));
        }
    }
    if lines.is_empty() {
        return Ok(BTreeMap::new());
    }
    let mut sides = Sides {
        modified: head.keys().cloned().collect(),
        heads: head.clone(),
        deleted,
    };
    sides.heads.extend(reader.added()?);
    let mut barred = BTreeSet::new();
    loop {
        let kept = kept(reader, roots, &sides, &barred);
        let dead = follow(reader, roots, &lines, &kept)?;
        let before = barred.len();
        barred.extend(dead.keys().cloned());
        if barred.len() == before {
            return Ok(dead);
        }
    }
}

/// Holds the change's side of the files it touches: the facts of each file
/// that stands, those that the base holds too, and the files it deletes.
struct Sides<'a> {
    heads: BTreeMap<String, Facts>,
    modified: BTreeSet<String>,
    deleted: &'a [&'a str],
}

/// The file that the same `mod` line names in its other form: `name/mod.rs`
/// for `name.rs`, and the reverse.
fn twin(path: &str) -> Option<String> {
    match path.strip_suffix("/mod.rs") {
        Some(folder) => Some(format!("{folder}.rs")),
        None => path
            .strip_suffix(".rs")
            .map(|stem| format!("{stem}/mod.rs")),
    }
}

/// The files that a file of the change still declares. The lines that count
/// are those of the files that the base holds, of the roots that the change
/// adds, of the files that take a deleted file's place, and of the files
/// added under one of these; none of `barred`, the files left without a
/// line so far, counts, nor a file that takes the place of one, nor of
/// itself a file where cargo runs no test.
fn kept(
    reader: &Reader<'_>,
    roots: &Roots,
    sides: &Sides<'_>,
    barred: &BTreeSet<String>,
) -> BTreeSet<String> {
    let replaced = |path: &str| {
        twin(path).filter(|twin| sides.deleted.contains(&twin.as_str()) && !barred.contains(twin))
    };
    let mut alive: BTreeSet<String> = sides
        .heads
        .keys()
        .filter(|path| !barred.contains(*path) && !roots.untested(path))
        .filter(|path| {
            sides.modified.contains(*path) || roots.is_root(path) || replaced(path).is_some()
        })
        .cloned()
        .collect();
    let mut kept = BTreeSet::new();
    let mut work: Vec<String> = alive.iter().cloned().collect();
    while let Some(parent) = work.pop() {
        // A file that takes a deleted file's place is held to that file's lines.
        let before = replaced(&parent).unwrap_or_else(|| parent.clone());
        let was = reader.base.get(&before);
        let now = sides.heads.get(&parent);
        let lines = now.map_or(&[][..], |facts| &facts.declared);
        for line in lines.iter().filter(|line| !line.nested) {
            let held = was
                .and_then(|facts| {
                    let same = |was: &&Declared| {
                        !was.nested && was.name == line.name && was.path == line.path
                    };
                    facts.declared.iter().find(same)
                })
                .map_or(&[][..], |before| &before.skips);
            if gained(held, &line.skips).is_some() {
                continue;
            }
            let place = places(roots, &parent, line)
                .into_iter()
                .map(|group| group.into_iter().filter(|file| reader.exists(file)))
                .map(Iterator::collect::<Vec<String>>)
                .find(|group| !group.is_empty());
            for file in place.unwrap_or_default() {
                kept.insert(file.clone());
                if sides.heads.contains_key(&file)
                    && !barred.contains(&file)
                    && alive.insert(file.clone())
                {
                    work.push(file);
                }
            }
        }
    }
    kept
}

/// Each file that `lines` named and that `kept` does not hold, read at the
/// base, and each file that such a file declares in turn, with the line that
/// the first of them lost.
fn follow(
    reader: &mut Reader<'_>,
    roots: &Roots,
    lines: &[(Declared, Unhooked)],
    kept: &BTreeSet<String>,
) -> Result<BTreeMap<String, Unhooked>, Outcome> {
    let mut dead = BTreeMap::new();
    let mut work: VecDeque<(String, Declared, Unhooked)> = lines
        .iter()
        .map(|(declared, line)| (line.parent.clone(), declared.clone(), line.clone()))
        .collect();
    while let Some((parent, declared, line)) = work.pop_front() {
        let mut place = Vec::new();
        for group in places(roots, &parent, &declared) {
            place = reader.at_base(&group)?;
            if !place.is_empty() {
                break;
            }
        }
        for file in place {
            if kept.contains(&file) || dead.contains_key(&file) {
                continue;
            }
            dead.insert(file.clone(), line.clone());
            let facts = reader.base.get(&file).cloned().unwrap_or_default();
            let inner = facts.declared.into_iter().filter(|inner| !inner.nested);
            work.extend(inner.map(|inner| (file.clone(), inner, line.clone())));
        }
    }
    Ok(dead)
}

#[cfg(test)]
mod tests;
