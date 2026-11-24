// SPDX-License-Identifier: MIT OR Apache-2.0
//! `GUIDE-001`: every link, path, code name and lint id that a guide names
//! resolves, none leads outside the repository, and every hub is reached
//! from the root hub by links.
//!
//! A guide is a hub, a skill's index or reference, a pattern or a rule card
//! ([`roster`](crate::stages::guides::roster)), and each is read the same
//! way, as are the project's own files at the top that the roster names. A link is any that Markdown reads, an image's too, and a link
//! definition that no link uses is judged like one ([`markdown`]). It is
//! resolved from its guide's folder, as a renderer does, or from the top
//! when it opens with `/`, without its anchor and its query; one with a
//! scheme, or to an anchor of its own page, is not judged. A code span
//! claims a path when it holds a `/` and its first part names a file or a
//! folder at the top or beside the guide, or when it starts `./` or `../`;
//! it is tried beside the guide, then from the top. A span that holds `#`,
//! `...`, `…`, `<` or `*` is an example and claims none, and nothing inside
//! a code block is read, so that a guide may show a path that is not there.
//! A code span names code when it is a path of Rust names whose first is a
//! crate of the workspace, by its library's name or by its word, such as
//! `cli::answer` or `ordy_formats::Output`: its last name resolves when
//! the crate's sources define an item of that name, wherever it is exported
//! from. A lint id resolves when the tool's table of lints holds it
//! ([`lints`]), and a word of no family of the fixed list there is no lint
//! id. A hub is reached by a link that renders, and never by a definition
//! that no link uses. What a guide names after the words `held by`, a test,
//! another function or a lint of the workspace, is read by [`held`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::context::Context;
use crate::finding::Finding;
use crate::lints;
use crate::map::workspace::word;
use crate::stages::guides::roster::{Guide, Kind};
use crate::stages::guides::tree::{Tree, hub_folder, hub_path};
use crate::stages::guides::{Scope, markdown};
use crate::system::System;

pub mod held;

/// The lint's id.
pub const LINT: &str = "GUIDE-001";

/// What a span that claims a path never holds.
const NOT_IN_A_PATH: &[char] = &[
    '<', '>', '*', '{', '}', '$', '|', '=', '?', ',', ';', '(', ')', '[', ']', '"', '\'', ':', ' ',
    '#', '…',
];

/// Names what a link or a code span claims of the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Claim {
    /// Nothing that this lint judges.
    Nothing,
    /// A place above the repository's top.
    Outside,
    /// A file or a folder at one of these paths from the top, nearest first.
    Paths(Vec<String>),
}

/// Names what makes a claim, as its finding says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Made {
    /// A link or an image.
    Link,
    /// A code span.
    Path,
}

/// Returns `GUIDE-001`'s findings over the hubs that `scope` judges, and
/// over each of `others`, the guides that are no hub.
#[must_use]
pub fn findings(
    tree: &Tree,
    scope: &Scope,
    others: &[Guide],
    context: &Context,
    system: &dyn System,
) -> Vec<Finding> {
    let mut found = Vec::new();
    let mut sources = BTreeMap::new();
    // The functions and the lints of the tree, read once, when a guide
    // first names what holds a rule.
    let mut holders = None;
    let hubs = tree
        .hubs
        .iter()
        .filter(|(folder, _)| scope.covers(folder))
        .map(|(folder, text)| Guide::hub(&hub_path(folder), text));
    for guide in hubs.chain(others.iter().cloned()) {
        found.extend(named(tree, context, system, &guide, &mut sources));
        let asked = held::named(&guide.text, guide.options());
        if !asked.is_empty() {
            let names = holders.get_or_insert_with(|| held::Names::read(tree, context, system));
            found.extend(held::unmet(&guide.path, &asked, names));
        }
    }
    found.extend(
        unreached(tree)
            .into_iter()
            .filter(|folder| scope.covers(folder))
            .map(|folder| {
                Finding::new(
                    LINT,
                    &hub_path(&folder),
                    1,
                    "No chain of links from the root hub reaches this hub, so an agent reading down from the root never meets it",
                    "Link it from the hub of the folder above: in that hub's generated map, which `cargo xtask gen` writes once the map's markers are there, or in its `## Pointers`",
                )
            }),
    );
    found
}

