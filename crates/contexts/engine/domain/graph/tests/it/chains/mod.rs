// SPDX-License-Identifier: MIT OR Apache-2.0
//! The witness and what a question reaches, held equal to the reference model's on drawn trees: nested folders, external packages of dotted names, pairs of files joined by edges of several manners, each point, sets avoided; and each hop's line, the least of those that its edge was given with.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use model::graph::{Certainty as Sure, External, Followed as Follows, Kind as Of};
use model::laws::{Hand, Mix, Model, Random, followed, grown, set, tree};
use model::selector::{Node as Named, Nodes};
use model::witness::Way;
use model::{Implementation, Selector as Drawn};
use ordy_graph::{
    BuildError, Builder, Certainty, Direction, Followed, Graph, Head, Hop, Kind, Loads, Node,
    Point, Set, Snapshot,
};

/// A hop as both sides write it: the file it leaves, the node it reaches,
/// the certainty, hop word and mechanism of the edge it shows, and the
/// line that edge keeps.
type Written = (
    String,
    Named,
    Sure,
    model::graph::Loads,
    String,
    Option<NonZeroU32>,
);

/// The lines that the drawn graph gives its edges, by what tells two edges
/// apart, and its edges into packages, each the least given.
#[derive(Default)]
struct Lines {
    /// Of each edge between files: its two files, its mechanism and its hop
    /// word.
    inside: BTreeMap<(String, String, String, model::graph::Loads), NonZeroU32>,
    /// Of each edge into a package: its file, the package and its hop word.
    outside: BTreeMap<(String, String, model::graph::Loads), NonZeroU32>,
}

/// Returns `graph` with no edge into an external package of one part that
/// a dotted package stands under, which a builder would refuse.
fn freezable(graph: model::Graph) -> Result<model::Graph, model::Malformed> {
    let dotted: BTreeSet<String> = graph
        .externals()
        .iter()
        .filter_map(|edge| edge.package.split_once('.'))
        .map(|(first, _)| first.to_owned())
        .collect();
    let kept: Vec<External> = graph
        .externals()
        .iter()
        .filter(|edge| !dotted.contains(&edge.package))
        .cloned()
        .collect();
    graph.with_externals(kept)
}

/// Returns `loads` in the engine's words.
const fn loads(loads: model::graph::Loads) -> Loads {
    match loads {
        model::graph::Loads::AtImport => Loads::AtImport,
        model::graph::Loads::Later => Loads::Later,
        model::graph::Loads::ForTypes => Loads::ForTypes,
    }
}

/// Returns `loads` in the model's words.
const fn modelled(loads: Loads) -> model::graph::Loads {
    match loads {
        Loads::AtImport => model::graph::Loads::AtImport,
        Loads::Later => model::graph::Loads::Later,
        Loads::ForTypes => model::graph::Loads::ForTypes,
    }
}

/// Returns `certainty` in the model's words.
const fn sure(certainty: Certainty) -> Sure {
    match certainty {
        Certainty::Certain => Sure::Certain,
        Certainty::Possible => Sure::Possible,
    }
}

/// Returns `graph` frozen, each edge given with the line of its place among
/// the graph's edges, from 1, and each edge into a package with the line of
/// its place among those, from 1; and the lines that each keeps. The
/// freeze's refusal where it makes no graph.
fn frozen(graph: &model::Graph) -> Result<(Snapshot, Lines), BuildError> {
    let mut builder = Builder::default();
    let mut lines = Lines::default();
    for file in graph.files() {
        let kind = match graph.kind(file) {
            Of::Source => Kind::Source,
            Of::Test => Kind::Test,
        };
        builder.file(file, kind);
    }
    let numbered = |at: usize| {
        NonZeroU32::new(u32::try_from(at + 1).unwrap_or(u32::MAX)).unwrap_or(NonZeroU32::MIN)
    };
    for (at, edge) in graph.edges().iter().enumerate() {
        let certainty = match edge.certainty {
            Sure::Certain => Certainty::Certain,
            Sure::Possible => Certainty::Possible,
        };
        let line = numbered(at);
        builder.edge(
            &edge.from,
            &edge.to,
            certainty,
            loads(edge.loads),
            &edge.mechanism,
            Some(line),
        );
        let key = (
            edge.from.clone(),
            edge.to.clone(),
            edge.mechanism.clone(),
            edge.loads,
        );
        lines.inside.entry(key).or_insert(line);
    }
    let mut namespaces = BTreeSet::new();
    for (at, edge) in graph.externals().iter().enumerate() {
        if let Some((first, _)) = edge.package.split_once('.')
            && namespaces.insert(first)
        {
            builder.package(first);
        }
        let line = numbered(at);
        builder.external(&edge.file, &edge.package, loads(edge.loads), Some(line));
        let key = (edge.file.clone(), edge.package.clone(), edge.loads);
        lines.outside.entry(key).or_insert(line);
    }
    Ok((builder.freeze()?, lines))
}

