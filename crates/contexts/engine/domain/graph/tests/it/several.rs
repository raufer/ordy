// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking held equal to the reference model's reading where several projects give the roots and several files bear one name, on codebases drawn from seeds (2.36 and 2.53 to 2.59 of `docs/spec/graph.md`).

use std::collections::BTreeMap;

use fastrand::Rng;
use model::graph::Edge;
use model::written::{AsRead, Way, module_name, read};
use ordy_graph::{Graph, Head};

use crate::link::{Failing, Outside, built, edges, failing, given_to_some_file, outside};
use crate::written::{Written, in_projects, small};

mod census;

use census::{COUNTS, NAMES, counted};

/// The least that the first 300 codebases of `in_projects` must hold of
/// each count, in the order of `several/census.rs`.
const FLOORS_IN_PROJECTS: [usize; COUNTS] = [
    225, 130, 8, 3, 36, 375, 1870, 1100, 34, 335, 975, 1050, 41, 199, 156, 127, 196, 28, 17,
];

/// The least that the 300 codebases more of `in_projects` must hold.
const FLOORS_IN_MORE_PROJECTS: [usize; COUNTS] = [
    248, 127, 5, 2, 78, 410, 1890, 1120, 18, 339, 965, 1005, 42, 182, 160, 133, 198, 27, 19,
];

/// The least that the 200 codebases of `small` must hold of each count:
/// none of the last, since their one import that binds the name that a
/// statement imports names the module on every order.
const FLOORS_OF_SMALL: [usize; COUNTS] = [
    330, 178, 44, 21, 54, 94, 63, 100, 36, 560, 144, 195, 85, 370, 56, 36, 18, 16, 0,
];

/// What a reading tells of a drawn codebase: its edges, its edges into
/// external packages and its missing imports, each file's module name,
/// what each dotted name gives, and the names that several files bear,
/// each with whether its files are those of a namespace package.
#[derive(Debug, PartialEq, Eq)]
struct Told {
    /// The edges between files, in the model's order.
    edges: Vec<Edge>,
    /// The edges into external packages, and the missing imports.
    outside: (Outside, Outside),
    /// How each missing import fails.
    failing: Failing,
    /// Each file's module name, in the order of the paths drawn.
    modules: Vec<Option<String>>,
    /// Each dotted name that gives something, with its files.
    given: BTreeMap<String, Vec<String>>,
    /// Each name that several files bear, with its way and its files.
    borne: BTreeMap<String, (bool, Vec<String>)>,
}

/// Returns what `link` tells of `drawn`, its files given in an order
/// drawn from `rng`, and whether the codebase linked again, in another
/// order, freezes to the same bytes; none where it does not link or
/// freeze.
fn linked(drawn: &Written, rng: &mut Rng) -> Option<(Told, bool)> {
    let builder = built(drawn, rng)?;
    let borne = builder.borne().into_iter();
    let snapshot = builder.freeze().ok()?;
    let again = built(drawn, rng)?.freeze().ok()?;
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let named = |path: &String| {
        let module = graph.file(path).and_then(|file| graph.module(file));
        module.map(str::to_owned)
    };
    let given = |(name, given): (&str, ordy_graph::Given<Head>)| {
        let files = graph.files_of(given).into_iter();
        let paths = files.filter_map(|file| graph.path(file)).map(str::to_owned);
        (name.to_owned(), paths.collect())
    };
    let way = |(name, borne): (String, ordy_graph::Borne)| {
        let namespace = borne.way == ordy_graph::Way::NamespacePackage;
        (name, (namespace, borne.files))
    };
    let told = Told {
        edges: edges(&graph),
        outside: outside(&graph),
        failing: failing(&graph),
        modules: drawn.paths.iter().map(named).collect(),
        given: graph.given().map(given).collect(),
        borne: borne.map(way).collect(),
    };
    Some((told, snapshot.as_bytes() == again.as_bytes()))
}

