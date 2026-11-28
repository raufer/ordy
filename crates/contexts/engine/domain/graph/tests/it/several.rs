// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking held equal to the reference model's reading where several projects give the roots and several files bear one name, on codebases drawn from seeds (2.36 to 2.53 of `docs/spec/graph.md`).

use std::collections::BTreeMap;

use fastrand::Rng;
use model::written::{Way, module_name, read};
use ordy_graph::{Graph, Head};

use crate::link::{Outside, built, edges, given_to_some_file, outside};
use crate::written::in_projects;

mod census;

use census::{COUNTS, FLOORS, counted};

/// Linking reads a codebase of several projects, and each name that several files bear, as the reference model reads them.
///
/// Scenario: 600 codebases are drawn from the seeds 0 to 599 by `in_projects`: as `written` draws them, under the roots of one of six lists of projects, among them three projects that each give their own folder, a project inside a project, a root that two projects give, and one project of two roots; their folders drawn from few names, and one path in two written again under the other of `src` and `lib`, so that two projects often hold a package or a module of one name; and one `__init__.py` in two binding `__path__` at its top level. Each is given to the model, and to `link` as files with their facts and with what is found of its roots, twice, each time in a shuffled order, and what `link` gives is asked the names that several files bear, frozen and opened.
///
/// Expected behavior:
/// - the codebase linked again, its files in another order, freezes to the same bytes;
/// - the edges between files are the model's, each with its certainty, its hop word and its label, and so are the edges into external packages, each by its package's dotted name, and the missing imports;
/// - each file has the module name that the model gives it, or none;
/// - the dotted names that give something are those that the model gives some file something for, each with every file that it gives one of them;
/// - the names that several files bear are the model's, each with its files in the order of their paths and with its way;
/// - the draws hold at least the floor of each count of `several/census.rs`, in its order: 100 names that the `__init__.py` files of a namespace package bear and 400 that a regular package or a module of several places bears; 600 possible edges to an `__init__.py` of a namespace package; 230 imports read once in each of several places; 130 imports of an `__init__.py` that meet the several of its own package; 600 edges into an external package of a dotted name; 50 imports whose reading turns on their file's project standing inside another; 75 read in a copy under a root that two projects give; 30 that reach a portion with none of the package's `__init__.py`; 20 missing imports of a part that a namespace package lacks under a regular package; 120 imports that take the first portion's file over their own project's; 160 read once in each of several portions of a package that several `__init__.py` bear; 45 `from` statements that name a namespace package's files since one of them makes the name; and 125 that name a module of a package that several `__init__.py` bear.
#[test]
fn linking_reads_several_projects_and_each_name_that_several_files_bear_as_the_model_reads_them() {
    let mut census = [0_usize; COUNTS];
    for seed in 0..600 {
        let mut rng = Rng::with_seed(seed);
        let drawn = in_projects(&mut rng);
        let codebase = drawn.modelled();
        let as_read = read(&codebase);

        let builder = built(&drawn, &mut rng).unwrap();
        let borne = builder.borne();
        let snapshot = builder.freeze().unwrap();
        let again = built(&drawn, &mut rng).unwrap().freeze().unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        assert_eq!(snapshot.as_bytes(), again.as_bytes(), "seed {seed}");
        assert_eq!(edges(&graph), as_read.edges, "seed {seed}: {drawn:?}");
        let (external, missing) = outside(&graph);
        let expected: Outside = as_read
            .external
            .iter()
            .map(|edge| (edge.file.clone(), edge.package.clone(), edge.loads))
            .collect();
        assert_eq!(external, expected, "seed {seed}: {drawn:?}");
        let expected: Outside = as_read
            .missing
            .iter()
            .map(|import| (import.file.clone(), import.name.clone(), import.loads))
            .collect();
        assert_eq!(missing, expected, "seed {seed}: {drawn:?}");
        for path in &drawn.paths {
            let named = graph.file(path).and_then(|file| graph.module(file));
            let expected = module_name(path, &codebase);
            assert_eq!(named, expected.as_deref(), "seed {seed}: {path}");
        }
        let given: BTreeMap<String, Vec<String>> = graph
            .given()
            .map(|(name, given)| {
                let files = graph.files_of(given).into_iter();
                let paths = files.filter_map(|file| graph.path(file)).map(str::to_owned);
                (name.to_owned(), paths.collect())
            })
            .collect();
        assert_eq!(
            given,
            given_to_some_file(&drawn, &codebase),
            "seed {seed}: {drawn:?}"
        );
        let borne: BTreeMap<String, (bool, Vec<String>)> = borne
            .into_iter()
            .map(|(name, borne)| {
                let namespace = borne.way == ordy_graph::Way::NamespacePackage;
                (name, (namespace, borne.files))
            })
            .collect();
        let expected: BTreeMap<String, (bool, Vec<String>)> = as_read
            .borne
            .iter()
            .map(|(name, borne)| {
                let namespace = borne.way == Way::NamespacePackage;
                (name.clone(), (namespace, borne.files.clone()))
            })
            .collect();
        assert_eq!(borne, expected, "seed {seed}: {drawn:?}");
        counted(&mut census, &drawn, &codebase, &as_read);
    }
    for (count, floor) in census.iter().zip(FLOORS) {
        assert!(*count >= floor, "{census:?}");
    }
}
