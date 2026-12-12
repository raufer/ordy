// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests of overlays and of two graphs aligned draw: a graph frozen with the lines of its statements, an overlay over it, and the graph that the overlay assumes, given again to a builder and to the reference model.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use fastrand::Rng;
use ordy_graph::{
    BuildError, Builder, Certainty, Edge, Entering, Given, Graph, Head, Kind, Loads, Overlay, Role,
    Row, Snapshot,
};

use crate::drawn::{Content, hop_word};
use ordy_graph::Fails;

/// The label of an import statement, which an import added is known by.
pub(crate) const STATEMENT: &str = "import statement";

/// The paths that an overlay adds where the graph holds no file: one before
/// every path that a graph is drawn from, some between them, and some after
/// them, by the order of their bytes.
const NEW: [&str; 6] = [
    "0.py",
    "a/new.py",
    "pkg/new.py",
    "tests/test_new.py",
    "zzz.py",
    "𝔸.py",
];

/// The labels that an edge given whole is drawn with, beside the graph's:
/// one before the label of an import statement and one after every label.
const LABELS: [&str; 3] = ["a call", STATEMENT, "zz drawn"];

/// The external packages that an edge given whole into one is drawn into,
/// beside the graph's: one before them all and one after.
const PACKAGES: [&str; 2] = ["aaa_drawn", "zzz_drawn"];

/// An overlay as it is drawn: the pairs cut, the imports added, the files
/// added, each by its paths, and the files whose edges or edges into
/// external packages are given whole.
#[derive(Clone, Debug, Default)]
pub(crate) struct Assumed {
    /// The pairs cut.
    pub(crate) cuts: BTreeSet<(String, String)>,
    /// The imports added.
    pub(crate) adds: BTreeSet<(String, String)>,
    /// The files added.
    pub(crate) files: BTreeSet<String>,
    /// The files whose edges are given whole, each with its edges.
    pub(crate) edges: BTreeMap<String, BTreeSet<Row>>,
    /// The files whose edges into external packages are given whole, each
    /// with them.
    pub(crate) entering: BTreeMap<String, BTreeSet<Entering>>,
}

impl Assumed {
    /// Returns the overlay of what is drawn, each said once, the files
    /// first and the cuts last, in the reverse of their order; none where
    /// it refuses a path.
    pub(crate) fn overlay(&self) -> Option<Overlay> {
        let mut overlay = Overlay::default();
        for path in self.files.iter().rev() {
            overlay.file(path).ok()?;
        }
        for (from, to) in self.adds.iter().rev() {
            overlay.add(from, to).ok()?;
        }
        for (from, to) in self.cuts.iter().rev() {
            overlay.cut(from, to).ok()?;
        }
        for (from, edges) in &self.edges {
            overlay.edges(from, edges.clone()).ok()?;
        }
        for (from, edges) in &self.entering {
            overlay.externals(from, edges.clone()).ok()?;
        }
        Some(overlay)
    }

    /// Returns the paths that the overlay adds to `graph`: each file added,
    /// each end of an import added, each file whose edges are given whole
    /// and each of their targets, and each file whose edges into external
    /// packages are given whole, where the graph holds no file.
    pub(crate) fn added(&self, graph: &Graph<'_, Head>) -> BTreeSet<String> {
        let ends = self.adds.iter().flat_map(|(from, to)| [from, to]);
        let given = self
            .edges
            .iter()
            .flat_map(|(from, edges)| std::iter::once(from).chain(edges.iter().map(|(to, ..)| to)));
        let paths = self.files.iter().chain(ends).chain(given);
        let paths = paths.chain(self.entering.keys());
        paths
            .filter(|path| graph.file(path).is_none())
            .cloned()
            .collect()
    }
}