/// Returns what the model tells of `drawn`, read as `as_read` from
/// `codebase`.
fn modelled(drawn: &Written, codebase: &model::Codebase, as_read: &AsRead) -> Told {
    let external = as_read.external.iter();
    let missing = as_read.missing.iter();
    let way = |(name, borne): (&String, &model::written::Borne)| {
        let namespace = borne.way == Way::NamespacePackage;
        (name.clone(), (namespace, borne.files.clone()))
    };
    Told {
        edges: as_read.edges.clone(),
        outside: (
            external
                .map(|edge| (edge.file.clone(), edge.package.clone(), edge.loads))
                .collect(),
            missing
                .map(|import| (import.file.clone(), import.name.clone(), import.loads))
                .collect(),
        ),
        failing: as_read
            .missing_fails
            .iter()
            .map(|(import, fails)| {
                let key = (import.file.clone(), import.name.clone(), import.loads);
                (key, (fails.caught, fails.in_a_module))
            })
            .collect(),
        modules: drawn
            .paths
            .iter()
            .map(|path| module_name(path, codebase))
            .collect(),
        given: given_to_some_file(drawn, codebase),
        borne: as_read.borne.iter().map(way).collect(),
    }
}

/// Returns each count of `census` that is below its floor in `floors`,
/// by what it is of, with the count and the floor.
fn below(census: &[usize; COUNTS], floors: &[usize; COUNTS]) -> Vec<(&'static str, usize, usize)> {
    let counts = NAMES.iter().zip(census.iter().zip(floors));
    let below = counts.filter(|(_, (count, floor))| count < floor);
    below
        .map(|(name, (count, floor))| (*name, *count, *floor))
        .collect()
}

/// Linking reads a codebase of several projects, and each name that several files bear, as the reference model reads them.
///
/// Scenario: 300 codebases are drawn from the seeds 0 to 299 by `in_projects`: as `written` draws them, under the roots of one of seven lists of projects, among them three projects that each give their own folder, a project inside a project, a root that two projects give, one project of two roots, and two roots that two projects each give, in opposite orders; their folders drawn from few names, and one path in two written again under the other of `src` and `lib`, so that two projects often hold a package or a module of one name; and one `__init__.py` in two binding `__path__` at its top level. Each is given to the model, and to `link` as files with their facts and with what is found of its roots, twice, each time in a shuffled order, and what `link` gives is asked the names that several files bear, frozen and opened.
///
/// Expected behavior:
/// - the codebase linked again, its files in another order, freezes to the same bytes;
/// - the edges between files are the model's, each with its certainty, its hop word and its label, and so are the edges into external packages, each by its package's dotted name, and the missing imports, each failing as the model's does;
/// - each file has the module name that the model gives it, or none;
/// - the dotted names that give something are those that the model gives some file something for, each with every file that it gives one of them;
/// - the names that several files bear are the model's, each with its files in the order of their paths and with its way;
/// - no consequence of the rule that `several/census.rs` counts is drawn less often than its floor.
#[test]
fn linking_reads_several_projects_and_each_name_that_several_files_bear_as_the_model_reads_them() {
    let mut census = [0_usize; COUNTS];
    for seed in 0..300 {
        let mut rng = Rng::with_seed(seed);
        let drawn = in_projects(&mut rng);
        let codebase = drawn.modelled();
        let as_read = read(&codebase);
        let expected = modelled(&drawn, &codebase, &as_read);

        let (told, same_bytes) = linked(&drawn, &mut rng).unwrap();

        assert!(same_bytes, "seed {seed}");
        assert_eq!(told.edges, expected.edges, "seed {seed}: {drawn:?}");
        assert_eq!(told.outside, expected.outside, "seed {seed}: {drawn:?}");
        assert_eq!(told.modules, expected.modules, "seed {seed}: {drawn:?}");
        assert_eq!(told.given, expected.given, "seed {seed}: {drawn:?}");
        assert_eq!(told.borne, expected.borne, "seed {seed}: {drawn:?}");
        counted(&mut census, &drawn, &codebase, &as_read);
    }
    assert_eq!(below(&census, &FLOORS_IN_PROJECTS), [], "{census:?}");
}

