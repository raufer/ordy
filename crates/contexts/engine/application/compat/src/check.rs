// SPDX-License-Identifier: MIT OR Apache-2.0
//! Contracts checked on one graph: each read into rules, every rule judged at once with its contract's cut, and each breach named by the pair of modules that it stands under in import-linter's terms (5.1 and 5.2 of `docs/spec/compat.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Certainty, Cut, Graph, Head, Node, Role, View};
use rules::{Breach, Forbidden, Member, Proof, judge_all_without};

use crate::contract::{Contract, made};
use crate::modules::{Modules, package_of};
use crate::nominate::Imports;
use crate::options::Options;
use crate::report::{Checked, Pair, Report, Verdict};
use crate::table::{Reader, Table, built};
use crate::translate::{Paired, Session, Side, Translated, translated, within};

/// Returns the contracts of `options` checked on the graph of grimp 3.20's
/// modules, read from `graph`, whose roots are the folders `folders`, in
/// the order that stands for Python's path.
///
/// # Errors
///
/// Why no contract is checked, as import-linter stops: no root package
/// named, or one that is a module, that the path does not hold, or that
/// stands in a regular package.
pub fn check<R: Role>(
    graph: &Graph<'_, R>,
    folders: &[String],
    options: &Options,
) -> Result<Report, String> {
    let roots = options.roots();
    let table = Table::of(graph, folders, &roots)?;
    let reader = Reader {
        table: &table,
        roots: &roots,
        external: options.says("include_external_packages"),
    };
    let snapshot = built(graph, &reader)?;
    check_modules(&Graph::<Head>::of(&snapshot), options)
}

/// Returns the contracts of `options` checked on `graph`, whose files are
/// grimp's modules already, as a graph recorded from grimp holds them.
///
/// # Errors
///
/// Why no contract is checked, as import-linter stops: no root package
/// named, or one that the graph does not hold.
pub fn check_modules<R: Role>(graph: &Graph<'_, R>, options: &Options) -> Result<Report, String> {
    let roots = options.roots();
    let modules = Modules::of(graph, &roots);
    let external = options.says("include_external_packages");
    let excluded = options.says("exclude_type_checking_imports");
    let session = Session::of(&modules, roots, (external, excluded))?;
    let custom = options.custom();
    let contracts: Vec<Contract> = options
        .contracts
        .iter()
        .map(|declared| made(declared, &custom))
        .collect();
    Ok(checked(&modules, &session, &contracts))
}

/// Returns the modules on `side` that `node` is of.
fn named<R: Role>(modules: &Modules<'_, '_, R>, side: &Side, node: Node<R>) -> Vec<String> {
    let graph = modules.graph();
    match (side, node) {
        (Side::Own, Node::File(file)) => {
            modules.name(file).map(str::to_owned).into_iter().collect()
        }
        (Side::Own, Node::External(package)) => graph
            .external_name(package)
            .map(str::to_owned)
            .into_iter()
            .collect(),
        (Side::Among(names), Node::File(file)) => names
            .iter()
            .filter(|(name, scope)| modules.of_module(file, name, *scope))
            .map(|(name, _)| name.clone())
            .collect(),
        (Side::Among(names), Node::External(package)) => {
            let Some(package) = graph.external_name(package) else {
                return Vec::new();
            };
            names
                .iter()
                .filter(|(name, _)| package_of(package, name))
                .map(|(name, _)| name.clone())
                .collect()
        }
    }
}

/// Returns the node that a breach's member or reached file names.
fn node<R: Role>(modules: &Modules<'_, '_, R>, breach: &Breach<R>) -> Option<(Node<R>, Node<R>)> {
    let graph = modules.graph();
    let rules::Identity::Forbid {
        member, reached, ..
    } = &breach.identity
    else {
        return None;
    };
    let member = match member {
        Member::File(path) => Node::File(graph.file(path)?),
        Member::Unit(_) => return None,
    };
    let reached = match reached {
        Forbidden::File(path) => Node::File(graph.file(path)?),
        Forbidden::Package(name) => Node::External(graph.external(name)?),
        Forbidden::Missing(_) => return None,
    };
    Some((member, reached))
}

/// Returns a breach's chain, by its modules.
fn chain<R: Role>(modules: &Modules<'_, '_, R>, proof: &Proof<R>) -> Vec<String> {
    let graph = modules.graph();
    let name = |node: Node<R>| -> String {
        match node {
            Node::File(file) => modules.name(file).unwrap_or_default().to_owned(),
            Node::External(package) => graph.external_name(package).unwrap_or_default().to_owned(),
        }
    };
    match proof {
        Proof::Chain(witness) => std::iter::once(witness.start)
            .chain(witness.hops.iter().filter_map(graph::Hop::to))
            .map(name)
            .collect(),
        Proof::Hop(hop) => std::iter::once(Node::File(hop.from()))
            .chain(hop.to())
            .map(name)
            .collect(),
        Proof::Cycle { there, .. } => std::iter::once(there.start)
            .chain(there.hops.iter().filter_map(graph::Hop::to))
            .map(name)
            .collect(),
    }
}

/// The pairs of modules that a contract's breaches stand under, each with
/// its chains.
type Found = BTreeMap<(String, String), BTreeSet<Vec<String>>>;