/// Returns the engine's set of `nodes` on `graph`.
fn engine_set(graph: &Graph<'_, Head>, nodes: &Nodes) -> Set<Head> {
    let files = nodes.iter().filter_map(|node| match node {
        Named::File(path) => graph.file(path),
        Named::External(_) => None,
    });
    let packages = nodes.iter().filter_map(|node| match node {
        Named::External(name) => graph.external(name),
        Named::File(_) => None,
    });
    Set::of_files(files, packages)
}

/// Returns `node` of `graph` in the model's words.
fn named(graph: &Graph<'_, Head>, node: Node<Head>) -> Named {
    match node {
        Node::File(file) => Named::File(graph.path(file).unwrap_or_default().to_owned()),
        Node::External(package) => {
            Named::External(graph.external_name(package).unwrap_or_default().to_owned())
        }
    }
}

/// Returns each hop of the engine's witness as both sides write one.
fn engine_hops(graph: &Graph<'_, Head>, hops: &[Hop<Head>]) -> Vec<Written> {
    hops.iter()
        .map(|hop| {
            let from = graph.path(hop.from()).unwrap_or_default().to_owned();
            let (mechanism, line) = match hop {
                Hop::File(edge) => (
                    graph.label(edge.mechanism).unwrap_or_default().to_owned(),
                    graph.line(*edge),
                ),
                Hop::External(edge) => ("import statement".to_owned(), graph.external_line(*edge)),
            };
            let to = named(graph, hop.to());
            (
                from,
                to,
                sure(hop.certainty()),
                modelled(hop.loads()),
                mechanism,
                line,
            )
        })
        .collect()
}

/// Returns each hop of the model's witness as both sides write one, with
/// the line that the drawn graph gave its edge.
fn model_hops(lines: &Lines, hops: &[model::Hop]) -> Vec<Written> {
    hops.iter()
        .map(|hop| {
            let line = match &hop.to {
                Named::File(to) => lines
                    .inside
                    .get(&(
                        hop.from.clone(),
                        to.clone(),
                        hop.mechanism.clone(),
                        hop.loads,
                    ))
                    .copied(),
                Named::External(package) => lines
                    .outside
                    .get(&(hop.from.clone(), package.clone(), hop.loads))
                    .copied(),
            };
            (
                hop.from.clone(),
                hop.to.clone(),
                hop.certainty,
                hop.loads,
                hop.mechanism.clone(),
                line,
            )
        })
        .collect()
}

/// A question drawn: the graph as the model holds it, frozen with the
/// lines given its edges, two sets, a set avoided and what is followed.
struct Case {
    /// The graph, as the model holds it.
    modelled: model::Graph,
    /// The graph frozen.
    snapshot: Snapshot,
    /// The lines that its edges keep.
    lines: Lines,
    /// The first set, the second, and the set avoided.
    sets: [Nodes; 3],
    /// What is followed.
    follows: Follows,
}

impl Case {
    /// Returns the case of `seed`: a tree of certain and possible edges,
    /// grown by certain edges and frozen; two sets drawn as selectors and
    /// named by the model, and a set to avoid, none once in two; and what
    /// is followed.
    fn drawn(seed: u64) -> Result<Self, String> {
        let mut random = Random::new(seed);
        let drawn = tree(&mut random, Mix::Mixed);
        let modelled =
            freezable(grown(&mut random, &drawn)).map_err(|fault| format!("{fault:?}"))?;
        let (snapshot, lines) = frozen(&modelled).map_err(|fault| format!("{fault:?}"))?;
        let of = |random: &mut Random| {
            let selector: Drawn = set(random, &modelled, 1, Hand::Nothing);
            Model
                .set(&modelled, &selector)
                .map_or_else(|_| Nodes::new(), |named| named.nodes(&modelled))
        };
        let from = of(&mut random);
        let to = of(&mut random);
        let avoided = if random.one_in(2) {
            Nodes::new()
        } else {
            of(&mut random)
        };
        let follows = followed(&mut random);
        Ok(Self {
            modelled,
            snapshot,
            lines,
            sets: [from, to, avoided],
            follows,
        })
    }