/// Linking reads 300 more codebases of several projects, and each name that several files bear, as the reference model reads them.
///
/// Scenario: 300 codebases more are drawn by `in_projects`, from the seeds 300 to 599, as those of the first 300 are. Each is given to the model, and to `link` as files with their facts and with what is found of its roots, twice, each time in a shuffled order, and what `link` gives is asked the names that several files bear, frozen and opened.
///
/// Expected behavior:
/// - the codebase linked again, its files in another order, freezes to the same bytes;
/// - the edges between files are the model's, each with its certainty, its hop word and its label, and so are the edges into external packages, each by its package's dotted name, and the missing imports, each failing as the model's does;
/// - each file has the module name that the model gives it, or none;
/// - the dotted names that give something are those that the model gives some file something for, each with every file that it gives one of them;
/// - the names that several files bear are the model's, each with its files in the order of their paths and with its way;
/// - no consequence of the rule that `several/census.rs` counts is drawn less often than its floor.
#[test]
fn linking_reads_more_codebases_of_several_projects_as_the_model_reads_them() {
    let mut census = [0_usize; COUNTS];
    for seed in 300..600 {
        let mut rng = Rng::with_seed(seed);
        let drawn = in_projects(&mut rng);
        let codebase = drawn.modelled();
        let as_read = read(&codebase);
        let expected = modelled(&drawn, &codebase, &as_read);

        let (told, same_bytes) = linked(&drawn, &mut rng).unwrap();

        assert!(same_bytes, "seed {seed}");
        assert_eq!(told.edges, expected.edges, "seed {seed}: {drawn:?}");
        assert_eq!(told.outside, expected.outside, "seed {seed}: {drawn:?}");
        assert_eq!(told.modules, expected.modules, "seed {seed}: {drawn:?}");
        assert_eq!(told.given, expected.given, "seed {seed}: {drawn:?}");
        assert_eq!(told.borne, expected.borne, "seed {seed}: {drawn:?}");
        counted(&mut census, &drawn, &codebase, &as_read);
    }
    assert_eq!(below(&census, &FLOORS_IN_MORE_PROJECTS), [], "{census:?}");
}

/// Linking reads small codebases of two to four projects, whose names and listing are drawn, as the reference model reads them.
///
/// Scenario: 200 codebases are drawn from the seeds 0 to 199 by `small`, as the reference model draws those that it reads on every order of their roots: two to four projects under drawn names and listed in a drawn order, each giving its own folder as its root, save that in four of eight one project gives two roots, two projects give one root, one project stands inside another, or two projects each give both their folders, each in a drawn order. Each root holds one first part as nothing, a folder with no `__init__.py`, a module, a regular package or a package that extends its path, one part under it as one of the five, and files that each ask one import statement, at the top of the root, inside the packages and in an `__init__.py`, which one in four binds the name that a statement imports. Each is given to the model, and to `link` as files with their facts and with what is found of its roots, twice, each time in a shuffled order, and what `link` gives is asked the names that several files bear, frozen and opened.
///
/// Expected behavior:
/// - the codebase linked again, its files in another order, freezes to the same bytes;
/// - the edges between files are the model's, each with its certainty, its hop word and its label, and so are the edges into external packages and the missing imports, each failing as the model's does;
/// - each file has the module name that the model gives it, or none;
/// - the dotted names that give something are those that the model gives some file something for, each with every file that it gives one of them;
/// - the names that several files bear are the model's, each with its files and with its way;
/// - no consequence of the rule that `several/census.rs` counts is drawn less often than its floor.
#[test]
fn linking_reads_small_codebases_of_shuffled_projects_as_the_model_reads_them() {
    let mut census = [0_usize; COUNTS];
    for seed in 0..200 {
        let mut rng = Rng::with_seed(seed);
        let drawn = small(&mut rng);
        let codebase = drawn.modelled();
        let as_read = read(&codebase);
        let expected = modelled(&drawn, &codebase, &as_read);

        let (told, same_bytes) = linked(&drawn, &mut rng).unwrap();

        assert!(same_bytes, "seed {seed}");
        assert_eq!(told.edges, expected.edges, "seed {seed}: {drawn:?}");
        assert_eq!(told.outside, expected.outside, "seed {seed}: {drawn:?}");
        assert_eq!(told.modules, expected.modules, "seed {seed}: {drawn:?}");
        assert_eq!(told.given, expected.given, "seed {seed}: {drawn:?}");
        assert_eq!(told.borne, expected.borne, "seed {seed}: {drawn:?}");
        counted(&mut census, &drawn, &codebase, &as_read);
    }
    assert_eq!(below(&census, &FLOORS_OF_SMALL), [], "{census:?}");
}
