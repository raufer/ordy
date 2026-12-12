// SPDX-License-Identifier: MIT OR Apache-2.0
//! Relinking held equal to linking: some files of a codebase drawn from a seed, linked alone from the facts of the files that linking asks for, give the edges, the edges into external packages and their lines that the whole codebase linked gives them.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use facts::{ContentId, Extractor, Facts, Header, ParseStatus};
use fastrand::Rng;
use ordy_graph::{
    Certainty, Codebase, Graph, Head, Loads, Reading, Relinked, extends_its_path, link, relink,
};

use crate::written::{Written, in_projects, written};

/// The facts of a file that says nothing: what the codebase relinked
/// gives for each file whose facts are not read, so that a read of them
/// would change what linking gives.
fn nothing() -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(1),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
        strings: Vec::new(),
        chains: Vec::new(),
        fixtures: Vec::new(),
        requests: Vec::new(),
        pytest_plugins: Vec::new(),
        pragmas: Vec::new(),
        folded: Vec::new(),
        catching: Vec::new(),
        installs: false,
        main_guards: Vec::new(),
        calls: Vec::new(),
    }
}

/// One file as a graph holds it: its edges, each by its target's path,
/// its certainty, its hop word, its label and its line; its edges into
/// external packages, each by the package's name, its hop word and its
/// line; and its module name.
type Rows = (
    BTreeSet<(String, Certainty, Loads, String, Option<NonZeroU32>)>,
    BTreeSet<(String, Loads, Option<NonZeroU32>)>,
    Option<String>,
);

/// Returns the file at `path` as `graph` holds it.
fn rows(graph: &Graph<'_, Head>, path: &str) -> Rows {
    let Some(file) = graph.file(path) else {
        return Rows::default();
    };
    let edges = graph.edges_from(file).map(|edge| {
        (
            graph.path(edge.to).unwrap_or_default().to_owned(),
            edge.certainty,
            edge.loads,
            graph.label(edge.mechanism).unwrap_or_default().to_owned(),
            graph.line(edge),
        )
    });
    let externals = graph.externals_from(file).map(|external| {
        (
            graph
                .external_name(external.package)
                .unwrap_or_default()
                .to_owned(),
            external.loads,
            graph.external_line(external),
        )
    });
    let module = graph.module(file).map(str::to_owned);
    (edges.collect(), externals.collect(), module)
}

/// What relinking some files of a drawn codebase gave: each file's edges,
/// how many times it was linked, and how many files' facts it read.
struct Relinking {
    /// The edges of each file linked, by its path.
    rows: BTreeMap<String, Rows>,
    /// How many times the files were linked before none was wanted.
    rounds: usize,
    /// How many files' facts were read in all.
    read: usize,
}

/// Returns what relinking `linked`, files of `drawn`, gives: linked first
/// with their own facts alone, and again with the facts of each file
/// wanted, every other file given facts that say nothing; or why it came
/// to no end: a refusal of linking or of the freeze, or a round that wants
/// no file that it had not read.
fn relinked(
    drawn: &Written,
    facts: &[Facts],
    linked: &BTreeSet<&str>,
) -> Result<Relinking, String> {
    let empty = nothing();
    let found = drawn.found_to_link();
    let extending: BTreeSet<&str> = drawn
        .paths
        .iter()
        .zip(facts)
        .filter(|(_, facts)| extends_its_path(facts))
        .map(|(path, _)| path.as_str())
        .collect();
    let mut read: BTreeSet<&str> = linked.clone();
    for rounds in 1..=drawn.paths.len() + 1 {
        let files = drawn
            .paths
            .iter()
            .zip(facts)
            .map(|(path, facts)| ordy_graph::Written {
                path,
                kind: Written::kind(path),
                facts: if read.contains(path.as_str()) {
                    facts
                } else {
                    &empty
                },
            });
        let codebase = Codebase {
            files: files.collect(),
            found: &found,
            lazy: drawn.lazy,
        };
        let reading = Reading {
            linked,
            read: &read,
            extending: &extending,
        };
        match relink(&codebase, &reading).map_err(|twice| twice.to_string())? {
            Relinked::Linked(builder) => {
                let snapshot = builder.freeze().map_err(|refused| refused.to_string())?;
                let graph: Graph<'_, Head> = Graph::of(&snapshot);
                let rows = linked
                    .iter()
                    .map(|path| ((*path).to_owned(), self::rows(&graph, path)))
                    .collect();
                return Ok(Relinking {
                    rows,
                    rounds,
                    read: read.len(),
                });
            }
            Relinked::Wants(wanted) => {
                let before = read.len();
                let paths = drawn.paths.iter().map(String::as_str);
                read.extend(paths.filter(|path| wanted.contains(*path)));
                if read.len() == before {
                    return Err(format!("round {rounds} wanted only files read: {wanted:?}"));
                }
            }
        }
    }
    Err("more rounds than files".to_owned())
}

