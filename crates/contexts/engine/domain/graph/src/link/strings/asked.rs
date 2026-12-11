// SPDX-License-Identifier: MIT OR Apache-2.0
//! The dotted names that a file asks for by its strings, its calls that name modules and its declarations, read from its facts and its module name alone (2.69 to 2.75 and 2.83 to 2.86 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use facts::{Anchor, Call, Callee, Facts, Imported, Values};

use super::super::hop::{MainGuard, standing};
use super::super::names::{Named, writable};
use super::super::statement::asked;
use crate::edge::Loads;
use crate::name::first_part;

/// The word of ordy's own declarations: `ordy` of `# ordy: loads(a.b)`.
pub(super) const TOOL: &str = "ordy";

/// The verb of a declaration of loads.
pub(super) const LOADS: &str = "loads";

/// How a file asks for a dotted name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum By {
    /// A string literal, or a known value of a folded string (2.70).
    String,
    /// The start of a folded string whose value is open: the name, and
    /// every file under the package that it names (2.71).
    Open,
    /// A declaration of loads, which lists the name (2.73).
    Declared,
    /// The start of the names that a call listing modules gives: the
    /// package, and every file under it (2.84).
    Discovery,
}

/// One dotted name that a file asks for: how, at which hop word, and on
/// which line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Ask {
    /// The name, as the file gives it.
    pub(super) name: String,
    /// How the file asks for it.
    pub(super) by: By,
    /// The hop word of where it is written.
    pub(super) loads: Loads,
    /// The line on which it is written.
    pub(super) line: Option<NonZeroU32>,
}

/// What a file asks for: the names, and each declaration of ordy's own of
/// another verb, by that verb and its line (2.75).
#[derive(Debug, Default)]
pub(super) struct Asks {
    /// The names.
    pub(super) names: Vec<Ask>,
    /// The declarations of another verb.
    pub(super) other: Vec<(String, Option<NonZeroU32>)>,
}

/// Returns whether `name` is a dotted name that an import statement can
/// write: one part or more, joined by dots, each an identifier and no
/// keyword (1.9).
pub(super) fn dotted(name: &str) -> bool {
    name.split('.').all(writable)
}

/// Returns the name that `anchor` gives a string of the file of `facts`,
/// whose module name is `named`: its module name; its package, none for a
/// module at the top, whose package is the empty text; or the name of the
/// module that an import binds, as it writes it (2.69). None where the
/// file has no module name, or the import binds no module.
fn anchored(anchor: Anchor, facts: &Facts, named: Option<&Named<'_>>) -> Option<String> {
    match anchor {
        Anchor::Module => named.map(Named::module),
        Anchor::Package => named.and_then(Named::package).map(|parts| parts.join(".")),
        Anchor::Imported(at) => {
            let import = facts.imports.get(usize::try_from(at).ok()?)?;
            match &import.imported {
                Imported::Module {
                    module,
                    alias: Some(_),
                } => Some(module.clone()),
                Imported::Module {
                    module,
                    alias: None,
                } => Some(first_part(module).to_owned()),
                Imported::Name { .. } => asked(&import.imported, named).ok().map(|it| it.name),
                Imported::Star { .. } => None,
            }
        }
    }
}