    /// Returns what is followed, in the engine's words.
    fn following(&self) -> Followed {
        let labels: Vec<&str> = self
            .follows
            .mechanisms
            .iter()
            .flatten()
            .map(String::as_str)
            .collect();
        let point = match self.follows.up_to {
            model::graph::Point::AtImport => Point::AtImport,
            model::graph::Point::Loaded => Point::Loaded,
            model::graph::Point::Mentioned => Point::Mentioned,
        };
        Followed::naming(point, &labels)
    }

    /// Returns the witness of each side, as both write it.
    fn witnesses(&self, graph: &Graph<'_, Head>) -> [Option<(Named, Vec<Written>)>; 2] {
        let [from, to, avoided] = &self.sets;
        let by_model = Model.witness(&self.modelled, from, to, &self.follows, avoided);
        let [from, to, avoided] = self.sets.each_ref().map(|nodes| engine_set(graph, nodes));
        let by_engine = graph.witness(&from, &to, &self.following(), &avoided);
        [
            by_engine.map(|chain| (named(graph, chain.start), engine_hops(graph, &chain.hops))),
            by_model.map(|chain| (chain.start.clone(), model_hops(&self.lines, &chain.hops))),
        ]
    }

    /// Returns what the reach of the first set and the dependents of the
    /// second hold, by the model and by the engine.
    fn reached(&self, graph: &Graph<'_, Head>) -> [Both; 2] {
        let [from, to, avoided] = &self.sets;
        let avoided_set = engine_set(graph, avoided);
        [
            (Way::Reach, Direction::Reach, from),
            (Way::Dependents, Direction::Dependents, to),
        ]
        .map(|(way, direction, nodes)| {
            let model: Vec<(Named, Sure)> = Model
                .reached(&self.modelled, nodes, &self.follows, avoided, way)
                .into_iter()
                .collect();
            let engine = graph.reached(
                &engine_set(graph, nodes),
                &self.following(),
                &avoided_set,
                direction,
            );
            let mut engine: Vec<(Named, Sure)> = engine
                .files
                .iter()
                .map(|(file, certainty)| (named(graph, Node::File(*file)), sure(*certainty)))
                .chain(engine.externals.iter().map(|(package, certainty)| {
                    (named(graph, Node::External(*package)), sure(*certainty))
                }))
                .collect();
            engine.sort();
            (model, engine)
        })
    }
}

/// What a set holds by the model, and by the engine: each member with how surely.
type Both = (Vec<(Named, Sure)>, Vec<(Named, Sure)>);

/// A drawn question's witness, and what its reach and its dependents hold, are the model's, hop by hop with each hop's manner and line.
///
/// Scenario: over the seeds 0 to 3,999, a tree of certain and possible edges is drawn and grown by certain edges, so that some pairs of files are joined by edges of several manners, and frozen, each edge given a line; two sets and a set to avoid, none once in two, are drawn as selectors and named by the model; and what is followed is drawn, up to each point and of some mechanisms. The engine and the model each give the witness from the first set to the second, and the reach of the first and the dependents of the second.
///
/// Expected behavior:
/// - the engine's witness is the model's: the same start, and each hop from the same file to the same node with the same certainty, hop word and mechanism; or neither gives one;
/// - each hop's line is the least line that the drawn graph gave its edge;
/// - the engine's reach and dependents hold the model's files and packages, each with the model's certainty;
/// - of the 4,000 questions, 300 or more have a witness of a hop or more, 25 or more a witness that is possible, 100 or more one that ends at a package, and 450 or more a reach that holds a possible member.
#[test]
fn a_drawn_question_answers_what_the_model_answers() {
    let mut held = [0_usize; 4];
    for seed in 0..4000 {
        let case = Case::drawn(seed).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&case.snapshot);

        let [by_engine, by_model] = case.witnesses(&graph);
        let reached = case.reached(&graph);

        assert_eq!(by_engine, by_model, "{seed}");
        for (model, engine) in &reached {
            assert_eq!(engine, model, "{seed}");
        }
        if let Some((_, hops)) = &by_model
            && !hops.is_empty()
        {
            held[0] += 1;
            held[1] += usize::from(hops.iter().any(|hop| hop.2 == Sure::Possible));
            held[2] += usize::from(
                hops.last()
                    .is_some_and(|hop| matches!(hop.1, Named::External(_))),
            );
        }
        held[3] += usize::from(reached[0].0.iter().any(|(_, sure)| *sure == Sure::Possible));
    }

    assert!(
        held[0] >= 300 && held[1] >= 25 && held[2] >= 100 && held[3] >= 450,
        "{held:?}"
    );
}
