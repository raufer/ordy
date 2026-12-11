// SPDX-License-Identifier: MIT OR Apache-2.0
//! The calls that load a module whose name the file does not work out, read from its facts alone (2.86 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use facts::{Call, Callee, Facts, Values};

use super::asked::{LOADS, TOOL};

/// One call that loads a module whose name its file does not work out:
/// what is called, as written, and the line that it starts on.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unresolved {
    /// What is called, as written, or the callee's own name where what is
    /// called is no chain of names.
    pub called: String,
    /// The line that the call starts on.
    pub line: NonZeroU32,
}

/// Returns the name of `callee`'s function, as `CPython` 3.15, `unittest.mock`
/// and pytest name it.
const fn name(callee: Callee) -> &'static str {
    match callee {
        Callee::WalkPackages => "walk_packages",
        Callee::IterModules => "iter_modules",
        Callee::ImportModule => "import_module",
        Callee::Import => "__import__",
        Callee::ImportOrSkip => "importorskip",
        Callee::FindSpec => "find_spec",
        Callee::ResolveName => "resolve_name",
        Callee::Patch => "patch",
        Callee::Program => "python",
        Callee::Pytest => "pytest",
    }
}

/// Returns whether the value of `call` names the modules that it loads, as
/// far as linking reads it: after an anchor, any value; else each known
/// name not relative, which starts with no dot, or an open value whose
/// start holds a dot, whose package linking reads.
fn worked_out(call: &Call) -> bool {
    if call.start.is_some() {
        return true;
    }
    match &call.value {
        Values::Known(strings) => strings.iter().all(|string| !string.starts_with('.')),
        Values::Open { prefix, .. } => !prefix.starts_with('.') && prefix.contains('.'),
    }
}

/// Returns the calls of `facts` that load a module whose name the file
/// does not work out, in the order of where they start (2.86): each call
/// that imports a module, or that `walk_packages` makes to list modules,
/// which imports each package that it finds, whose value is not worked
/// out, unless a declaration of loads, `# ordy: loads(...)`, stands on a
/// line that the call is written on, which says what it loads. A call of
/// `iter_modules` imports nothing.
#[must_use]
pub fn unresolved(facts: &Facts) -> Vec<Unresolved> {
    let declared: Vec<NonZeroU32> = facts
        .pragmas
        .iter()
        .filter(|pragma| pragma.tool == TOOL && pragma.verb == LOADS)
        .map(|pragma| pragma.place.line)
        .collect();
    facts
        .calls
        .iter()
        .filter(|call| call.callee != Callee::IterModules && !worked_out(call))
        .filter(|call| {
            !declared
                .iter()
                .any(|line| (call.place.line..=call.last).contains(line))
        })
        .map(|call| Unresolved {
            called: call
                .called
                .clone()
                .unwrap_or_else(|| name(call.callee).to_owned()),
            line: call.place.line,
        })
        .collect()
}
