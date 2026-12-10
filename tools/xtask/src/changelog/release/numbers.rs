// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every place where the tree states one of its two numbers, and each of
//! those files with the numbers raised.
//!
//! The product's version is the program's ([`program`]): the hosts take it
//! from the workspace, and the Python package states it three times, in
//! `python/src/ordy/version.py` and twice in `python/pyproject.toml`, as
//! its own version and as the version of the program's distribution
//! ([`program::DISTRIBUTION`]) that it requires, each as Python's index
//! spells it ([`Version::python`]): an alpha's `-alpha.N` is `aN` there.
//! Every other crate of the workspace states `0.0.N` itself, with one N,
//! and so does each requirement of the workspace on a crate of its own:
//! under `[workspace.dependencies]` of the root's manifest, and in a
//! member's own tables of requirements, where one names a crate by its
//! `path` and a `version`. The tool states `0.0.0`, and is not raised. Only a crate under `crates/hosts/` takes the
//! workspace's version: any other that does would carry the product's.
//!
//! A release raises the product's version to its own and N by one, in every
//! one of those places and nowhere else: each text is replaced where it
//! lies, and every other byte of its file stays. The first release raises
//! nothing: it carries the numbers as the tree states them.

use std::collections::BTreeMap;

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::changelog::release::program::{self, DISTRIBUTION, MANIFEST, OWN, ROOT, value_at};
use crate::changelog::release::version::Version;
use crate::context::Context;
use crate::finding::Finding;
use crate::map::table::line_of;
use crate::stages::python::{MEMBER, PROJECT};
use crate::system::System;

/// The module of the Python package that states its version, from the
/// member's folder.
pub const MODULE: &str = "src/ordy/version.py";

/// What opens the line of [`MODULE`] that states the version, up to the
/// version's own text.
const STATES: &str = "VERSION: Final = \"";

/// What mends a crate that is not numbered as the page gives it.
const NUMBERED: &str = "Give the crate the `0.0.N` that the other crates state; a crate under `crates/hosts/` alone takes the workspace's version, with `version.workspace = true`.";

/// What mends the tool where it takes the workspace's version.
const TOOL_NUMBERED: &str = "State `version = \"0.0.0\"` in the tool's manifest: no release raises the tool's version, and a crate under `crates/hosts/` alone takes the workspace's.";

/// The folder of the hosts, from the root: the crates that are run or
/// loaded, which alone take the workspace's version.
const HOSTS: &str = "crates/hosts/";

/// The tables of a manifest that list its requirements, at its top or
/// under a target of `[target]`.
const REQUIRING: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

/// Names which of the two numbers a place states, and how it spells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Number {
    /// The product's version, as Cargo spells it.
    Product,
    /// The product's version, as Python's index spells it.
    Package,
    /// The `N` of `0.0.N`.
    Internal,
}

/// Holds one place where a number is stated: a file, and where the text
/// lies in it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Place {
    path: String,
    at: (usize, usize),
    number: Number,
}

/// Holds the numbers that the tree states, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Numbers {
    /// The product's version.
    pub product: Version,
    /// The manifest that states the product's version, from the root.
    pub home: String,
    /// The line of that manifest that states it, counted from 1.
    pub line: u32,
    /// The `N` that the internal crates state; none when no crate states one.
    pub internal: Option<u64>,
    places: Vec<Place>,
    texts: BTreeMap<String, String>,
}

impl Numbers {
    /// Returns each file that states a number, from the root, in the order
    /// of the paths.
    #[must_use]
    pub fn paths(&self) -> Vec<&str> {
        self.texts
            .keys()
            .filter(|path| self.places.iter().any(|place| place.path == **path))
            .map(String::as_str)
            .collect()
    }