/// Returns an overlay drawn from `rng` over `graph`: up to 3 cuts, most of
/// two files that an edge joins and some of two that none does; up to 3
/// imports added, between the graph's files and from and to paths that it
/// does not hold; and up to 2 files added, some of them the graph's.
pub(crate) fn assumed(graph: &Graph<'_, Head>, rng: &mut Rng) -> Assumed {
    let paths: Vec<&str> = graph.files().filter_map(|file| graph.path(file)).collect();
    let joined: Vec<(&str, &str)> = graph
        .files()
        .flat_map(|file| graph.edges_from(file))
        .filter_map(|edge| Some((graph.path(edge.from)?, graph.path(edge.to)?)))
        .collect();
    let any = |rng: &mut Rng, new: bool| -> String {
        let from_new = new && rng.usize(0..3) == 0;
        let path = if from_new {
            rng.choice(NEW)
        } else {
            rng.choice(&paths).copied()
        };
        path.unwrap_or("0.py").to_owned()
    };
    let mut assumed = Assumed::default();
    for _ in 0..rng.usize(0..=3) {
        let pair = rng.choice(&joined).filter(|_| rng.usize(0..4) != 0);
        let (from, to) = pair.map_or_else(
            || (any(rng, false), any(rng, false)),
            |(from, to)| ((*from).to_owned(), (*to).to_owned()),
        );
        assumed.cuts.insert((from, to));
    }
    for _ in 0..rng.usize(0..=3) {
        let pair = (any(rng, true), any(rng, true));
        assumed.adds.insert(pair);
    }
    for _ in 0..rng.usize(0..=2) {
        let path = any(rng, true);
        assumed.files.insert(path);
    }
    assumed
}

/// Returns an overlay drawn from `rng` over `graph` as [`assumed`] draws
/// one, with one or two files, the graph's or added, each given up to four
/// edges whole: to the graph's files or to paths added, each with a
/// certainty, a hop word, a label, one of the graph's or of [`LABELS`], and
/// a line drawn; and at most one file given up to three edges into
/// external packages whole, each into one of the graph's or of
/// [`PACKAGES`], with a hop word and a line drawn.
pub(crate) fn given_whole(graph: &Graph<'_, Head>, rng: &mut Rng) -> Assumed {
    let mut assumed = assumed(graph, rng);
    let paths: Vec<&str> = graph.files().filter_map(|file| graph.path(file)).collect();
    let held = graph.files().flat_map(|file| graph.edges_from(file));
    let mut labels: Vec<&str> = held
        .filter_map(|edge| graph.label(edge.mechanism))
        .collect();
    labels.extend(LABELS);
    let any = |rng: &mut Rng| -> String {
        let path = if rng.usize(0..3) == 0 {
            rng.choice(NEW)
        } else {
            rng.choice(&paths).copied()
        };
        path.unwrap_or("0.py").to_owned()
    };
    for _ in 0..rng.usize(1..=2) {
        let from = any(rng);
        let mut edges = BTreeSet::new();
        for _ in 0..rng.usize(0..=4) {
            let to = any(rng);
            let certainty = if rng.bool() {
                Certainty::Certain
            } else {
                Certainty::Possible
            };
            let loads = hop_word(rng.usize(0..3));
            let label = rng.choice(&labels).copied().unwrap_or(STATEMENT);
            edges.insert((to, certainty, loads, label.to_owned(), drawn_line(rng)));
        }
        assumed.edges.insert(from, edges);
    }
    let held = graph.files().flat_map(|file| graph.externals_from(file));
    let mut packages: Vec<&str> = held
        .filter_map(|edge| graph.external_name(edge.package))
        .collect();
    packages.extend(PACKAGES);
    for _ in 0..rng.usize(0..=1) {
        let from = any(rng);
        let mut edges = BTreeSet::new();
        for _ in 0..rng.usize(0..=3) {
            let name = rng.choice(&packages).copied().unwrap_or("aaa_drawn");
            let loads = hop_word(rng.usize(0..3));
            edges.insert((name.to_owned(), loads, drawn_line(rng)));
        }
        assumed.entering.insert(from, edges);
    }
    assumed
}

/// Returns a line drawn from `rng`: none, or one of the first six.
fn drawn_line(rng: &mut Rng) -> Option<NonZeroU32> {
    NonZeroU32::new(rng.u32(0..=6))
}

