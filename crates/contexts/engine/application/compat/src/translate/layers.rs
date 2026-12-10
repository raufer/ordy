// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `layers` or an `independence` contract read into forbids: one for each element of a layer in each container, to the elements above it and to its siblings in an independent layer, avoiding every other element, as import-linter's routes step through none; and an exhaustive contract's children that no layer declares (4.3 and 4.4 of `docs/spec/compat.md`).

use std::collections::BTreeSet;

use graph::Role;
use rules::Forbids;

use super::{Paired, Session, Side, absent, expanded, forbid, union, within};
use crate::contract::{Independence, Layers};
use crate::fields::{Layer, Tail};
use crate::modules::{Modules, Scope};

/// One element of a layer in one container.
struct Element {
    /// The place of its layer, the highest first.
    layer: usize,
    /// Whether its layer's elements may not import each other.
    independent: bool,
    /// Its module.
    name: String,
    /// Its selector's text.
    text: String,
}

/// Returns the forbids of `form`, the contract `id`, and, where it is
/// exhaustive, the children of its containers that it leaves undeclared.
///
/// # Errors
///
/// Why the contract is not judged: a container outside the root packages,
/// a layer that is not optional and that the codebase does not hold, a
/// container of an exhaustive contract that the graph does not hold, in
/// grimp's words, or a module in two layers, as grimp refuses it, in that
/// order.
pub(super) fn layered<R: Role>(
    modules: &Modules<'_, '_, R>,
    session: &Session,
    id: &str,
    form: &Layers,
) -> Result<(Vec<Paired>, Vec<String>), String> {
    let containers = expanded(modules, &form.containers);
    let tails: Vec<&Tail> = form.stack.iter().flat_map(|layer| &layer.tails).collect();
    for container in &containers {
        if !session.roots.iter().any(|root| within(container, root)) {
            return Err(outside(container, &session.roots));
        }
        for tail in tails.iter().filter(|tail| !tail.optional) {
            let name = format!("{container}.{}", tail.name);
            if !modules.holds(&name) {
                return Err(format!(
                    "Missing layer in container '{container}': module {name} does not exist."
                ));
            }
        }
    }
    if form.containers.is_empty() {
        for tail in tails.iter().filter(|tail| !tail.optional) {
            if !modules.holds(&tail.name) {
                return Err(format!(
                    "Missing layer '{0}': module {0} does not exist.",
                    tail.name
                ));
            }
        }
    }
    let undeclared = if form.exhaustive {
        left_undeclared(modules, &containers, form)?
    } else {
        Vec::new()
    };
    if let Some(why) = twice(&tails) {
        return Err(why);
    }
    let homes: Vec<Option<&str>> = if form.containers.is_empty() {
        vec![None]
    } else {
        containers
            .iter()
            .map(|container| Some(container.as_str()))
            .collect()
    };
    let mut rules = Vec::new();
    for home in homes {
        let label = home.map_or_else(|| id.to_owned(), |home| format!("{id}/{home}"));
        rules.extend(of_elements(modules, session, &label, home, &form.stack)?);
    }
    Ok((rules, undeclared))
}

/// Returns the children of `containers` that `form` leaves undeclared, in
/// the order of their names, as import-linter's `_get_undeclared_modules`
/// finds them: a module that the codebase holds one part below a
/// container, as grimp's `find_children` gives it, whose last part is
/// neither the name of an element of a layer, as the layer writes it, nor
/// one of the contract's `exhaustive_ignores`.
///
/// # Errors
///
/// A container that the graph holds no module of, in grimp's words, as
/// grimp's `find_children` refuses it.
fn left_undeclared<R: Role>(
    modules: &Modules<'_, '_, R>,
    containers: &[String],
    form: &Layers,
) -> Result<Vec<String>, String> {
    let declared: BTreeSet<&str> = form
        .stack
        .iter()
        .flat_map(|layer| &layer.tails)
        .map(|tail| tail.name.as_str())
        .chain(form.exhaustive_ignores.iter().map(String::as_str))
        .collect();
    let mut undeclared = BTreeSet::new();
    for container in containers {
        if !modules.holds(container) {
            return Err(format!("\"{container}\" not present in the graph."));
        }
        for child in modules.children(container) {
            let last = child.rsplit('.').next().unwrap_or_default();
            if !declared.contains(last) {
                undeclared.insert(child);
            }
        }
    }
    Ok(undeclared.into_iter().collect())
}