    /// Returns each file that a release at `to` rewrites, with its text
    /// after it: the product's version raised to `to` and N raised by one,
    /// each where it is stated. A release at the version that the tree
    /// states rewrites nothing.
    #[must_use]
    pub fn raised(&self, to: Version) -> Vec<(String, String)> {
        if to == self.product {
            return Vec::new();
        }
        let product = (self.product.to_string(), to.to_string());
        let package = (self.product.python(), to.python());
        let internal = self.internal.map_or_else(
            || (String::new(), String::new()),
            |number| {
                (
                    format!("0.0.{number}"),
                    format!("0.0.{}", number.saturating_add(1)),
                )
            },
        );
        let mut files = Vec::new();
        for path in self.paths() {
            let Some(mut text) = self.texts.get(path).cloned() else {
                continue;
            };
            let mut places: Vec<&Place> = self
                .places
                .iter()
                .filter(|place| place.path == path)
                .collect();
            places.sort_by_key(|place| std::cmp::Reverse(place.at.0));
            for place in places {
                let (old, new) = match place.number {
                    Number::Product => &product,
                    Number::Package => &package,
                    Number::Internal => &internal,
                };
                let (start, end) = place.at;
                if let Some(stated) = text
                    .get(start..end)
                    .map(|stated| stated.replacen(old, new, 1))
                {
                    text.replace_range(start..end, &stated);
                }
            }
            files.push((path.to_owned(), text));
        }
        files
    }
}

/// Gathers the places and the faults of a tree's numbers.
struct Reader<'a> {
    read: &'a dyn Fn(&str) -> Option<String>,
    product: Version,
    places: Vec<Place>,
    texts: BTreeMap<String, String>,
    internal: Vec<(u64, String)>,
    faults: Vec<Finding>,
}

