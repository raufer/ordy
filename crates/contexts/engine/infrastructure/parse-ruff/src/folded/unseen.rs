// SPDX-License-Identifier: MIT OR Apache-2.0
//! What lets a file bind names where its text does not say, as the walk
//! of `gather.rs` meets it, read by its name or its chain of attributes.
//!
//! The names of the module's scope and of a class's body may be bound so by
//! a star import, a statement that is not read, and a read of `globals`,
//! `locals`, `vars`, `exec` or `eval`, bare or as an attribute of
//! `builtins` (or `__builtins__`), save a call of `exec` or `eval` that
//! gives the code a namespace built in place (`expressions.rs`); by
//! `sys.modules`, which reaches the module itself; and by a function's
//! `__globals__` or a frame's `f_globals`, read on any object. A frame's
//! `f_locals` may bind every scope's names: a function's too. `sys` and
//! `builtins` are also each name that an import of the module binds, and
//! an import of `sys.modules`, or of one of those five from `builtins`, is
//! itself such a write.

use std::collections::HashSet;

use super::scopes::Unseen;

/// The names that, called or read, may bind a module's names where the
/// text does not say.
const WRITERS: [&str; 5] = ["eval", "exec", "globals", "locals", "vars"];

/// The module whose attribute is read, as a chain of attributes names it.
#[derive(Clone, Copy)]
enum Through {
    /// `sys`, whose `modules` holds the module itself.
    System,
    /// `builtins`, whose writers are the bare names'.
    Builtins,
}

/// What lets a file bind names unseen, met so far.
#[derive(Default)]
pub(super) struct Writes<'a> {
    /// Which names may be bound so, by what was met for certain.
    unseen: Option<Unseen>,
    /// The names that an import binds to `sys`.
    systems: HashSet<&'a str>,
    /// The names that an import binds to `builtins`.
    builtins: HashSet<&'a str>,
    /// Each name whose attribute was read, where the attribute writes
    /// through the module that the name may be.
    reached: Vec<(&'a str, Through)>,
}

impl<'a> Writes<'a> {
    /// Keeps that the file may bind names that `unseen` names.
    pub(super) fn may(&mut self, unseen: Unseen) {
        self.unseen = self.unseen.max(Some(unseen));
    }

    /// Keeps the read of the bare name `name`.
    pub(super) fn name(&mut self, name: &str) {
        if WRITERS.contains(&name) {
            self.may(Unseen::Namespaces);
        }
    }

    /// Keeps the read of the attribute `attribute`, of the name `owner`
    /// where it is read on a name.
    pub(super) fn attribute(&mut self, owner: Option<&'a str>, attribute: &str) {
        match attribute {
            "f_locals" => self.may(Unseen::Every),
            "f_globals" | "__globals__" => self.may(Unseen::Namespaces),
            "modules" => self
                .reached
                .extend(owner.map(|owner| (owner, Through::System))),
            _ if WRITERS.contains(&attribute) => {
                self.reached
                    .extend(owner.map(|owner| (owner, Through::Builtins)));
            }
            _ => {}
        }
    }

    /// Keeps an import of `module` that binds `bound`.
    pub(super) fn import(&mut self, module: &str, bound: &'a str) {
        match (module, bound) {
            ("sys", _) | (_, "sys") => {
                self.systems.insert(bound);
            }
            ("builtins", _) | (_, "builtins") => {
                self.builtins.insert(bound);
            }
            _ => {}
        }
    }

    /// Keeps an import of `name` from the module `module`.
    pub(super) fn import_from(&mut self, module: &str, name: &str) {
        let writes = match module {
            "sys" => name == "modules",
            "builtins" => WRITERS.contains(&name),
            _ => false,
        };
        if writes {
            self.may(Unseen::Namespaces);
        }
    }

    /// Returns which names the file may bind unseen, all being met.
    pub(super) fn settled(&self) -> Unseen {
        let reached = self.reached.iter().any(|(owner, through)| match through {
            Through::System => *owner == "sys" || self.systems.contains(owner),
            Through::Builtins => {
                matches!(*owner, "builtins" | "__builtins__") || self.builtins.contains(owner)
            }
        });
        let reached = reached.then_some(Unseen::Namespaces);
        self.unseen.max(reached).unwrap_or(Unseen::Nothing)
    }
}