/// Returns the pairs that `breaches` of `paired` stand under, with their
/// chains, merged into `pairs`.
fn pairs_of<R: Role>(
    modules: &Modules<'_, '_, R>,
    paired: &Paired,
    breaches: &[Breach<R>],
    pairs: &mut Found,
) {
    for breach in breaches {
        let Some((member, reached)) = node(modules, breach) else {
            continue;
        };
        let chain = chain(modules, &breach.proof);
        for importer in named(modules, &paired.importer, member) {
            for imported in named(modules, &paired.imported, reached) {
                pairs
                    .entry((importer.clone(), imported))
                    .or_default()
                    .insert(chain.clone());
            }
        }
    }
}

/// Returns the pairs that each contract of `read` is broken by, every rule
/// judged at once with its contract's cut, and the contracts of which a
/// rule is unbound.
fn judged<R: Role>(
    modules: &Modules<'_, '_, R>,
    read: &[Translated<R>],
) -> (Vec<Found>, BTreeSet<usize>) {
    let mut rules = Vec::new();
    let mut cuts: Vec<Cut<R>> = Vec::new();
    let mut owner: Vec<(usize, &Paired)> = Vec::new();
    for (at, translated) in read.iter().enumerate() {
        if let Translated::Rules {
            rules: paired, cut, ..
        } = translated
        {
            for one in paired {
                rules.push(one.rule.clone());
                cuts.push(cut.clone());
                owner.push((at, one));
            }
        }
    }
    let judged = judge_all_without(modules.graph(), &rules, &cuts);
    let mut found: Vec<Found> = vec![BTreeMap::new(); read.len()];
    let mut unbound: BTreeSet<usize> = BTreeSet::new();
    for ((at, one), judgment) in owner.into_iter().zip(judged) {
        match (judgment, found.get_mut(at)) {
            (Ok(judgment), Some(pairs)) => pairs_of(modules, one, &judgment.breaches, pairs),
            (Ok(_), None) => {}
            (Err(_), _) => {
                unbound.insert(at);
            }
        }
    }
    (found, unbound)
}

/// Returns `contract` checked: `translated`, what it is read into, with
/// the pairs `found` of its rules, `unbound` where one of them is; `whole`
/// is the imports of `view`, which a contract with no ignored import
/// nominates from, so that they are gathered once.
fn one<R: Role>(
    modules: &Modules<'_, '_, R>,
    (view, whole): (&View<'_, R>, &Imports),
    (contract, translated): (&Contract, Translated<R>),
    (found, unbound): (Found, bool),
) -> Checked {
    let mut checked = Checked {
        id: contract.id.clone(),
        name: contract.name.clone(),
        kind: contract.kind.clone(),
        verdict: Verdict::Kept,
        pairs: Vec::new(),
        cycles: Vec::new(),
        undeclared: Vec::new(),
        ignored: 0,
        warnings: Vec::new(),
    };
    match translated {
        Translated::NotJudged(why) => checked.verdict = Verdict::NotJudged(why),
        Translated::Rules {
            ignored,
            warnings,
            undeclared,
            ..
        } => {
            checked.ignored = ignored;
            checked.warnings = warnings;
            checked.undeclared = undeclared;
            checked.pairs = found
                .into_iter()
                .map(|((importer, imported), chains)| Pair {
                    importer,
                    imported,
                    chains: chains.into_iter().collect(),
                })
                .collect();
            if unbound {
                checked.verdict = Verdict::NotJudged(
                    "a rule that it is read into names its own member".to_owned(),
                );
            } else if !checked.pairs.is_empty() || !checked.undeclared.is_empty() {
                checked.verdict = Verdict::Broken;
            }
        }
        Translated::Siblings {
            packages,
            cut,
            ignored,
            warnings,
        } => {
            checked.ignored = ignored;
            checked.warnings = warnings;
            let cut_imports =
                (!cut.is_empty()).then(|| Imports::of(modules, &view.clone().without(&cut)));
            let imports = cut_imports.as_ref().unwrap_or(whole);
            checked.cycles = packages
                .iter()
                .flat_map(|package| imports.nominated(package, &modules.children(package)))
                .collect();
            checked.cycles.sort();
            if !checked.cycles.is_empty() {
                checked.verdict = Verdict::Broken;
            }
        }
    }
    checked
}

/// Returns each id that two contracts or more of `contracts` are given,
/// in order.
fn twice(contracts: &[Checked]) -> Vec<String> {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for checked in contracts {
        *seen.entry(checked.id.as_str()).or_default() += 1;
    }
    seen.into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|(id, _)| id.to_owned())
        .collect()
}

/// Returns `contracts` checked on the graph of `modules`, read in
/// `session`.
#[must_use]
pub(crate) fn checked<R: Role>(
    modules: &Modules<'_, '_, R>,
    session: &Session,
    contracts: &[Contract],
) -> Report {
    let graph = modules.graph();
    let read: Vec<Translated<R>> = contracts
        .iter()
        .map(|contract| translated(modules, session, contract))
        .collect();
    let (found, unbound) = judged(modules, &read);
    let view = graph.view(Certainty::Possible, &session.followed);
    let whole = Imports::of(modules, &view);
    let contracts: Vec<Checked> = contracts
        .iter()
        .zip(read)
        .zip(found)
        .enumerate()
        .map(|(at, ((contract, translated), found))| {
            one(
                modules,
                (&view, &whole),
                (contract, translated),
                (found, unbound.contains(&at)),
            )
        })
        .collect();
    let files = graph
        .files()
        .filter(|file| {
            modules
                .name(*file)
                .is_some_and(|name| session.roots.iter().any(|root| within(name, root)))
        })
        .count();
    let twice = twice(&contracts);
    Report {
        files,
        dependencies: whole.count(),
        contracts,
        twice,
    }
}
