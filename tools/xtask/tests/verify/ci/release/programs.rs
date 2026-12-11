// SPDX-License-Identifier: MIT OR Apache-2.0
//! The programs that a runner of the release lacks, in one list, and no
//! script of the release's workflow that runs one: a label names a release
//! of a system, and GitHub changes the tools on its image with no change
//! of label, so that a script that runs a program one image lacks fails
//! that job alone, on the day that image arrives.

use std::collections::BTreeSet;

use super::whole::{FILE, WORKFLOW};
use crate::ci::workflow::stated_in;

/// The programs that a runner of the release lacks, which no script of the
/// release runs: `unzip`, which the image of `windows-2025` lacks from its
/// version 20261207.335.1. A script reads a zip file with Python's own
/// `zipfile`, which every runner of the release has as `python3`.
const LACKING: [&str; 1] = ["unzip"];

/// Returns a sentence for each step of the release's workflow, whose text
/// is `text`, whose script holds a program of [`LACKING`] as a word, a word
/// being a run of letters, digits, `_` and `-`, once its text is read; or
/// the one sentence that refuses its text.
pub(crate) fn lacking(text: &str) -> Vec<String> {
    let stated = match stated_in(FILE, text) {
        Ok(stated) => stated,
        Err(refused) => return vec![refused],
    };
    let mut found = Vec::new();
    for job in stated.jobs() {
        for (step, _, script) in stated.steps(&job) {
            let script = script.unwrap_or_default();
            let words: BTreeSet<&str> = script
                .split(|character: char| {
                    !(character.is_ascii_alphanumeric() || character == '_' || character == '-')
                })
                .collect();
            for program in LACKING.iter().filter(|program| words.contains(**program)) {
                found.push(format!(
                    "the step \"{step}\" of `{job}` runs `{program}`, which a runner of the release lacks"
                ));
            }
        }
    }
    found
}

/// No script of the release's workflow runs a program that a runner of the
/// release lacks.
///
/// Scenario: the committed workflow is parsed, and the words of each step's
/// script are set beside the list of programs that a runner of the release
/// lacks.
///
/// Expected behavior:
/// - no step gives a sentence: no script holds `unzip` as a word.
#[test]
fn no_script_of_the_release_runs_a_program_that_a_runner_of_the_release_lacks() {
    assert_eq!(lacking(WORKFLOW), Vec::<String>::new());
}

/// A script that runs `unzip` as the release's scripts ran it, to unpack an
/// archive or to read a wheel's metadata, is found, and so is `unzip` named
/// by its path or by the name of its file on Windows.
///
/// Scenario: in turn, one text of the committed workflow, at its first
/// place, is replaced by a text that runs `unzip`: the unpacking of a
/// tool's archive, which the job `notices` holds first; the reading of a
/// wheel's metadata, which the job `linux` holds first; the reading of the
/// built wheel's metadata in a substitution of a process, in the job
/// `linux`; and the unpacking of the program's archive by `/usr/bin/unzip`
/// and by `unzip.exe`, which the job `linux` holds first.
///
/// Expected behavior:
/// - each text that a plant replaces stands in the committed workflow;
/// - each planted workflow gives exactly the one sentence beside it, which
///   names the step and the job of the plant.
#[test]
fn a_script_that_runs_unzip_is_found_in_each_spelling_and_place() {
    let read = r#"python3 -I -c 'import sys, zipfile; wheel = zipfile.ZipFile(sys.argv[1]); [metadata] = [name for name in wheel.namelist() if name.endswith(".dist-info/METADATA")]; sys.stdout.buffer.write(wheel.read(metadata))'"#;
    let unpacked = r#"python3 -I -m zipfile -e "$archive" "$meta/archive""#;
    let planted = [
        (
            r#"python3 -I -m zipfile -e "$archive" "$work/tools/$tool""#.to_owned(),
            r#"unzip -q "$archive" -d "$work/tools/$tool""#,
            "the step \"Install the release's tools from their rows\" of `notices` runs `unzip`, which a runner of the release lacks",
        ),
        (
            format!(r#"{read} "$found""#),
            r#"unzip -p "$found" '*.dist-info/METADATA'"#,
            "the step \"Hold every artefact to the workspace's version and its floor\" of `linux` runs `unzip`, which a runner of the release lacks",
        ),
        (
            format!(r#"<({read} "$built")"#),
            r#"<(unzip -p "$built" '*.dist-info/METADATA')"#,
            "the step \"Build a wheel from each source distribution\" of `linux` runs `unzip`, which a runner of the release lacks",
        ),
        (
            unpacked.to_owned(),
            r#"/usr/bin/unzip -q "$archive" -d "$meta/archive""#,
            "the step \"Hold every artefact to the workspace's version and its floor\" of `linux` runs `unzip`, which a runner of the release lacks",
        ),
        (
            unpacked.to_owned(),
            r#"unzip.exe -q "$archive" -d "$meta/archive""#,
            "the step \"Hold every artefact to the workspace's version and its floor\" of `linux` runs `unzip`, which a runner of the release lacks",
        ),
    ];

    for (old, new, expected) in planted {
        assert!(WORKFLOW.contains(&old), "{old}");
        assert_eq!(
            lacking(&WORKFLOW.replacen(&old, new, 1)),
            [expected],
            "{new}"
        );
    }
}
