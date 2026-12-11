// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the pin varies a drawn file's lists of lazy modules, so that they change in every way that linking reads.

use std::num::NonZeroU32;

use facts::{Change, Extent, Facts, Guard, Imported, Names, Place};

/// Varies the lists of lazy modules of `facts` by its turn `turn`: a file
/// with none is given one that sets the modules that its import statements
/// name, the first list names them too, and then it is extended, set a
/// second time, guarded, written after the imports, removed from or
/// deleted, or left, in turn; every other list is set in part.
pub(super) fn lazy_lists(facts: &mut Facts, turn: usize) {
    let modules = facts
        .imports
        .iter()
        .filter_map(|import| match &import.imported {
            Imported::Module { module, .. } => Some(module.clone()),
            Imported::Name { .. } | Imported::Star { .. } => None,
        });
    let modules: Vec<String> = modules.collect();
    if facts.lazy_modules.is_empty() {
        facts.lazy_modules.push(Names {
            place: Place {
                line: NonZeroU32::MIN,
                column: NonZeroU32::MIN,
            },
            guards: Vec::new(),
            change: Change::Sets,
            names: Vec::new(),
            extent: Extent::Whole,
        });
    }
    let second = facts.lazy_modules.first().cloned();
    if let Some(first) = facts.lazy_modules.first_mut() {
        first.names.extend(modules);
        match turn % 6 {
            1 => first.change = Change::Extends,
            3 => first.guards = vec![Guard::If],
            5 if turn % 12 == 5 => first.change = Change::Removes,
            5 => first.change = Change::Deletes,
            _ => {}
        }
    }
    if let Some(second) = second.filter(|_| turn % 6 == 2) {
        facts.lazy_modules.push(Names {
            change: Change::Sets,
            ..second
        });
    }
    for list in &mut facts.lazy_modules {
        if turn % 6 == 4 {
            list.place.line = NonZeroU32::MIN.saturating_add(9);
        }
        if turn.is_multiple_of(2) {
            list.extent = Extent::Partial;
        }
    }
}