/// Relinking some files of a codebase gives each what linking the whole codebase gives it, from the facts of the files that it asked for.
///
/// Scenario: 400 codebases are drawn from the seeds 0 to 399, the even seeds by `written`, under given roots, and the odd ones by `in_projects`, under the roots of several projects, with packages that extend their path and names made by `__getattr__` among them; each is linked whole. Of each, one to three files drawn from the seed are relinked, first with their own facts alone and then with the facts of each file that a round wanted, every other file given facts that say nothing and each file that binds `__path__` said to.
///
/// Expected behavior:
/// - every relinking comes to a round that wants no file, each round before it wanting a file not yet read;
/// - each file relinked has the edges, each with its target, certainty, hop word, label and line, the edges into external packages, each with its package's name, hop word and line, and the module name that the whole codebase linked gives it;
/// - the draws relink at least 350 files with an edge to another file and at least 80 files in more than one round, and read the facts of fewer than a third of the files that the codebases hold.
#[test]
fn relinking_some_files_gives_each_what_linking_the_whole_codebase_gives_it() {
    let (mut with_edges, mut in_rounds, mut read, mut held) = (0_usize, 0_usize, 0_usize, 0_usize);
    for seed in 0..400 {
        let mut rng = Rng::with_seed(seed);
        let drawn = if seed % 2 == 0 {
            written(&mut rng)
        } else {
            in_projects(&mut rng)
        };
        let facts = drawn.facts();
        let found = drawn.found_to_link();
        let files = drawn
            .paths
            .iter()
            .zip(&facts)
            .map(|(path, facts)| ordy_graph::Written {
                path,
                kind: Written::kind(path),
                facts,
            });
        let codebase = Codebase {
            files: files.collect(),
            found: &found,
            lazy: drawn.lazy,
        };
        let snapshot = link(&codebase).unwrap().freeze().unwrap();
        let whole: Graph<'_, Head> = Graph::of(&snapshot);
        let count = rng.usize(1..=3.min(drawn.paths.len()));
        let mut linked = BTreeSet::new();
        while linked.len() < count {
            linked.insert(
                drawn
                    .paths
                    .get(rng.usize(..drawn.paths.len()))
                    .unwrap()
                    .as_str(),
            );
        }

        let relinking = relinked(&drawn, &facts, &linked);

        let relinking = relinking.unwrap_or_else(|why| panic!("seed {seed}: {why}"));
        for path in &linked {
            let expected = rows(&whole, path);
            assert_eq!(
                relinking.rows.get(*path),
                Some(&expected),
                "seed {seed}: the edges of `{path}`: {drawn:?}"
            );
            with_edges += usize::from(!expected.0.is_empty());
        }
        in_rounds += usize::from(relinking.rounds > 1) * linked.len();
        read += relinking.read;
        held += drawn.paths.len();
    }
    assert!(
        with_edges >= 350,
        "files relinked with an edge: {with_edges}"
    );
    assert!(
        in_rounds >= 80,
        "files relinked in more than one round: {in_rounds}"
    );
    assert!(read * 3 < held, "files read {read} of {held}");
}

/// A file relinked whose facts are not read is wanted, and nothing is linked.
///
/// Scenario: 100 codebases are drawn from the seeds 0 to 99 by `written`; each is relinked with every one of its files linked and no file's facts read.
///
/// Expected behavior:
/// - each relinking wants every file of its codebase, and links nothing.
#[test]
fn a_file_relinked_whose_facts_are_not_read_is_wanted_and_nothing_is_linked() {
    for seed in 0..100 {
        let mut rng = Rng::with_seed(seed);
        let drawn = written(&mut rng);
        let empty = nothing();
        let found = drawn.found_to_link();
        let files = drawn.paths.iter().map(|path| ordy_graph::Written {
            path,
            kind: Written::kind(path),
            facts: &empty,
        });
        let codebase = Codebase {
            files: files.collect(),
            found: &found,
            lazy: drawn.lazy,
        };
        let linked: BTreeSet<&str> = drawn.paths.iter().map(String::as_str).collect();
        let reading = Reading {
            linked: &linked,
            read: &BTreeSet::new(),
            extending: &BTreeSet::new(),
        };

        let relinked = relink(&codebase, &reading).unwrap();

        let wanted: BTreeSet<String> = drawn.paths.iter().cloned().collect();
        assert!(
            matches!(&relinked, Relinked::Wants(paths) if *paths == wanted),
            "seed {seed}: {relinked:?}"
        );
    }
}
