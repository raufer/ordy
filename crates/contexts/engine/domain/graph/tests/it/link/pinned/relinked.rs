// SPDX-License-Identifier: MIT OR Apache-2.0
//! Relinking held equal to linking on the pin's inputs, whose census
//! reaches every mechanism that linking reads: each file of each input,
//! relinked with a few others alone, has what the input linked whole
//! gives it.

use std::collections::{BTreeMap, BTreeSet};

use facts::Facts;
use ordy_graph::{
    BASEDIR, CONFTEST, Codebase, DECLARED, DISCOVERY, Graph, Head, Kind, STRING, Written as File,
    kind, link,
};

use super::super::relink::{relinked, rows};
use super::inputs;

/// How many files of an input are relinked at a time.
const FOUR: usize = 4;

/// Each file of each input of the pin, relinked with a few others alone, has what linking the whole input gives it.
///
/// Scenario: each input of the pin whose roots are found, as the pin finds them, and that links and freezes is linked whole; then its files are relinked four at a time, in the order of their paths, first with their own facts and then with the facts of each file that a round wanted, every other file given facts that say nothing.
///
/// Expected behavior:
/// - each relinking comes to a round that wants no file, each round before it wanting a file not yet read;
/// - each file has the module name, the edges, each with its target, certainty, hop word, label and line, and the edges into external packages, each with its package's name, hop word and line, that the input linked whole gives it;
/// - the files relinked hold edges of a string, of a call that lists modules, of a declaration, of a conftest and through a basedir, each in at least one file.
#[test]
fn each_file_of_the_pins_inputs_relinked_four_at_a_time_has_what_linking_the_whole_input_gives_it()
{
    let mut labels: BTreeMap<String, usize> = BTreeMap::new();
    for (at, input) in inputs().iter().enumerate() {
        let Ok(found) = input.found() else {
            continue;
        };
        let files: Vec<(&str, Kind, &Facts)> = input
            .paths
            .iter()
            .zip(&input.facts)
            .map(|(path, facts)| (path.as_str(), kind(path), facts))
            .collect();
        let written = files.iter().map(|(path, kind, facts)| File {
            path,
            kind: *kind,
            facts,
        });
        let codebase = Codebase {
            files: written.collect(),
            found: &found,
            lazy: input.lazy,
        };
        let Some(snapshot) = link(&codebase).ok().and_then(|built| built.freeze().ok()) else {
            continue;
        };
        let whole: Graph<'_, Head> = Graph::of(&snapshot);
        let paths: BTreeSet<&str> = files.iter().map(|(path, _, _)| *path).collect();
        let paths: Vec<&str> = paths.into_iter().collect();
        for group in paths.chunks(FOUR) {
            let linked: BTreeSet<&str> = group.iter().copied().collect();

            let gave = relinked(&files, &found, input.lazy, &linked);

            let gave = gave.unwrap_or_else(|why| panic!("input {at}, {group:?}: {why}"));
            for path in group {
                let expected = rows(&whole, path);
                assert_eq!(
                    gave.rows.get(*path),
                    Some(&expected),
                    "input {at}: the edges of `{path}`"
                );
                let labelled: BTreeSet<&String> =
                    expected.edges.iter().map(|edge| &edge.3).collect();
                for label in labelled {
                    *labels.entry(label.clone()).or_default() += 1;
                }
            }
        }
    }
    for label in [STRING, DISCOVERY, DECLARED, CONFTEST, BASEDIR] {
        let count = labels.get(label).copied().unwrap_or_default();
        assert!(
            count >= 1,
            "files relinked with a `{label}` edge: {count} of {labels:?}"
        );
    }
}
