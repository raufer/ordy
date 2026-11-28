// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking held equal to the reference model's reading where several projects give the roots and several files bear one name, on codebases drawn from seeds (2.36 to 2.40 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use fastrand::Rng;
use model::Imported;
use model::graph::Certainty;
use model::written::{AsRead, Given, Way, look_up, module_name, read};
use ordy_graph::{Graph, Head};

use crate::link::{Outside, built, edges, given_to_some_file, outside};
use crate::written::modelled::asked;
use crate::written::{Layout, Written, in_projects};

/// Returns how many files of `drawn` are of a project that stands inside
/// another project than the top, and how many are of a project that
/// gives a root that an earlier project gives too.
fn placed(drawn: &Written) -> (usize, usize) {
    let Layout::Projects(projects) = drawn.layout else {
        return (0, 0);
    };
    let holds = |folder: &str, path: &str| {
        folder == "."
            || path
                .strip_prefix(folder)
                .is_some_and(|rest| rest.starts_with('/'))
    };
    let mut counts = (0, 0);
    for path in &drawn.paths {
        let own = projects
            .iter()
            .enumerate()
            .filter(|(_, (folder, _))| holds(folder, path))
            .max_by_key(|(_, (folder, _))| if *folder == "." { 0 } else { folder.len() });
        let Some((at, (folder, roots))) = own else {
            continue;
        };
        let inside = projects
            .iter()
            .any(|(outer, _)| *outer != "." && outer != folder && holds(outer, folder));
        let earlier = projects.iter().take(at).flat_map(|(_, roots)| roots.iter());
        let shared = earlier.into_iter().any(|root| roots.contains(root));
        counts.0 += usize::from(inside);
        counts.1 += usize::from(shared);
    }
    counts
}

/// Adds to `census` what `drawn`, read by the model as `as_read` from
/// `codebase`, holds of what the rule of kinds exists for.
fn counted(census: &mut [usize; 9], drawn: &Written, codebase: &model::Codebase, as_read: &AsRead) {
    let of = |way: Way| as_read.borne.values().filter(move |borne| borne.way == way);
    let inits: BTreeSet<&String> = of(Way::NamespacePackage)
        .flat_map(|borne| borne.files.iter())
        .collect();
    census[0] += of(Way::NamespacePackage).count();
    census[1] += of(Way::SeveralProjects).count();
    let possible = |edge: &&model::graph::Edge| edge.certainty == Certainty::Possible;
    census[2] += as_read
        .edges
        .iter()
        .filter(possible)
        .filter(|edge| inits.contains(&edge.to))
        .count();
    for (path, import) in &codebase.imports {
        let Some(module) = asked(&import.imported, path, codebase) else {
            continue;
        };
        let name = match &import.imported {
            Imported::Name { name, .. } => format!("{module}.{name}"),
            Imported::Module { .. } | Imported::Star { .. } => module,
        };
        let looked = look_up(&name, path, codebase);
        census[3] += usize::from(looked.len() > 1);
        let among = |files: &Vec<String>| files.len() > 1 && files.contains(path);
        let own = looked.iter().any(|looked| {
            let given = matches!(&looked.gives, Given::Several(files) if among(files));
            given || looked.on_the_way.iter().any(among)
        });
        census[4] += usize::from(own);
    }
    census[5] += as_read
        .external
        .iter()
        .filter(|edge| edge.package.contains('.'))
        .count();
    let (inside, shared) = placed(drawn);
    census[6] += inside;
    census[7] += shared;
    census[8] += drawn
        .paths
        .iter()
        .filter(|path| path.ends_with("__init__.py"))
        .filter(|path| {
            codebase
                .binds
                .contains(&((*path).clone(), "__path__".to_owned()))
        })
        .filter(|path| module_name(path, codebase).is_some())
        .count();
}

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
/// - the draws hold at least 100 names that the `__init__.py` files of a namespace package bear and 400 that a regular package or a module of several projects bears; 600 possible edges to an `__init__.py` of a namespace package; 60 imports read once in each of several projects; 130 imports of an `__init__.py` that meet the several `__init__.py` of its own package; 600 edges into external packages named by a dotted name; 150 files of a project inside a project, and 700 of a project that gives a root that an earlier one gives too; and 350 `__init__.py` that bind `__path__` and bear a name.
#[test]
fn linking_reads_several_projects_and_each_name_that_several_files_bear_as_the_model_reads_them() {
    let mut census = [0_usize; 9];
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
    let floors = [100, 400, 600, 60, 130, 600, 150, 700, 350];
    for (count, floor) in census.iter().zip(floors) {
        assert!(*count >= floor, "{census:?}");
    }
}
