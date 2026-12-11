// SPDX-License-Identifier: MIT OR Apache-2.0
//! Contracts checked on one graph: each read into rules, every rule judged at once with its contract's cut, each breach named by the pair of modules that it stands under in import-linter's terms, and each pair's chains, which share no import (5.1 and 5.2 of `docs/spec/compat.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Certainty, Cut, FileId, Graph, Head, Hop, Node, Role, Set, Signs, View, Witness};
use rules::{Breach, Forbidden, Forbids, Form, Member, Proof, judge_all_without};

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

/// Returns the nodes of `witness`, in order.
fn nodes<R: Role>(witness: &Witness<R>) -> Vec<Node<R>> {
    std::iter::once(witness.start)
        .chain(witness.hops.iter().filter_map(Hop::to))
        .collect()
}

/// Returns `nodes` by their modules.
fn names<R: Role>(modules: &Modules<'_, '_, R>, nodes: &[Node<R>]) -> Vec<String> {
    let graph = modules.graph();
    nodes
        .iter()
        .map(|node| match *node {
            Node::File(file) => modules.name(file).unwrap_or_default().to_owned(),
            Node::External(package) => graph.external_name(package).unwrap_or_default().to_owned(),
        })
        .collect()
}

/// Returns a breach's chain, by its modules.
fn chain<R: Role>(modules: &Modules<'_, '_, R>, proof: &Proof<R>) -> Vec<String> {
    match proof {
        Proof::Chain(witness) => names(modules, &nodes(witness)),
        Proof::Hop(hop) => {
            let nodes: Vec<Node<R>> = std::iter::once(Node::File(hop.from()))
                .chain(hop.to())
                .collect();
            names(modules, &nodes)
        }
        Proof::Cycle { there, .. } => names(modules, &nodes(there)),
    }
}

/// Returns the chains of one pair that share no import, each by its nodes
/// (5.1 of `docs/spec/compat.md`): on `view` without the edges of `cut`, the
/// shortest route from a file of `from` to a node of `to` that takes no step
/// in `avoided`, and of the shortest the first, by the order of their nodes;
/// then the same on the view without that route's edges too; and so on until
/// none is left. So the first is the pair's shortest chain, each takes an
/// import out of the importing side that no other takes, and one search
/// orders them whatever the run.
///
/// Every import from `from` into `to` is such a chain and is listed first,
/// in that order, since taking one out takes out no other: each is read from
/// the edges of its file, and the routes after them are searched each from
/// the whole of `from`, on the files that lead to `to` alone, since every
/// file of such a route is one.
fn apart<R: Role>(
    view: &View<'_, R>,
    cut: &Cut<R>,
    (from, to): (&BTreeSet<FileId<R>>, &BTreeSet<Node<R>>),
    avoided: &Set<R>,
) -> Vec<Vec<Node<R>>> {
    let files = to.iter().filter_map(|node| match node {
        Node::File(file) => Some(*file),
        Node::External(_) => None,
    });
    let packages = to.iter().filter_map(|node| match node {
        Node::External(package) => Some(*package),
        Node::File(_) => None,
    });
    let ends = Set::of_files(files, packages);
    let starts = Set::of_files(from.iter().copied(), []);
    let cut_view = view.clone().without(cut);
    let leading = cut_view.dependents(&ends, avoided);
    let searched = cut_view.within(&leading);
    let mut taken: BTreeSet<(FileId<R>, Node<R>)> = cut.edges().collect();
    let mut listed = Vec::new();
    for file in from {
        let reached: BTreeSet<Node<R>> = searched
            .edges_from(*file)
            .map(|edge| Node::File(edge.to))
            .chain(
                searched
                    .externals_from(*file)
                    .map(|out| Node::External(out.package)),
            )
            .filter(|node| to.contains(node))
            .collect();
        for node in reached {
            taken.insert((*file, node));
            listed.push(vec![Node::File(*file), node]);
        }
    }
    loop {
        let now = searched.clone().without(&Cut::of(taken.iter().copied()));
        let first = now
            .chains(&starts, &ends, avoided)
            .into_iter()
            .map(|witness| (witness.hops.len(), nodes(&witness), witness))
            .min_by(|one, other| (one.0, &one.1).cmp(&(other.0, &other.1)));
        let Some((_, first, witness)) = first else {
            return listed;
        };
        let before = taken.len();
        taken.extend(
            witness
                .hops
                .iter()
                .filter_map(|hop| Some((hop.from(), hop.to()?))),
        );
        let grew = taken.len() > before;
        listed.push(first);
        if !grew {
            return listed;
        }
    }
}

