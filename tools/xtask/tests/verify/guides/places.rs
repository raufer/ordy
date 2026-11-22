// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded cases of where a hub stands and what stands beside it: a
//! folder whose name opens with a dot, a folder under the contexts that the
//! map does not name, a symbolic link, a name in another case, and a
//! `CLAUDE.md`.

use xtask::finding::Exit;

use super::recorded::{replayed, said};
use crate::fake::heads;

/// What `GUIDE-003` says of a hub where none is owed.
const UNOWED: &str = "No hub is owed here, and none may stand here: the folder is no crate and lies in none, is no folder between a crate and the repository's top, and is no member.";

/// GUIDE-003: a hub in a folder whose name opens with a dot is found, and is the finding it would be anywhere.
///
/// Scenario: the same stand-in, with a hub in `.agents`, where none is owed and which no hub links.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - two findings at that hub's first line: no link reaches it, and no hub is owed there.
#[test]
fn guide_003_a_hub_in_a_folder_whose_name_opens_with_a_dot_is_found() {
    let (run, printed) = replayed(include_str!("../cases/guides/dot.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-001] .agents/AGENTS.md:1",
            "[GUIDE-003] .agents/AGENTS.md:1",
        ]
    );
    assert_eq!(said(&run.out, "[GUIDE-003] .agents/AGENTS.md:1"), UNOWED);
}

/// GUIDE-003: a folder under the contexts that the map does not name, and that holds no crate, has no class, and a hub there is a finding.
///
/// Scenario: a stand-in that also holds `facts`, a crate in the engine's domain; a hub with `## Language` stands in `crates/contexts/notes`, beside the context `engine`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - two findings at that hub's first line: no link reaches it, and no hub is owed there;
/// - the map of `crates/contexts`, as `gen` wrote it before the hub was there, is still current: the folder is no part that a map lists.
#[test]
fn guide_003_a_folder_under_the_contexts_that_the_map_does_not_name_has_no_class() {
    let (run, printed) = replayed(include_str!("../cases/guides/free-context.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-001] crates/contexts/notes/AGENTS.md:1",
            "[GUIDE-003] crates/contexts/notes/AGENTS.md:1",
        ]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/contexts/notes/AGENTS.md:1"),
        UNOWED
    );
}

/// GUIDE-003: a hub that is a symbolic link is a finding.
///
/// Scenario: the same stand-in, where the hub of the program is a symbolic link to a file outside the workspace that holds the hub's text.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at the hub's first line, which says that a hub is a file of its own;
/// - nothing else: the text is read through the link, and is in its form.
#[test]
fn guide_003_a_hub_that_is_a_symbolic_link_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/symlink.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[GUIDE-003] crates/hosts/importa/AGENTS.md:1"]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/hosts/importa/AGENTS.md:1"),
        "The hub is a symbolic link, and a hub is a file of its own: what a link leads to may lie outside the repository, and `cargo xtask gen` writes through no link."
    );
}

/// GUIDE-001: a link whose name differs from the file's in case alone leads to nothing.
///
/// Scenario: the same stand-in, where line 5 of the hub of `cli` links `src/LIB.rs`, and the folder lists `lib.rs`; the case was recorded on a file system that opens the file by either name.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at line 5, which names the link and the path it was resolved to.
#[test]
fn guide_001_a_name_in_another_case_leads_to_nothing() {
    let (run, printed) = replayed(include_str!("../cases/guides/case.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[GUIDE-001] crates/faces/cli/AGENTS.md:5"]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-001] crates/faces/cli/AGENTS.md:5"),
        "The link `src/LIB.rs` leads to nothing: no file or folder is at `crates/faces/cli/src/LIB.rs`."
    );
}

/// GUIDE-009: a `CLAUDE.md` in a folder that holds a hub is a finding at that file.
///
/// Scenario: the same stand-in, with a `CLAUDE.md` beside the hub of `cli`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at the file's first line, which names the hub it sits beside.
#[test]
fn guide_009_a_claude_md_beside_a_hub_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/beside.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[GUIDE-009] crates/faces/cli/CLAUDE.md:1"]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-009] crates/faces/cli/CLAUDE.md:1"),
        "`crates/faces/cli/CLAUDE.md` sits beside the hub `crates/faces/cli/AGENTS.md`, and Claude Code then reads it and stops reading the hub."
    );
}
