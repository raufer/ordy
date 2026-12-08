// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `forbidden` contract read into forbids: one from its source modules to its forbidden modules, or one for each pair of them where some pair overlaps, as import-linter skips such a pair (4.2 of `docs/spec/compat.md`).

use graph::Role;
use rules::Forbids;

use super::{Paired, Session, Side, absent, expanded, forbid, union, within};
use crate::contract::Forbidden;
use crate::modules::{Modules, Scope};

/// A module, by its name and its selector's text.
type Named = (String, String);

/// Returns whether import-linter skips the pair of `source` and
/// `forbidden`: the same module, or, as packages, one in the other.
fn overlap(source: &str, forbidden: &str, scope: Scope) -> bool {
    source == forbidden
        || (scope == Scope::Package && (within(source, forbidden) || within(forbidden, source)))
}

/// Returns the forbidden modules of `forbidden` outside the root packages.
///
/// # Errors
///
/// As import-linter refuses them: where the session does not include
/// external packages, or where one is below an external package's top.
fn outside<'f>(session: &Session, forbidden: &'f [String]) -> Result<Vec<&'f String>, String> {
    let outside: Vec<&String> = forbidden
        .iter()
        .filter(|name| !session.roots.iter().any(|root| within(name, root)))
        .collect();
    if !outside.is_empty() && !session.external {
        return Err("The top level configuration must have include_external_packages=True when there are external forbidden modules.".to_owned());
    }
    if let Some(dotted) = outside.iter().find(|name| name.contains('.')) {
        return Err(format!(
            "Invalid forbidden module {dotted}: subpackages of external packages are not valid."
        ));
    }
    Ok(outside)
}

/// Returns the forbids of `form`, the contract `id`.
///
/// # Errors
///
/// Why the contract is not judged, as import-linter refuses it: a source
/// module that the codebase does not hold, or a forbidden module outside
/// the root packages where the session does not include external
/// packages, or below an external package's top.
pub(super) fn rules<R: Role>(
    modules: &Modules<'_, '_, R>,
    session: &Session,
    id: &str,
    form: &Forbidden,
) -> Result<Vec<Paired>, String> {
    let sources = expanded(modules, &form.sources);
    let forbidden = expanded(modules, &form.targets);
    if let Some(why) = absent(modules, &sources) {
        return Err(why);
    }
    let outside = outside(session, &forbidden)?;
    let scope = form.scope;
    let text = |name: &str| -> Option<String> {
        if outside.iter().any(|held| *held == name) {
            return modules.external(name).map(|_| format!("ext:{name}"));
        }
        modules.text(name, scope)
    };
    let present: Vec<Named> = forbidden
        .iter()
        .filter_map(|name| Some((name.clone(), text(name)?)))
        .collect();
    let from: Vec<Named> = sources
        .iter()
        .filter_map(|name| Some((name.clone(), modules.text(name, scope)?)))
        .collect();
    let forbids = if form.indirect {
        Forbids::Naming
    } else {
        Forbids::Reaching
    };
    let pairs: Vec<(&Named, &Named)> = from
        .iter()
        .flat_map(|source| present.iter().map(move |target| (source, target)))
        .collect();
    let overlapping = pairs
        .iter()
        .any(|(source, target)| overlap(&source.0, &target.0, scope));
    let side = |names: &[&Named]| {
        Side::Among(
            names
                .iter()
                .map(|(name, _)| (name.clone(), scope))
                .collect(),
        )
    };
    if !overlapping {
        let froms: Vec<&Named> = from.iter().collect();
        let tos: Vec<&Named> = present.iter().collect();
        let texts = |held: &[&Named]| {
            union(
                &held
                    .iter()
                    .map(|(_, text)| text.clone())
                    .collect::<Vec<_>>(),
            )
        };
        let (Some(subject), Some(to)) = (texts(&froms), texts(&tos)) else {
            return Ok(Vec::new());
        };
        let rule = forbid(session, id.to_owned(), (&subject, &to, None), forbids)?;
        return Ok(vec![Paired {
            rule,
            importer: side(&froms),
            imported: side(&tos),
        }]);
    }
    let mut rules = Vec::new();
    for (source, target) in pairs {
        if overlap(&source.0, &target.0, scope) {
            continue;
        }
        let rule = forbid(
            session,
            format!("{id}/{}/{}", source.0, target.0),
            (&source.1, &target.1, None),
            forbids,
        )?;
        rules.push(Paired {
            rule,
            importer: side(&[source]),
            imported: side(&[target]),
        });
    }
    Ok(rules)
}
