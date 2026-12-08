// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `protected` contract read into forbids of naming: one for each protected module, from every file of the universe outside it and outside the allowed importers (4.5 of `docs/spec/compat.md`).

use graph::Role;
use rules::Forbids;

use super::{Paired, Session, Side, expanded, forbid, union};
use crate::contract::Protected;
use crate::modules::{Modules, Scope};

/// Returns the forbids of `form`, the contract `id`.
///
/// # Errors
///
/// Why the contract is not judged, in grimp's words: a protected module
/// named without a wildcard that the graph does not hold, an external
/// package among them where none is read or no file imports it; and so an
/// allowed importer, read as a package.
pub(super) fn rules<R: Role>(
    modules: &Modules<'_, '_, R>,
    session: &Session,
    id: &str,
    form: &Protected,
) -> Result<Vec<Paired>, String> {
    let scope = form.scope;
    let absent = |name: &str| !modules.holds(name) && modules.external(name).is_none();
    let unheld = form
        .allowed
        .iter()
        .filter(|expression| scope == Scope::Package && !expression.is_wild())
        .chain(
            form.modules
                .iter()
                .filter(|expression| !expression.is_wild()),
        )
        .find(|expression| absent(&expression.0));
    if let Some(expression) = unheld {
        return Err(format!("\"{}\" not present in the graph.", expression.0));
    }
    let allowed: Vec<String> = expanded(modules, &form.allowed)
        .iter()
        .filter_map(|name| modules.text(name, scope))
        .collect();
    let universe = &session.text;
    let mut rules = Vec::new();
    let mut protected: Vec<String> = Vec::new();
    for expression in &form.modules {
        for name in modules.expand(expression) {
            if !protected.contains(&name) {
                protected.push(name);
            }
        }
    }
    protected.sort();
    for name in protected {
        let text = match modules.external(&name) {
            Some(_) if !modules.holds(&name) => format!("ext:{name}"),
            Some(_) | None => match modules.text(&name, scope) {
                Some(text) => text,
                None => continue,
            },
        };
        let mut from = format!("({universe}) except {text}");
        if let Some(allowed) = union(&allowed) {
            from = format!("({from}) except {allowed}");
        }
        let rule = forbid(
            session,
            format!("{id}/{name}"),
            (&from, &text, None),
            Forbids::Naming,
        )?;
        rules.push(Paired {
            rule,
            importer: Side::Own,
            imported: Side::Among(vec![(name, scope)]),
        });
    }
    Ok(rules)
}
