// SPDX-License-Identifier: MIT OR Apache-2.0
//! The text of each refusal of a freeze, and what a builder prints of itself.

use super::given::edge;
use crate::{BuildError, Builder, Certainty, Kind, Loads};

/// Each refusal of a freeze says what happened and what to do, in two sentences.
///
/// Scenario: each of the sixteen things that make no graph is written as text, with a path, a unit and a dotted name that differ from one another.
///
/// Expected behavior:
/// - each text is exactly the one below: what was given, with each path, unit and dotted name in its own place, and then what to give in its stead.
#[test]
fn each_refusal_of_a_freeze_says_what_happened_and_what_to_do() {
    let text = |text: &str| text.to_owned();
    let (path, unit, module) = (text("a/b.py"), text("core"), text("a..b"));
    let refusals = [
        BuildError::Kinds { path: path.clone() },
        BuildError::Edge { path: path.clone() },
        BuildError::Named { unit: unit.clone() },
        BuildError::Unit {
            unit: unit.clone(),
            path: path.clone(),
        },
        BuildError::Shared {
            path: path.clone(),
            unit,
            other: text("lib"),
        },
        BuildError::Module { path: path.clone() },
        BuildError::EmptyPart { module },
        BuildError::Modules { path: path.clone() },
        BuildError::Gives {
            module: text("a.b"),
            path: path.clone(),
        },
        BuildError::TwiceGiven {
            module: text("a.b"),
        },
        BuildError::Unparented {
            module: text("a.b"),
        },
        BuildError::External { path: path.clone() },
        BuildError::ImportRoot {
            package: text("a.b"),
        },
        BuildError::Missing { path: path.clone() },
        BuildError::MissingName {
            path,
            name: text("a..b"),
        },
        BuildError::TooLarge,
    ];

    let texts = refusals.map(|refusal| refusal.to_string());

    assert_eq!(
        texts,
        [
            "The file `a/b.py` is given as a source file and as a test file. Give each file one kind.",
            "An edge goes from or to `a/b.py`, which is no file of the graph. Give the file, or leave the edge out.",
            "Two units are named `core`. Give each unit a name of its own.",
            "The unit `core` holds `a/b.py`, which is no file of the graph. Give the file, or leave it out of the unit.",
            "The file `a/b.py` is in the units `core` and `lib`. Keep each file in one unit at most.",
            "A module name is given to `a/b.py`, which is no file of the graph. Give the file, or leave its module name out.",
            "The dotted name `a..b` is empty or has an empty part. Give a name of one or more parts joined by dots, none of them empty.",
            "The file `a/b.py` is given two module names. Give each file one module name at most.",
            "The dotted name `a.b` is said to give `a/b.py`, which is no file of the graph. Give the file, or leave out what the name gives.",
            "The dotted name `a.b` is said to give two things. Say once what each dotted name gives: one file, or a package with no file.",
            "The dotted name `a.b` gives something, and the name less its last part gives nothing. Say what each prefix of a name gives: a file, or a package with no file.",
            "An edge into an external package goes from `a/b.py`, which is no file of the graph. Give the file, or leave the edge out.",
            "The external package `a.b` is no import root: it is empty, holds a dot, or is a dotted name that gives something. Name an external package by the first part of a name, where that part gives nothing.",
            "A missing import is given for `a/b.py`, which is no file of the graph. Give the file, or leave the missing import out.",
            "The missing import `a..b` of `a/b.py` is no missing import: it has an empty part; or it is written from the top and is empty, gives something, or has a first part that gives nothing. Give the dotted name that was looked up, whose first part gives something, or the name as it is written, with its dots.",
            "The graph holds more files, edges, labels, external packages or text than a snapshot counts. Freeze a part of the codebase.",
        ]
    );
}

/// Two builders of one content print the same.
///
/// Scenario: two builders are each given the same 20 files, the same 20 edges between them by 20 labels, one from each file to the next by a label of its own and one from the first file to the last by an import statement, and one unit, in the same order, and each is printed with `Debug`.
///
/// Expected behavior:
/// - the two print the same text;
/// - the text holds the first path given before the last.
#[test]
fn two_builders_of_one_content_print_the_same() {
    let given = || {
        let mut builder = Builder::default();
        let paths: Vec<String> = (0..20).map(|file| format!("p{file:02}.py")).collect();
        for path in &paths {
            builder.file(path, Kind::Source);
        }
        for (from, pair) in paths.windows(2).enumerate() {
            let label = format!("label {from}");
            builder.edge(
                &pair[0],
                &pair[1],
                Certainty::Certain,
                Loads::Later,
                &label,
                None,
            );
        }
        edge(&mut builder, "p00.py", "p19.py");
        builder.unit("all", &["p00.py", "p19.py"]);
        format!("{builder:?}")
    };

    let (first, second) = (given(), given());

    assert_eq!(first, second);
    let (start, end) = (first.find("p00.py").unwrap(), first.find("p19.py").unwrap());
    assert!(start < end, "{first}");
}