/// What the chains of a contract's pairs are searched on: the view of the
/// rules' universe, and the contract's cut.
type Searched<'s, 'bytes, R> = (&'s View<'bytes, R>, &'s Cut<R>);

/// A pair's chains, each once, in the order that they are listed.
#[derive(Clone, Default)]
struct Listed {
    /// The chains, in order.
    chains: Vec<Vec<String>>,
    /// The chains listed so far.
    seen: BTreeSet<Vec<String>>,
}

impl Listed {
    /// Lists `chain` after the others, where it is not listed yet.
    fn push(&mut self, chain: Vec<String>) {
        if self.seen.insert(chain.clone()) {
            self.chains.push(chain);
        }
    }
}

/// The pairs of modules that a contract's breaches stand under, each with
/// its chains.
type Found = BTreeMap<(String, String), Listed>;

/// The files that start the breaches of one rule under each pair of
/// modules, and the nodes that they reach.
type Ends<R> = BTreeMap<(String, String), (BTreeSet<FileId<R>>, BTreeSet<Node<R>>)>;

/// Returns the pairs that `breaches` of `paired` stand under, with their
/// chains, merged into `pairs`: of a forbid on reaching, those that
/// [`apart`] gives, searched on `searched` from the files that start the
/// pair's breaches to the nodes that they reach, avoiding the rule's set to
/// avoid; of any other rule, each breach's proof.
fn pairs_of<R: Role>(
    modules: &Modules<'_, '_, R>,
    (paired, breaches): (&Paired, &[Breach<R>]),
    searched: Searched<'_, '_, R>,
    pairs: &mut Found,
) {
    let reaching = match &paired.rule.form {
        Form::Forbid {
            forbids: Forbids::Reaching,
            avoiding,
            ..
        } => Some(avoiding),
        Form::Forbid { .. } | Form::Acyclic { .. } => None,
    };
    let mut ends: Ends<R> = BTreeMap::new();
    let mut of_member: BTreeMap<Node<R>, Vec<String>> = BTreeMap::new();
    let mut of_reached: BTreeMap<Node<R>, Vec<String>> = BTreeMap::new();
    for breach in breaches {
        let Some((member, reached)) = node(modules, breach) else {
            continue;
        };
        let chain = reaching.is_none().then(|| chain(modules, &breach.proof));
        let from = of_member
            .entry(member)
            .or_insert_with(|| named(modules, &paired.importer, member));
        let to = of_reached
            .entry(reached)
            .or_insert_with(|| named(modules, &paired.imported, reached));
        for importer in from.iter() {
            for imported in to.iter() {
                let key = (importer.clone(), imported.clone());
                match (&chain, member) {
                    (Some(chain), _) => pairs.entry(key).or_default().push(chain.clone()),
                    (None, Node::File(file)) => {
                        let held = ends.entry(key).or_default();
                        held.0.insert(file);
                        held.1.insert(reached);
                    }
                    (None, Node::External(_)) => {
                        pairs.entry(key).or_default();
                    }
                }
            }
        }
    }
    let Some(avoiding) = reaching else {
        return;
    };
    let graph = modules.graph();
    let signs = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Possible,
        followed: &paired.rule.followed,
    };
    let none = || Set::of_files([], []);
    let avoided = avoiding.as_ref().map_or_else(none, |avoiding| {
        avoiding
            .set(graph, signs, None)
            .map_or_else(|_| none(), |set| set.into_files(graph))
    });
    for (key, (from, to)) in ends {
        let listed = pairs.entry(key).or_default();
        for chain in apart(searched.0, searched.1, (&from, &to), &avoided) {
            listed.push(names(modules, &chain));
        }
    }
}

/// Returns the pairs that each contract of `read` is broken by, every rule
/// judged at once with its contract's cut, each pair's chains searched on
/// `view`, and the contracts of which a rule is unbound.
fn judged<R: Role>(
    modules: &Modules<'_, '_, R>,
    view: &View<'_, R>,
    read: &[Translated<R>],
) -> (Vec<Found>, BTreeSet<usize>) {
    let mut rules = Vec::new();
    let mut cuts: Vec<Cut<R>> = Vec::new();
    let mut owner: Vec<(usize, &Paired, &Cut<R>)> = Vec::new();
    for (at, translated) in read.iter().enumerate() {
        if let Translated::Rules {
            rules: paired, cut, ..
        } = translated
        {
            for one in paired {
                rules.push(one.rule.clone());
                cuts.push(cut.clone());
                owner.push((at, one, cut));
            }
        }
    }
    let judged = judge_all_without(modules.graph(), &rules, &cuts);
    let mut found: Vec<Found> = vec![BTreeMap::new(); read.len()];
    let mut unbound: BTreeSet<usize> = BTreeSet::new();
    for ((at, one, cut), judgment) in owner.into_iter().zip(judged) {
        match (judgment, found.get_mut(at)) {
            (Ok(judgment), Some(pairs)) => {
                pairs_of(modules, (one, &judgment.breaches), (view, cut), pairs);
            }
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
                .map(|((importer, imported), listed)| Pair {
                    importer,
                    imported,
                    chains: listed.chains,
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
    let view = graph.view(Certainty::Possible, &session.followed);
    let universe = graph.files().filter(|file| {
        modules
            .name(*file)
            .is_some_and(|name| session.roots.iter().any(|root| within(name, root)))
    });
    let universe: Vec<FileId<R>> = universe.collect();
    let rules_view = view
        .clone()
        .within(&Set::of_files(universe.iter().copied(), []));
    let (found, unbound) = judged(modules, &rules_view, &read);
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
    let files = universe.len();
    let twice = twice(&contracts);
    Report {
        files,
        dependencies: whole.count(),
        contracts,
        twice,
    }
}