/// Returns the forbids of `form`, the contract `id`: its modules one
/// independent layer.
///
/// # Errors
///
/// Why the contract is not judged: a module that the codebase does not
/// hold.
pub(super) fn independent<R: Role>(
    modules: &Modules<'_, '_, R>,
    session: &Session,
    id: &str,
    form: &Independence,
) -> Result<Vec<Paired>, String> {
    let names = expanded(modules, &form.modules);
    if let Some(why) = absent(modules, &names) {
        return Err(why);
    }
    let layer = Layer {
        tails: names
            .into_iter()
            .map(|name| Tail {
                name,
                optional: false,
            })
            .collect(),
        independent: true,
    };
    of_elements(modules, session, id, None, &[layer])
}

/// Returns why `tails` may not be layers, in grimp's words, where a module
/// stands in more than one of them; none where none does.
fn twice(tails: &[&Tail]) -> Option<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut twice = std::collections::BTreeSet::new();
    for tail in tails {
        if !seen.insert(tail.name.as_str()) {
            twice.insert(tail.name.as_str());
        }
    }
    (!twice.is_empty()).then(|| {
        let listed: Vec<String> = twice.iter().map(|name| format!("'{name}'")).collect();
        format!(
            "Modules can only belong to one layer, but the following appear in more than one: {}.",
            listed.join(", ")
        )
    })
}

/// Returns why `container` may not hold layers, in import-linter's words.
fn outside(container: &str, roots: &[String]) -> String {
    match roots {
        [root] => format!(
            "Invalid container '{container}': a container must either be a subpackage of {root}, or {root} itself."
        ),
        _ => format!(
            "Invalid container '{container}': a container must either be a root package, or a subpackage of one of them. (The root packages are: {}.)",
            roots.join(", ")
        ),
    }
}

/// Returns the forbids of `layers` in `home`, the container, or the
/// codebase where it is none, each id under `label`.
///
/// # Errors
///
/// Why a selector is refused.
fn of_elements<R: Role>(
    modules: &Modules<'_, '_, R>,
    session: &Session,
    label: &str,
    home: Option<&str>,
    layers: &[Layer],
) -> Result<Vec<Paired>, String> {
    let mut elements: Vec<Element> = Vec::new();
    for (at, layer) in layers.iter().enumerate() {
        for tail in &layer.tails {
            let name =
                home.map_or_else(|| tail.name.clone(), |home| format!("{home}.{}", tail.name));
            let Some(text) = modules.text(&name, Scope::Package) else {
                continue;
            };
            if elements.iter().any(|held| held.name == name) {
                continue;
            }
            elements.push(Element {
                layer: at,
                independent: layer.independent,
                name,
                text,
            });
        }
    }
    let mut rules = Vec::new();
    for element in &elements {
        let higher: Vec<&Element> = elements
            .iter()
            .filter(|other| {
                other.layer < element.layer
                    || (other.layer == element.layer
                        && element.independent
                        && other.name != element.name)
            })
            .collect();
        let texts = |held: &[&Element]| {
            union(
                &held
                    .iter()
                    .map(|other| other.text.clone())
                    .collect::<Vec<_>>(),
            )
        };
        let Some(to) = texts(&higher) else {
            continue;
        };
        let others: Vec<&Element> = elements
            .iter()
            .filter(|other| other.name != element.name)
            .collect();
        let avoiding = texts(&others);
        let rule = forbid(
            session,
            format!("{label}/{}", element.name),
            (&element.text, &to, avoiding.as_deref()),
            Forbids::Reaching,
        )?;
        rules.push(Paired {
            rule,
            importer: Side::Among(vec![(element.name.clone(), Scope::Package)]),
            imported: Side::Among(
                higher
                    .iter()
                    .map(|other| (other.name.clone(), Scope::Package))
                    .collect(),
            ),
        });
    }
    Ok(rules)
}