/// The findings of what one guide names: its links, its paths, its code
/// names and its lint ids. `sources` holds the text of each crate read so
/// far, by its folder.
fn named(
    tree: &Tree,
    context: &Context,
    system: &dyn System,
    guide: &Guide,
    sources: &mut BTreeMap<String, String>,
) -> Vec<Finding> {
    let mut found = Vec::new();
    let (path, folder) = (guide.path.as_str(), guide.folder());
    let noun = match guide.kind {
        Kind::Hub => "a hub",
        Kind::Index | Kind::Reference | Kind::Pattern | Kind::Card => "a guide",
        Kind::TopFile => "a file at the top",
    };
    let page = markdown::read_with(&guide.text, guide.options());
    let exists = |at: &String| tree.exists(context, system, at);
    for (line, target) in page.links.iter().chain(&page.definitions) {
        let claim = link(folder, target);
        found.extend(unmet(
            path,
            *line,
            (Made::Link, noun),
            target,
            &claim,
            exists,
        ));
    }
    for (line, span) in &page.spans {
        let claim = claimed(tree, folder, span);
        found.extend(unmet(path, *line, (Made::Path, noun), span, &claim, exists));
        let Some((home, item)) = code_name(context, span) else {
            continue;
        };
        let text = sources
            .entry(home.clone())
            .or_insert_with(|| crate_text(tree, context, system, &home));
        if !defines(text, item) {
            found.push(Finding::new(
                LINT,
                path,
                *line,
                &format!("The code name `{span}` names nothing: no source of `{home}/src/` defines `{item}`"),
                "Name the item as the code spells it, or remove the line when the thing is gone",
            ));
        }
    }
    for (line, id) in &page.ids {
        if lints::of_a_family(id) && !lints::holds(id) {
            found.push(Finding::new(
                LINT,
                path,
                *line,
                &format!("`{id}` names no lint: the table of the lints that the tool holds, `{}/{}`, has no such id", context.home, lints::PATH),
                "Name the lint that holds the rule, or remove the id and keep the rule",
            ));
        }
    }
    found
}

/// Returns the path, from the top, that a link of a guide in `folder`
/// leads to; `None` for a link that claims no path of the repository.
#[must_use]
pub fn led(folder: &str, target: &str) -> Option<String> {
    match link(folder, target) {
        Claim::Paths(paths) => paths.into_iter().next(),
        Claim::Nothing | Claim::Outside => None,
    }
}

/// The finding of a claim that does not hold, made at `line` of the guide at
/// `path` by the link or the code span `written`; `made` says which, and
/// what the guide is called; `exists` says whether a path from the top is a
/// file or a folder of the tree.
fn unmet(
    path: &str,
    line: u32,
    made: (Made, &str),
    written: &str,
    claim: &Claim,
    exists: impl Fn(&String) -> bool,
) -> Option<Finding> {
    let (kind, noun) = made;
    let (what, verb, fix) = match kind {
        Made::Link => (
            "link",
            "leads to",
            "Point the link at the present path of what it names, or remove the line when the thing is gone",
        ),
        Made::Path => (
            "path",
            "names",
            "Name the present path of what it means, or remove the line when the thing is gone",
        ),
    };
    match claim {
        Claim::Nothing => None,
        Claim::Outside => Some(Finding::new(
            LINT,
            path,
            line,
            &format!(
                "The {what} `{written}` climbs above the repository's top, and {noun} names nothing outside the repository"
            ),
            "Name a file or a folder of the repository, or remove the line",
        )),
        Claim::Paths(paths) if paths.iter().any(exists) => None,
        Claim::Paths(paths) => Some(Finding::new(
            LINT,
            path,
            line,
            &format!(
                "The {what} `{written}` {verb} nothing: no file or folder is at `{}`",
                paths.join("` or `")
            ),
            fix,
        )),
    }
}

/// The folder of the crate that a code span names, and the last name of
/// the span, when the span is a path of Rust names that starts with a crate
/// of the workspace, by its library's name (`ordy_formats`) or by its word
/// (`formats`), as the workspace's own code names it.
fn code_name<'s>(context: &Context, span: &'s str) -> Option<(String, &'s str)> {
    let token = span.trim().trim_end_matches("()");
    let names: Vec<&str> = token.split("::").collect();
    let rust = |name: &str| {
        name.chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    };
    let (first, item) = (names.first()?, names.last()?);
    if names.len() < 2 || !names.iter().all(|name| rust(name)) {
        return None;
    }
    context
        .packages
        .iter()
        .find(|package| {
            let names = [package.name.as_str(), word(&package.name)];
            names.iter().any(|name| name.replace('-', "_") == *first)
        })
        .and_then(|package| package.manifest.strip_suffix("/Cargo.toml"))
        .map(|home| (home.to_owned(), *item))
}