/// Returns `content` given to a builder in its order, each edge, edge into
/// an external package and missing import with a line drawn from `rng` or
/// none, and frozen; the freeze's refusal where it makes no graph.
pub(crate) fn lined(content: &Content, rng: &mut Rng) -> Result<Snapshot, BuildError> {
    let mut builder = Builder::default();
    for (path, test) in &content.files {
        builder.file(path, if *test { Kind::Test } else { Kind::Source });
    }
    for edge in &content.edges {
        let certainty = if edge.certain {
            Certainty::Certain
        } else {
            Certainty::Possible
        };
        let line = drawn_line(rng);
        builder.edge(
            &edge.from,
            &edge.to,
            certainty,
            hop_word(edge.loads),
            edge.label,
            line,
        );
    }
    for (name, files) in &content.units {
        let files: Vec<&str> = files.iter().map(String::as_str).collect();
        builder.unit(name, &files);
    }
    for (path, module) in &content.modules {
        builder.module(path, module);
    }
    for (name, path) in &content.given {
        match path {
            Some(path) => builder.gives(name, path),
            None => builder.package(name),
        }
    }
    for (path, root, loads) in &content.externals {
        builder.external(path, root, hop_word(*loads), drawn_line(rng));
    }
    for (path, name, loads) in &content.missing {
        builder.missing(
            path,
            name,
            hop_word(*loads),
            drawn_line(rng),
            Fails::default(),
        );
    }
    builder.freeze()
}

/// Returns the content of `graph` given to a builder as the graph reads it,
/// each edge, edge into an external package and missing import with its
/// line, less each edge between the two files of a pair of `cuts` and each
/// edge into an external package of a file at `outside`; none where the
/// graph gives an id that it does not read back.
pub(crate) fn rebuilt(
    graph: &Graph<'_, Head>,
    cuts: &BTreeSet<(String, String)>,
    outside: &BTreeSet<&str>,
) -> Option<Builder> {
    let mut builder = Builder::default();
    for file in graph.files() {
        let path = graph.path(file)?;
        builder.file(path, graph.kind(file)?);
        for edge in graph.edges_from(file) {
            let pair = (path.to_owned(), graph.path(edge.to)?.to_owned());
            if cuts.contains(&pair) {
                continue;
            }
            let label = graph.label(edge.mechanism)?;
            builder.edge(
                path,
                &pair.1,
                edge.certainty,
                edge.loads,
                label,
                graph.line(edge),
            );
        }
        if let Some(module) = graph.module(file) {
            builder.module(path, module);
        }
        let entering = graph
            .externals_from(file)
            .filter(|_| !outside.contains(path));
        for external in entering {
            let name = graph.external_name(external.package)?;
            builder.external(path, name, external.loads, graph.external_line(external));
        }
        for missing in graph.missing_from(file) {
            let line = graph.missing_line(missing);
            builder.missing(path, missing.name, missing.loads, line, Fails::default());
        }
    }
    for unit in graph.units() {
        let files: Vec<&str> = graph
            .unit_files(unit)
            .map(|file| graph.path(file))
            .collect::<Option<_>>()?;
        builder.unit(graph.unit_name(unit)?, &files);
    }
    for (name, given) in graph.given() {
        match given {
            Given::Package => builder.package(name),
            Given::File(_) | Given::Several(_) | Given::Nothing => {
                for file in graph.files_of(given) {
                    builder.gives(name, graph.path(file)?);
                }
            }
        }
    }
    Some(builder)
}

/// Returns the kind that the reference model reads from `path`.
pub(crate) fn kind_of(path: &str) -> Kind {
    match model::written::kind(path) {
        model::Kind::Source => Kind::Source,
        model::Kind::Test => Kind::Test,
    }
}

/// Returns the graph that `assumed` assumes over `graph`, given again to a
/// builder, less the edges cut and every edge, or edge into an external
/// package, of a file whose edges, or edges into them, are given whole,
/// with those given, each import added and each file added
/// where the graph holds none at its path, of the kind that the model reads
/// from its path; and frozen. None where the graph gives an id that it does
/// not read back, or the freeze refuses the content.
pub(crate) fn recomputed(graph: &Graph<'_, Head>, assumed: &Assumed) -> Option<Snapshot> {
    let mut cuts = assumed.cuts.clone();
    for from in assumed.edges.keys() {
        let held = graph
            .file(from)
            .into_iter()
            .flat_map(|file| graph.edges_from(file));
        let ends = held.filter_map(|edge| Some((from.clone(), graph.path(edge.to)?.to_owned())));
        cuts.extend(ends);
    }
    let outside: BTreeSet<&str> = assumed.entering.keys().map(String::as_str).collect();
    let mut builder = rebuilt(graph, &cuts, &outside)?;
    for (from, edges) in &assumed.edges {
        for (to, certainty, loads, label, line) in edges {
            builder.edge(from, to, *certainty, *loads, label, *line);
        }
    }
    for (from, edges) in &assumed.entering {
        for (name, loads, line) in edges {
            builder.external(from, name, *loads, *line);
        }
    }
    for (from, to) in &assumed.adds {
        builder.edge(
            from,
            to,
            Certainty::Certain,
            Loads::AtImport,
            STATEMENT,
            None,
        );
    }
    for path in assumed.added(graph) {
        builder.file(&path, kind_of(&path));
    }
    builder.freeze().ok()
}