impl Reader<'_> {
    /// Returns the text of the file at `path`, read once; none when it does
    /// not read.
    fn text(&mut self, path: &str) -> Option<String> {
        if let Some(text) = self.texts.get(path) {
            return Some(text.clone());
        }
        let text = (self.read)(path)?;
        self.texts.insert(path.to_owned(), text.clone());
        Some(text)
    }

    /// Notes a text of `path` that should be `0.0.N`, or refuses it.
    fn internal(&mut self, path: &str, text: &str, stated: &str, at: (usize, usize)) {
        match Version::read(stated) {
            Some(version) if version.major == 0 && version.minor == 0 => {
                self.places.push(Place {
                    path: path.to_owned(),
                    at,
                    number: Number::Internal,
                });
                self.internal.push((version.patch, path.to_owned()));
            }
            Some(_) | None => self.faults.push(Finding::new(
                OWN,
                path,
                line_of(text, at.0),
                &format!(
                    "`{path}` states `{stated}` where a crate that is no host states `0.0.N`."
                ),
                NUMBERED,
            )),
        }
    }

    /// Refuses the crate at `path`, which takes the workspace's version and
    /// is no host; `fix` says what its manifest states in place of that.
    fn no_host(&mut self, path: &str, fix: &str) {
        self.faults.push(Finding::new(
            OWN,
            path,
            1,
            &format!(
                "`{path}` takes the workspace's version, which is the product's, and lies outside `{HOSTS}`."
            ),
            fix,
        ));
    }

    /// Reads the tool's manifest: the tool states its own version, which no
    /// release raises, and never takes the workspace's.
    fn tool(&mut self, path: &str) {
        if (self.read)(path).is_some_and(|text| program::inherits(&text)) {
            self.no_host(path, TOOL_NUMBERED);
        }
    }

    /// Reads the manifest of a member that is neither the program nor the
    /// tool: a host takes the workspace's version, and any other crate
    /// states `0.0.N` itself. A crate that does neither is refused, and so
    /// is one outside the hosts' folder that takes the workspace's version.
    fn member(&mut self, path: &str) {
        let Some(text) = self.text(path) else {
            return;
        };
        self.own(path, &text);
        if program::inherits(&text) {
            if !path.starts_with(HOSTS) {
                self.no_host(path, NUMBERED);
            }
            return;
        }
        let stated = DeTable::parse(&text).ok().and_then(|document| {
            let value = value_at(document.get_ref(), &["package", "version"])?;
            if let DeValue::String(stated) = value.get_ref() {
                Some((stated.to_string(), (value.span().start, value.span().end)))
            } else {
                None
            }
        });
        match stated {
            Some((stated, at)) => self.internal(path, &text, &stated, at),
            None => self.faults.push(Finding::new(
                OWN,
                path,
                1,
                &format!("`{path}` states no `version`, and does not take the workspace's."),
                NUMBERED,
            )),
        }
    }

    /// Notes each requirement on a crate of the workspace that `listed`, a
    /// table of requirements of the manifest at `path` whose text is
    /// `text`, holds: each entry that has a `path` and a `version`.
    fn listed(&mut self, path: &str, text: &str, listed: &DeTable<'_>) {
        for (_, requirement) in listed {
            let DeValue::Table(requirement) = requirement.get_ref() else {
                continue;
            };
            let (Some(_), Some(value)) = (
                value_at(requirement, &["path"]),
                value_at(requirement, &["version"]),
            ) else {
                continue;
            };
            if let DeValue::String(stated) = value.get_ref() {
                let span = value.span();
                self.internal(path, text, stated, (span.start, span.end));
            }
        }
    }

    /// Reads the requirements of the workspace on its own crates: each entry
    /// of `[workspace.dependencies]` that has a `path` and a `version`.
    fn requirements(&mut self) {
        let Some(text) = self.text(ROOT) else {
            return;
        };
        let Ok(document) = DeTable::parse(&text) else {
            return;
        };
        if let Some(DeValue::Table(listed)) =
            value_at(document.get_ref(), &["workspace", "dependencies"]).map(Spanned::get_ref)
        {
            self.listed(ROOT, &text, listed);
        }
    }

    /// Reads the requirements of the member at `path`, whose text is
    /// `text`, on the workspace's own crates: each entry of a table of
    /// [`REQUIRING`], at its top or under a target, that has a `path` and a
    /// `version`.
    fn own(&mut self, path: &str, text: &str) {
        let Ok(document) = DeTable::parse(text) else {
            return;
        };
        let top = document.get_ref();
        let mut tables = vec![top];
        if let Some(DeValue::Table(targets)) = value_at(top, &["target"]).map(Spanned::get_ref) {
            tables.extend(targets.iter().filter_map(|(_, target)| match target.get_ref() {
                DeValue::Table(target) => Some(target),
                _ => None,
            }));
        }
        for table in tables {
            for name in REQUIRING {
                if let Some(DeValue::Table(listed)) = value_at(table, &[name]).map(Spanned::get_ref)
                {
                    self.listed(path, text, listed);
                }
            }
        }
    }

    /// Notes the place of the Python package at `at` of `path`, which
    /// should state `expected`, the product's version as that place spells
    /// it in Python's way, between its quotes or without them, or refuses
    /// it.
    fn product(&mut self, path: &str, text: &str, at: Option<(usize, usize)>, expected: &str) {
        let stated = at
            .and_then(|(start, end)| text.get(start..end))
            .map(|stated| stated.trim_matches(['"', '\'']));
        if let (Some(at), true) = (at, stated == Some(expected)) {
            self.places.push(Place {
                path: path.to_owned(),
                at,
                number: Number::Package,
            });
        } else {
            self.faults.push(Finding::new(
                OWN,
                path,
                line_of(text, at.map_or(0, |(start, _)| start)),
                &format!(
                    "`{path}` does not state `{expected}`, and the program is at `{}`.",
                    self.product
                ),
                &format!(
                    "State the program's version in the three places of the Python package: `VERSION` of `{MEMBER}/{MODULE}`, and `version` and the requirement `{DISTRIBUTION}==` of `[project]` in `{MEMBER}/{PROJECT}`."
                ),
            ));
        }
    }

    /// Reads the three places where the Python package states the product's
    /// version, as Python's index spells it, in a tree that holds the
    /// member.
    fn package(&mut self) {
        let project = format!("{MEMBER}/{PROJECT}");
        let Some(text) = self.text(&project) else {
            return;
        };
        let product = self.product.python();
        let requirement = format!("{DISTRIBUTION}=={product}");
        let (version, required) = DeTable::parse(&text).map_or((None, None), |document| {
            let spanned = |keys: &[&str]| value_at(document.get_ref(), keys);
            let version = spanned(&["project", "version"])
                .map(|value| (value.span().start, value.span().end));
            let required = spanned(&["project", "dependencies"]).and_then(|value| {
                let DeValue::Array(required) = value.get_ref() else {
                    return None;
                };
                required
                    .iter()
                    .find(|one| {
                        matches!(one.get_ref(), DeValue::String(one) if one.starts_with(&format!("{DISTRIBUTION}==")))
                    })
                    .map(|one| (one.span().start, one.span().end))
            });
            (version, required)
        });
        self.product(&project, &text, version, &product);
        self.product(&project, &text, required, &requirement);
        let module = format!("{MEMBER}/{MODULE}");
        let Some(text) = self.text(&module) else {
            self.product(&module, "", None, &product);
            return;
        };
        let stated: Vec<usize> = text
            .match_indices(STATES)
            .filter(|(at, _)| {
                *at == 0 || text.get(..*at).is_some_and(|before| before.ends_with('\n'))
            })
            .map(|(at, _)| at + STATES.len())
            .collect();
        let at = match stated.as_slice() {
            [start] => text
                .get(*start..)
                .and_then(|rest| rest.find('"'))
                .map(|length| (*start, start + length)),
            _ => None,
        };
        self.product(&module, &text, at, &product);
    }
}