/// The text of every Rust file under the crate's `src/`, joined.
fn crate_text(tree: &Tree, context: &Context, system: &dyn System, home: &str) -> String {
    let sources = format!("{home}/src/");
    tree.entries
        .iter()
        .filter(|path| {
            path.starts_with(&sources)
                && Path::new(path.as_str())
                    .extension()
                    .is_some_and(|extension| extension == "rs")
        })
        .filter_map(|path| system.read(&context.root.join(path)).ok())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether `text` defines an item named `item`: a function, a type, a
/// trait, a constant, a static, a `mod` or a macro, or a variant.
fn defines(text: &str, item: &str) -> bool {
    const KINDS: [&str; 9] = [
        "fn ",
        "struct ",
        "enum ",
        "trait ",
        "const ",
        "static ",
        "type ",
        "mod ",
        "macro_rules! ",
    ];
    text.lines().map(str::trim_start).any(|line| {
        let unqualified = line
            .trim_start_matches("pub ")
            .trim_start_matches("pub(crate) ");
        let named = |rest: &str| {
            rest.strip_prefix(item).is_some_and(|after| {
                !after.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
            })
        };
        KINDS.iter().any(|kind| {
            unqualified
                .trim_start_matches("const ")
                .strip_prefix(kind)
                .is_some_and(named)
                || unqualified.strip_prefix(kind).is_some_and(named)
        }) || (item.starts_with(|c: char| c.is_ascii_uppercase())
            && line
                .strip_prefix(item)
                .is_some_and(|after| after.starts_with([',', '(', ' ', '{'])))
    })
}

/// What a link of the hub in `folder` claims: the path from the top that
/// its destination names, without its anchor and its query, read from the
/// top when it opens with `/`.
fn link(folder: &str, target: &str) -> Claim {
    let file = target.split(['#', '?']).next().unwrap_or_default();
    if file.is_empty() || target.contains("://") || target.starts_with("mailto:") {
        return Claim::Nothing;
    }
    let from = if file.starts_with('/') { "" } else { folder };
    joined(from, file).map_or(Claim::Outside, |path| Claim::Paths(vec![path]))
}

/// What a code span of the hub in `folder` claims: the paths from the top
/// that it may mean, nearest first.
fn claimed(tree: &Tree, folder: &str, span: &str) -> Claim {
    let token = span.trim().trim_end_matches(['.', ',', ';', ':']);
    if token.is_empty()
        || token.starts_with(['-', '/', '~'])
        || token.contains(NOT_IN_A_PATH)
        || token.contains("...")
    {
        return Claim::Nothing;
    }
    if token.starts_with("./") || token.starts_with("../") {
        return joined(folder, token).map_or(Claim::Outside, |path| Claim::Paths(vec![path]));
    }
    let Some((first, _)) = token.split_once('/') else {
        return Claim::Nothing;
    };
    let beside = joined(folder, first).is_some_and(|near| tree.entries.contains(&near));
    if !beside && !tree.entries.contains(first) {
        return Claim::Nothing;
    }
    let mut candidates: Vec<String> = joined(folder, token).into_iter().collect();
    if let Some(rooted) = joined("", token).filter(|rooted| !candidates.contains(rooted)) {
        candidates.push(rooted);
    }
    if candidates.is_empty() {
        Claim::Outside
    } else {
        Claim::Paths(candidates)
    }
}

/// `path` read from the hub in `folder`, from the top, its `.` and `..`
/// resolved; `None` when it leaves the repository.
fn joined(folder: &str, path: &str) -> Option<String> {
    let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    let folder_like = path.ends_with('/');
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    let mut out = parts.join("/");
    if folder_like && !out.is_empty() {
        out.push('/');
    }
    Some(out)
}

/// The folders of the hubs that no chain of links from the root hub reaches.
fn unreached(tree: &Tree) -> Vec<String> {
    if !tree.hubs.contains_key("") {
        return Vec::new();
    }
    let mut reached = BTreeSet::from([String::new()]);
    let mut next = vec![String::new()];
    while let Some(folder) = next.pop() {
        let Some(text) = tree.hubs.get(&folder) else {
            continue;
        };
        for (_, target) in markdown::read(text).links {
            let Claim::Paths(paths) = link(&folder, &target) else {
                continue;
            };
            for to in paths.iter().filter_map(|path| hub_folder(path)) {
                if tree.hubs.contains_key(to) && reached.insert(to.to_owned()) {
                    next.push(to.to_owned());
                }
            }
        }
    }
    tree.hubs
        .keys()
        .filter(|folder| !reached.contains(*folder))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests;