/// Returns what the page's statement on an edge given twice makes of
/// `edges`: one edge for each two files, hop word and mechanism, certain
/// where any of those given is certain.
pub(crate) fn once<'edge>(
    edges: impl IntoIterator<Item = &'edge model::Edge>,
) -> BTreeSet<model::Edge> {
    let mut certain: BTreeMap<_, model::Certainty> = BTreeMap::new();
    for edge in edges {
        let key = (
            edge.from.clone(),
            edge.to.clone(),
            edge.loads,
            edge.mechanism.clone(),
        );
        let held = certain.entry(key).or_insert(edge.certainty);
        if edge.certainty == model::Certainty::Certain {
            *held = model::Certainty::Certain;
        }
    }
    certain
        .into_iter()
        .map(|((from, to, loads, mechanism), certainty)| {
            model::Edge::known(&from, &to, certainty, loads, &mechanism)
        })
        .collect()
}

/// Returns the reference model's graph of `content` that `assumed` assumes:
/// its files and the files added; its edges, less those between a pair cut,
/// with each import added, certain, at import, by an import statement; and
/// its test files, with each file added that the model reads as one. None
/// where the model refuses it.
pub(crate) fn modelled(
    content: &Content,
    assumed: &Assumed,
    added: &BTreeSet<String>,
) -> Option<model::Graph> {
    let held = content.modelled().ok()?;
    let mut files: Vec<String> = held.files().to_vec();
    files.extend(added.iter().cloned());
    let kept = held
        .edges()
        .iter()
        .filter(|edge| !assumed.cuts.contains(&(edge.from.clone(), edge.to.clone())));
    let mut edges: Vec<model::Edge> = kept.cloned().collect();
    for (from, to) in &assumed.adds {
        let edge = model::Edge::known(
            from,
            to,
            model::Certainty::Certain,
            model::Loads::AtImport,
            STATEMENT,
        );
        edges.push(edge);
    }
    let mut tests: Vec<String> = held.tests().to_vec();
    tests.extend(
        added
            .iter()
            .filter(|path| kind_of(path) == Kind::Test)
            .cloned(),
    );
    let graph = model::Graph::new(files, edges, held.units().to_vec()).ok()?;
    graph.with_tests(tests).ok()
}

/// Returns each edge of `graph` as an edge of the model; none where the
/// graph gives an id that it does not read back.
pub(crate) fn model_edges(graph: &Graph<'_, Head>) -> Option<Vec<model::Edge>> {
    let edges = graph.files().flat_map(|file| graph.edges_from(file));
    edges.map(|edge| as_model(graph, edge)).collect()
}

/// Returns `edge`, an edge of `graph`, as an edge of the model; none where
/// the graph does not read back its ids.
pub(crate) fn as_model<R: Role>(graph: &Graph<'_, R>, edge: Edge<R>) -> Option<model::Edge> {
    let certainty = match edge.certainty {
        Certainty::Certain => model::Certainty::Certain,
        Certainty::Possible => model::Certainty::Possible,
    };
    let loads = match edge.loads {
        Loads::AtImport => model::Loads::AtImport,
        Loads::Later => model::Loads::Later,
        Loads::ForTypes => model::Loads::ForTypes,
    };
    Some(model::Edge::known(
        graph.path(edge.from)?,
        graph.path(edge.to)?,
        certainty,
        loads,
        graph.label(edge.mechanism)?,
    ))
}