/// Returns the numbers of a tree whose crates, the program and the tool
/// left out, have the manifests `members`, and whose tool has the manifest
/// `tool`; `read` gives a file's text by its path from the root.
///
/// # Errors
///
/// Returns one `[release]` finding for each number that is not stated as
/// the page gives it: the program's version, a crate or a requirement that
/// states no `0.0.N`, two crates that state two, a crate outside the hosts'
/// folder that takes the workspace's version, or a place of the Python
/// package that does not state the program's version.
pub fn located(
    members: &[&str],
    tool: &str,
    read: &dyn Fn(&str) -> Option<String>,
) -> Result<Numbers, Vec<Finding>> {
    let stated = program::located(MANIFEST, read).map_err(|finding| vec![finding])?;
    let mut reader = Reader {
        read,
        product: stated.version,
        places: vec![Place {
            path: stated.path.clone(),
            at: stated.at,
            number: Number::Product,
        }],
        texts: BTreeMap::from([(stated.path.clone(), stated.text.clone())]),
        internal: Vec::new(),
        faults: Vec::new(),
    };
    reader.requirements();
    for member in members {
        reader.member(member);
    }
    reader.tool(tool);
    reader.package();
    let first = reader.internal.first().cloned();
    if let Some((number, path)) = &first
        && let Some((other, apart)) = reader.internal.iter().find(|(other, _)| other != number)
    {
        reader.faults.push(Finding::new(
            OWN,
            apart,
            1,
            &format!(
                "`{apart}` states `0.0.{other}`, and `{path}` states `0.0.{number}`: the crates that are no host state one N."
            ),
            "Give every crate that is no host, and every requirement on one by its path, under `[workspace.dependencies]` or in a member's own tables, the same `0.0.N`.",
        ));
    }
    if reader.faults.is_empty() {
        Ok(Numbers {
            product: stated.version,
            line: line_of(&stated.text, stated.at.0),
            home: stated.path,
            internal: first.map(|(number, _)| number),
            places: reader.places,
            texts: reader.texts,
        })
    } else {
        Err(reader.faults)
    }
}

/// Returns the numbers that the tree of `context` states.
///
/// # Errors
///
/// Returns what [`located`] returns.
pub fn read(context: &Context, system: &dyn System) -> Result<Numbers, Vec<Finding>> {
    let tool = format!("{}/Cargo.toml", context.home);
    let members: Vec<&str> = context
        .packages
        .iter()
        .map(|package| package.manifest.as_str())
        .filter(|path| *path != MANIFEST && *path != tool)
        .collect();
    located(&members, &tool, &|path| {
        system.read(&context.root.join(path)).ok()
    })
}

#[cfg(test)]
mod tests;