/// Returns the names that `call` asks for, its value read after `start`,
/// the name that its anchor gives, or the empty text (2.83 to 2.85): a
/// call that lists modules asks for the package that each name that it
/// gives starts with, the part of its start before the last dot, and every
/// file under it; one that imports a module asks for each known name, the
/// module of `patch`'s target, its target but for its last part, and of
/// `resolve_name`'s the part before a `:`, and for an open value the
/// package that its start names, as an open folded string does.
fn called(call: &Call, start: &str) -> Vec<(String, By)> {
    let lists = matches!(call.callee, Callee::WalkPackages | Callee::IterModules);
    let package = |name: &str| name.rsplit_once('.').map(|(parts, _)| parts.to_owned());
    let module = |name: String| -> Option<String> {
        match call.callee {
            Callee::Patch => package(&name),
            Callee::ResolveName => Some(
                name.split_once(':')
                    .map_or(name.clone(), |(module, _)| module.to_owned()),
            ),
            Callee::WalkPackages
            | Callee::IterModules
            | Callee::ImportModule
            | Callee::Import
            | Callee::ImportOrSkip
            | Callee::FindSpec
            | Callee::Program
            | Callee::Pytest => Some(name),
        }
    };
    match &call.value {
        Values::Known(strings) if lists => strings
            .iter()
            .filter_map(|string| package(&format!("{start}{string}")))
            .map(|name| (name, By::Discovery))
            .collect(),
        Values::Known(strings) => strings
            .iter()
            .filter_map(|string| module(format!("{start}{string}")))
            .map(|name| (name, By::String))
            .collect(),
        Values::Open { prefix, .. } => {
            let by = if lists { By::Discovery } else { By::Open };
            package(&format!("{start}{prefix}"))
                .map(|name| (name, by))
                .into_iter()
                .collect()
        }
    }
}

/// Returns what the file of `facts`, whose module name is `named`, asks
/// for: each string literal; each known value of a folded string, after
/// the name that its anchor gives; for a folded string whose value is
/// open, the parts of its start, anchor and prefix, before the last dot;
/// what each call that names modules asks for (`called`);
/// each at the hop word of where it stands, read as a statement's is,
/// with no lazy import (2.6), and on its line; and each name that a
/// declaration of loads lists, at import and on the line of its `#`.
pub(super) fn asks(facts: &Facts, named: Option<&Named<'_>>) -> Asks {
    let mut asks = Asks::default();
    let loads = |within: Option<u32>| {
        let main = if facts.in_main_guard(within) {
            MainGuard::Within
        } else {
            MainGuard::Outside
        };
        standing(&facts.within(within), main)
    };
    for literal in &facts.strings {
        asks.names.push(Ask {
            name: literal.text.clone(),
            by: By::String,
            loads: loads(literal.within),
            line: Some(literal.place.line),
        });
    }
    for folded in &facts.folded {
        let start = match folded.start {
            None => Some(String::new()),
            Some(anchor) => anchored(anchor, facts, named),
        };
        let Some(start) = start else {
            continue;
        };
        let (loads, line) = (loads(folded.within), Some(folded.place.line));
        let mut ask = |name: String, by| {
            asks.names.push(Ask {
                name,
                by,
                loads,
                line,
            });
        };
        match &folded.value {
            Values::Known(strings) => {
                for string in strings {
                    ask(format!("{start}{string}"), By::String);
                }
            }
            Values::Open { prefix, .. } => {
                let open = format!("{start}{prefix}");
                if let Some((parts, _)) = open.rsplit_once('.') {
                    ask(parts.to_owned(), By::Open);
                }
            }
        }
    }
    for call in &facts.calls {
        let start = match call.start {
            None => Some(String::new()),
            Some(anchor) => anchored(anchor, facts, named),
        };
        let Some(start) = start else {
            continue;
        };
        let (loads, line) = (loads(call.within), Some(call.place.line));
        asks.names
            .extend(called(call, &start).into_iter().map(|(name, by)| Ask {
                name,
                by,
                loads,
                line,
            }));
    }
    for pragma in facts.pragmas.iter().filter(|pragma| pragma.tool == TOOL) {
        let line = Some(pragma.place.line);
        if pragma.verb == LOADS {
            let declared = pragma.arguments.iter().map(|argument| Ask {
                name: argument.clone(),
                by: By::Declared,
                loads: Loads::AtImport,
                line,
            });
            asks.names.extend(declared);
        } else {
            asks.other.push((pragma.verb.clone(), line));
        }
    }
    asks
}
