// SPDX-License-Identifier: MIT OR Apache-2.0
//! The twelve canonical cases, as committed: each holds on the reference model, names the delivery that turns its second layer green, and hands the words it states under bash and under zsh.

use std::path::Path;

use model::Model;

use crate::case::checked;
use crate::second::{SHELLS, handed};

/// The canonical cases, each by its file's name under `docs/spec/cases/`.
const CASES: [&str; 12] = [
    "u01-first-hour.md",
    "u02-layered-monorepo.md",
    "u03-moved-contracts.md",
    "u04-one-import-many-pairs.md",
    "u05-selection.md",
    "u06-an-agent-s-plan.md",
    "u07-one-debt-item.md",
    "u08-beyond-the-primitives.md",
    "u09-import-time-budget.md",
    "u10-the-widest-hub.md",
    "u11-two-agents.md",
    "u12-a-small-library.md",
];

/// The folder of the specification's cases holds the twelve canonical cases and no other file.
///
/// Scenario: the names of the files of `docs/spec/cases/` are listed and sorted, beside the twelve names of `CASES`, in this file.
///
/// Expected behavior:
/// - the folder holds exactly the twelve files that `CASES` names.
#[test]
fn the_folder_of_the_cases_holds_the_twelve_canonical_cases() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/cases");

    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();

    assert_eq!(names, CASES);
}

/// Every canonical case holds on the reference model, and its second layer names a delivery.
///
/// Scenario: each case that `CASES` names is read from `docs/spec/cases/` and checked whole on the reference model: its first layer judged, its second layer read.
///
/// Expected behavior:
/// - no case gives a failure;
/// - every case's second layer names a delivery and at least one command line.
#[test]
fn every_canonical_case_holds_on_the_reference_model() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/cases");

    let mut failures = Vec::new();
    let mut named = Vec::new();
    for name in CASES {
        let text = std::fs::read_to_string(folder.join(name)).unwrap();
        match checked(&format!("docs/spec/cases/{name}"), &text, &Model) {
            Ok((_, delivery, lines)) => {
                named.push((name, !delivery.is_empty() && !lines.is_empty()));
            }
            Err(found) => failures.extend(found),
        }
    }

    assert_eq!(failures, Vec::<String>::new(), "{}", failures.join("\n"));
    assert_eq!(named, CASES.map(|name| (name, true)));
}

/// Every command line of a canonical case hands the words it states, under bash and under zsh.
///
/// Scenario: each line of the second layer of each case that `CASES` names is run under the two shells of `SHELLS`, in an empty folder, with `importa` handing its words to the stand-in program `words`.
///
/// Expected behavior:
/// - no line fails, under either shell, and each hands exactly the words its case states;
/// - the cases give 27 lines in all.
#[test]
fn every_command_line_of_a_case_hands_its_words_under_bash_and_under_zsh() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec/cases");
    let empty = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cases/empty");
    std::fs::create_dir_all(&empty).unwrap();

    let mut failures = Vec::new();
    let mut run = 0;
    for name in CASES {
        let text = std::fs::read_to_string(folder.join(name)).unwrap();
        let case = format!("docs/spec/cases/{name}");
        let (_, _, lines) = checked(&case, &text, &Model).unwrap();
        for line in &lines {
            failures.extend(handed(
                &case,
                line,
                &SHELLS,
                Path::new(env!("CARGO_BIN_EXE_words")),
                &empty,
            ));
            run += 1;
        }
    }

    assert_eq!(failures, Vec::<String>::new(), "{}", failures.join("\n"));
    assert_eq!(run, 27);
}
