// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the stage `guides` does around its judgments, on the fake tree: when
//! it runs, which hubs it judges, what it reads of the base for a hub that
//! the change grew, and what it says when it cannot read.

use std::path::Path;

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, MAP, exits, heads, run, tool_lines};

/// The hub of `tools` in the fake tree, and of `crates`.
const TOOLS: &str = "/r/tools/AGENTS.md";
const CRATES: &str = "/r/crates/AGENTS.md";

/// The hub of `crates` with a fault: the workspace hub, with no `## Language`.
const NO_LANGUAGE: &str = "The workspace.\n";

/// What the fault of [`NO_LANGUAGE`] gives.
const NO_LANGUAGE_FOUND: &str = "[GUIDE-003] crates/AGENTS.md:1";

/// The note of the stage `guides`, as `verify` printed it.
fn note(err: &[String]) -> Option<&str> {
    err.iter()
        .map(String::as_str)
        .find(|line| line.starts_with("note: `guides` "))
}

/// The hub of `tools`, a hub of 700 tokens at most, in its form, with one
/// rule that brings it to `tokens` tokens exactly.
fn tools_hub(tokens: usize) -> String {
    let hub = "The tools.\n\n## Rules\n\n- \n\n## Map\n\n<!-- begin generated map -->\n- [`xtask/`](xtask/AGENTS.md): the tool.\n<!-- end generated map -->\n";
    let fill = tokens * 4 - hub.chars().count();
    hub.replace("- \n", &format!("- {}\n", "a".repeat(fill)))
}

/// The fake tree in git, where the one changed path is the hub of `tools`,
/// which holds `tokens` tokens; at the base git lists `listed` for it, and
/// shows `shown` as its text.
fn grown(tokens: usize, listed: &str, shown: &str) -> Fake {
    Fake::clean()
        .with_file(TOOLS, &tools_hub(tokens))
        .in_git("M\0tools/AGENTS.md\0", "")
        .answering("git ls-tree", exits(0, listed))
        .answering("git show", exits(0, shown))
}

/// What a hub of `tools` grown past its 2% gives.
const GROWN: &str = "[GUIDE-002] tools/AGENTS.md:1: The change grew the hub to 693 tokens, four characters each, and a hub that a change grows ends 2% under its allowance of 700: 686 at most. — fix: Bring the hub inside its allowance without dropping a rule: move each rule to the hub that owns it, or make it a line that points at the rule's one home.";

/// Outside git, and in a repository with no commit, every hub is judged, and the note says so.
///
/// Scenario: the hub of `crates` has a fault. `verify --fast` runs outside a git repository; then in one with no commit, where git lists the root hub alone as a file it would track.
///
/// Expected behavior:
/// - each run finds the fault, though no changed path lies under `crates`;
/// - outside git the note says that the changed set is unknown, and with no commit that the repository holds none.
#[test]
fn outside_git_and_with_no_commit_every_hub_is_judged_and_the_note_says_so() {
    let outside = Fake::clean().with_file(CRATES, NO_LANGUAGE);
    let first = Fake::clean()
        .with_file(CRATES, NO_LANGUAGE)
        .in_git("", "")
        .answering("quiet main", exits(1, ""))
        .answering("quiet HEAD", exits(1, ""))
        .answering("git ls-files", exits(0, "AGENTS.md\0"));

    let outside = run("verify --fast", &outside);
    let none = run("verify --fast", &first);

    assert_eq!(heads(&outside.out), [NO_LANGUAGE_FOUND]);
    assert_eq!(heads(&none.out), [NO_LANGUAGE_FOUND]);
    assert_eq!(
        note(&outside.err),
        Some(
            "note: `guides` ran in 0.00 s, with 1 finding(s) and 0 failed tool(s). The changed set is unknown, so it judged every hub."
        )
    );
    assert_eq!(
        note(&none.err),
        Some(
            "note: `guides` ran in 0.00 s, with 1 finding(s) and 0 failed tool(s). The repository holds no commit, so it judged every hub."
        )
    );
}

/// A change that touches nothing the stage watches leaves it asleep, and its note says what it watches.
///
/// Scenario: in git, the one changed path is a page of the specification, and the hub of `crates` has a fault.
///
/// Expected behavior:
/// - the stage does not run, and the fault is not found;
/// - its note names each kind of path that wakes it.
#[test]
fn a_change_that_touches_nothing_the_stage_watches_leaves_it_asleep() {
    let fake = Fake::clean()
        .with_file(CRATES, NO_LANGUAGE)
        .in_git("M\0docs/spec/output.md\0", "");

    let run = run("verify --fast", &fake);

    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(
        note(&run.err),
        Some(
            "note: `guides` did not run. The change touches no hub, no `CLAUDE.md`, no skill, pattern or rule card, no skill or command file of a harness, no file at the top that `GUIDE-001` reads, not `crates/map.toml`, no manifest, no Rust file and no Python source of the member, and deletes nothing."
        )
    );
}

/// A change judges the hubs above its paths, and no other.
///
/// Scenario: the hub of `crates` has a fault. In git, the one changed path is first the hub of `tools`, then the hub of `crates`.
///
/// Expected behavior:
/// - for the change under `tools` the stage runs, finds nothing, and its note says which hubs it judged;
/// - for the change to the hub of `crates` it finds the fault.
#[test]
fn a_change_judges_the_hubs_above_its_paths_and_no_other() {
    let elsewhere = Fake::clean()
        .with_file(CRATES, NO_LANGUAGE)
        .in_git("M\0tools/AGENTS.md\0", "");
    let there = Fake::clean()
        .with_file(CRATES, NO_LANGUAGE)
        .in_git("M\0crates/AGENTS.md\0", "");

    let elsewhere = run("verify --fast", &elsewhere);
    let there = run("verify --fast", &there);

    assert_eq!(elsewhere.out, Vec::<String>::new());
    assert_eq!(
        note(&elsewhere.err),
        Some(
            "note: `guides` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). It judged the hubs above each changed path, and the hubs owed there."
        )
    );
    assert_eq!(heads(&there.out), [NO_LANGUAGE_FOUND]);
}

/// A change judges nothing of a hub outside the hubs above its paths: not what it names, not a hub that is missing, not a hub that no link reaches.
///
/// Scenario: the tool's hub is gone, so that the map of `tools` links nothing; and a hub that nothing links stands in `src/map`, a folder of the tool. In git, the one changed path is the hub of `crates`, which is in its form. Then the same tree is judged outside git.
///
/// Expected behavior:
/// - for the change to the hub of `crates`, the stage runs and finds nothing;
/// - outside git, where every hub is judged, the same tree gives four findings: the dead link and the stale map of `tools`, the tool's missing hub, and the hub that no link reaches.
#[test]
fn a_change_judges_nothing_of_a_hub_outside_the_hubs_above_its_paths() {
    let faulty = || {
        let mut fake =
            Fake::clean().with_file("/r/tools/xtask/src/map/AGENTS.md", "The map lint.\n");
        fake.files
            .retain(|(path, _)| path != Path::new("/r/tools/xtask/AGENTS.md"));
        fake
    };

    let changed = run(
        "verify --fast",
        &faulty().in_git("M\0crates/AGENTS.md\0", ""),
    );
    let whole = run("verify --fast", &faulty());

    assert_eq!(changed.out, Vec::<String>::new());
    assert!(note(&changed.err).is_some_and(|line| line.starts_with("note: `guides` ran in")));
    assert_eq!(
        heads(&whole.out),
        [
            "[GUIDE-001] tools/AGENTS.md:6",
            "[GUIDE-003] tools/AGENTS.md:6",
            "[GUIDE-003] tools/xtask/AGENTS.md:1",
            "[GUIDE-001] tools/xtask/src/map/AGENTS.md:1",
        ]
    );
}

/// A change that touches no hub asks git for nothing of the base.
///
/// Scenario: in git, the one changed path is the map, which wakes the stage and is no hub.
///
/// Expected behavior:
/// - the stage runs and finds nothing;
/// - git is asked for no tree and no file of the base.
#[test]
fn a_change_that_touches_no_hub_asks_git_for_nothing_of_the_base() {
    let fake = Fake::clean().in_git("M\0crates/map.toml\0", "");

    let run = run("verify --fast", &fake);

    assert_eq!(run.out, Vec::<String>::new());
    assert!(note(&run.err).is_some_and(|line| line.starts_with("note: `guides` ran in")));
    assert!(!fake.ran("git ls-tree") && !fake.ran("git show"));
}

/// A deleted file wakes the stage for the hubs above it, which may name it.
///
/// Scenario: line 11 of the hub of `tools` names `xtask/old.md` in a code span. In git, the one changed path is that file, deleted; then the same file, changed and still there.
///
/// Expected behavior:
/// - for the deletion the stage runs, and the path that names nothing is one `GUIDE-001` finding at line 11;
/// - the deletion is also one `GUIDE-011` finding at the tool's hub, the nearest above the file, which the change does not bring;
/// - for the file changed and still there the stage does not run.
#[test]
fn a_deleted_file_wakes_the_stage_for_the_hubs_above_it() {
    let hub = "The tools.\n\n## Map\n\n<!-- begin generated map -->\n- [`xtask/`](xtask/AGENTS.md): the tool.\n<!-- end generated map -->\n\n## Pointers\n\n- `xtask/old.md`\n";
    let deleted = Fake::clean()
        .with_file(TOOLS, hub)
        .in_git("D\0tools/xtask/old.md\0", "");
    let kept = Fake::clean()
        .with_file(TOOLS, hub)
        .with_file("/r/tools/xtask/old.md", "A page.\n")
        .in_git("M\0tools/xtask/old.md\0", "");

    let deleted = run("verify --fast", &deleted);
    let kept = run("verify --fast", &kept);

    assert_eq!(
        deleted.out,
        [
            "[GUIDE-001] tools/AGENTS.md:11: The path `xtask/old.md` names nothing: no file or folder is at `tools/xtask/old.md` or `xtask/old.md`. — fix: Name the present path of what it means, or remove the line when the thing is gone.",
            "[GUIDE-011] tools/xtask/AGENTS.md:1: The change removes `tools/xtask/old.md`, and this hub, the nearest above, is not in the change: what it says of its part may no longer hold. — fix: Read the hub against the change and commit what it must say now; or, where it says nothing that the change makes false, add the trailer `Guides-Ack: tools/xtask/AGENTS.md, <reason>` to a commit of the branch."
        ]
    );
    assert_eq!(kept.out, Vec::<String>::new());
    assert!(note(&kept.err).is_some_and(|line| line.starts_with("note: `guides` did not run.")));
}

/// A hub is grown when it holds more characters than at the base, or when the base holds none.
///
/// Scenario: in git, the one changed path is the hub of `tools`, which holds 693 tokens: inside the 700 of a hub, and past the 686 of a grown one. At the base the hub held 45 characters; then one character fewer than it holds; then the same 693 tokens; then git lists no such file there. Last, the hub holds 686 tokens, and 45 characters at the base.
///
/// Expected behavior:
/// - grown from a shorter text, by many characters or by one, and new, the hub is one finding that names the 693 tokens and the 686;
/// - for the new hub git is asked for no text: it lists none, and a `git show` of a path that the base lacks would fail; the run exits `1`;
/// - with as many characters at the base it is not grown, and gives nothing;
/// - grown to 686 tokens exactly, it gives nothing.
#[test]
fn a_hub_is_grown_when_it_holds_more_than_at_the_base_or_the_base_holds_none() {
    let listed = "tools/AGENTS.md\0";
    let short = "The tools.\n\n## Map\n\nA map written by hand.\n";

    let longer = run("verify --fast", &grown(693, listed, short));
    let one_fewer = tools_hub(693).replacen('a', "", 1);
    let by_one = run("verify --fast", &grown(693, listed, &one_fewer));
    let same = run("verify --fast", &grown(693, listed, &tools_hub(693)));
    let absent = Answer::Exits(
        128,
        String::new(),
        "fatal: path 'tools/AGENTS.md' does not exist in '0123456789ab'\n".to_owned(),
    );
    let unlisted = grown(693, "", "").answering("git show", absent);
    let new = run("verify --fast", &unlisted);
    let at = run("verify --fast", &grown(686, listed, short));

    assert_eq!(longer.out, [GROWN]);
    assert_eq!(by_one.out, [GROWN]);
    assert_eq!(same.out, Vec::<String>::new());
    assert_eq!(new.out, [GROWN]);
    assert_eq!(new.exit, Exit::Findings);
    assert!(unlisted.ran("git ls-tree") && !unlisted.ran("git show"));
    assert_eq!(at.out, Vec::<String>::new());
}

/// Under `--all` every hub is judged, and a hub that the change grew is still read against the base.
///
/// Scenario: the same grown hub of `tools`, and a fault in the hub of `crates`, which no changed path lies under; `verify --all --fast` runs.
///
/// Expected behavior:
/// - the fault under `crates` is found, since every hub is judged;
/// - the grown hub is found too, held to the 686 tokens of a hub that the change grew.
#[test]
fn under_all_every_hub_is_judged_and_a_grown_hub_is_still_read_against_the_base() {
    let fake = grown(693, "tools/AGENTS.md\0", "The tools.\n").with_file(CRATES, NO_LANGUAGE);

    let run = run("verify --all --fast", &fake);

    assert_eq!(
        heads(&run.out),
        [NO_LANGUAGE_FOUND, "[GUIDE-002] tools/AGENTS.md:1"]
    );
    assert!(run.out.contains(&GROWN.to_owned()));
}

/// A base that git cannot read is git's failure, and no hub is held to the 2% then.
///
/// Scenario: the same grown hub of `tools`, where `git ls-tree` ends with 128 and a line that opens with `fatal:` and names an object that git does not hold.
///
/// Expected behavior:
/// - the run finds nothing and exits `2`: the hub, inside its allowance, is not held to the 2%;
/// - one line names `git`, says what was being read, gives git's own reason, and how to read its error.
#[test]
fn a_base_that_git_cannot_read_is_git_s_failure() {
    let refused = Answer::Exits(
        128,
        String::new(),
        "fatal: Not a valid object name 0123456789ab\nusage: git ls-tree\n".to_owned(),
    );
    let fake = grown(693, "", "").answering("git ls-tree", refused);

    let run = run("verify --fast", &fake);

    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `git` failed: `git ls-tree` failed while the hubs' text at the base, which tells which hub the change grew, was read. It printed: fatal: Not a valid object name 0123456789ab. — fix: Run `git ls-tree` in the repository to read its error, and correct what stops it; a shallow history needs `git fetch --deepen`."
        ]
    );
}

/// A `git` that cannot start, and a `git show` that fails for a hub the base holds, are git's failure too.
///
/// Scenario: the same grown hub of `tools`. First no program answers `git ls-tree`; then git lists the hub at the base, and `git show` ends with 128 and a line that opens with `fatal:`.
///
/// Expected behavior:
/// - each run exits `2` with nothing found;
/// - the first line names `git ls-tree`, and says that the program was not found;
/// - the second names `git show`, with git's reason, and its fix names a shallow history, since git's words are of an object it does not hold.
#[test]
fn a_git_that_cannot_start_or_cannot_show_a_hub_is_git_s_failure() {
    let missing = grown(693, "", "").answering("git ls-tree", Answer::Missing);
    let refused = Answer::Exits(128, String::new(), "fatal: bad object\n".to_owned());
    let unshown = grown(693, "tools/AGENTS.md\0", "").answering("git show", refused);

    let missing = run("verify --fast", &missing);
    let unshown = run("verify --fast", &unshown);

    assert_eq!(
        (missing.exit, unshown.exit),
        (Exit::ToolFailed, Exit::ToolFailed)
    );
    assert_eq!(
        tool_lines(&missing.err),
        [
            "tool `git` failed: `git ls-tree` failed while the hubs' text at the base, which tells which hub the change grew, was read. The program `git` was not found on `PATH`. — fix: Run `git ls-tree` in the repository to read its error, and correct what stops it."
        ]
    );
    assert_eq!(
        tool_lines(&unshown.err),
        [
            "tool `git` failed: `git show` failed while the hubs' text at the base, which tells which hub the change grew, was read. It printed: fatal: bad object. — fix: Run `git show` in the repository to read its error, and correct what stops it; a shallow history needs `git fetch --deepen`."
        ]
    );
}

/// In a repository with no commit, a hub that git would track counts as grown, and no base is asked for.
///
/// Scenario: a repository with no commit, where the hub of `tools` holds 693 tokens. Git lists that hub among the files it would track; then it lists the root hub alone.
///
/// Expected behavior:
/// - listed, the hub is held to the 686 tokens of a grown one: one finding;
/// - not listed, it is not part of the change, and its 693 tokens are inside its allowance;
/// - on neither machine is git asked for a tree or a file of a base.
#[test]
fn with_no_commit_a_hub_that_git_would_track_counts_as_grown() {
    let first = |listed: &str| {
        Fake::clean()
            .with_file(TOOLS, &tools_hub(693))
            .in_git("", "")
            .answering("quiet main", exits(1, ""))
            .answering("quiet HEAD", exits(1, ""))
            .answering("git ls-files", exits(0, listed))
    };
    let (listed, unlisted) = (first("tools/AGENTS.md\0"), first("AGENTS.md\0"));

    let grown = run("verify --fast", &listed);
    let kept = run("verify --fast", &unlisted);

    assert_eq!(grown.out, [GROWN]);
    assert_eq!(kept.out, Vec::<String>::new());
    for machine in [&listed, &unlisted] {
        assert!(!machine.ran("git ls-tree") && !machine.ran("git show"));
    }
}

/// A map with a fault, or one that cannot be read, is the tool's failure here, and no hub is judged.
///
/// Scenario: the hub of `crates` has a fault. The map is first text that is no TOML, then missing.
///
/// Expected behavior:
/// - each run prints the map's own finding and nothing of the hubs;
/// - one line of the tool says why no hub was judged: the map's fault, or the file that cannot be read.
#[test]
fn a_map_with_a_fault_is_the_tool_s_failure_and_no_hub_is_judged() {
    let faulty = Fake::clean()
        .with_file(CRATES, NO_LANGUAGE)
        .with_file(MAP.0, "rows = [\n");
    let mut missing = Fake::clean().with_file(CRATES, NO_LANGUAGE);
    missing.files.retain(|(path, _)| path != Path::new(MAP.0));

    let faulty = run("verify --fast", &faulty);
    let missing = run("verify --fast", &missing);

    assert_eq!(heads(&faulty.out), ["[map] crates/map.toml:1"]);
    assert_eq!(heads(&missing.out), ["[map] crates/map.toml:1"]);
    assert_eq!(
        tool_lines(&faulty.err),
        [
            "tool `xtask` failed: The map `crates/map.toml` has a fault, so the rows', contexts' and layers' lines of the hubs are unknown, and no hub was judged. — fix: Correct the `[map]` findings, and run `cargo xtask verify` again."
        ]
    );
    assert_eq!(
        tool_lines(&missing.err),
        [
            "tool `xtask` failed: The file `crates/map.toml` cannot be read: No such file or directory. — fix: Make `crates/map.toml` readable, and run `cargo xtask verify` again."
        ]
    );
}

/// A crate's first doc paragraph, reworded, leaves its hub and the map above it stale; a paragraph that is only wrapped does not.
///
/// Scenario: in git, the one changed path is the tool's `src/lib.rs`. Its first doc paragraph reads another sentence than the hub of the tool and the map of `tools` hold; then it reads the same sentence, wrapped over two lines.
///
/// Expected behavior:
/// - reworded: one finding at line 6 of the hub of `tools`, the map's line, and one at line 1 of the tool's hub, which names the file and gives the sentence;
/// - wrapped: nothing, since the paragraph is read as one line.
#[test]
fn a_crate_s_first_doc_paragraph_reworded_leaves_its_hub_and_the_map_above_stale() {
    let source = "/r/tools/xtask/src/lib.rs";
    let changed = |text: &str| {
        let fake = Fake::clean()
            .with_file(source, text)
            .in_git("M\0tools/xtask/src/lib.rs\0", "");
        run("verify --fast", &fake).out
    };

    let reworded = changed("//! The tool, said another way.\n//!\n//! More.\n");
    let wrapped = changed("//! The\n//! tool.\n//!\n//! More.\n");

    assert_eq!(
        reworded,
        [
            "[GUIDE-003] tools/AGENTS.md:6: The generated map differs from this line on from what the parts under the folder give: `cargo xtask gen` writes 1 line(s) between the markers, and the hub holds 1. — fix: Run `cargo xtask gen`, and commit what it writes.",
            "[GUIDE-003] tools/xtask/AGENTS.md:1: The hub's first line is not its part's own line, the first `//!` paragraph of `tools/xtask/src/lib.rs`, which reads: The tool, said another way. — fix: Run `cargo xtask gen`, and commit what it writes.",
        ]
    );
    assert_eq!(wrapped, Vec::<String>::new());
}

/// A `CLAUDE.md` beside a hub wakes the stage and is a finding at that file; one in a folder with no hub is none.
///
/// Scenario: in git, the one changed path is a `CLAUDE.md` in `tools`, which holds a hub; then one in `tools/xtask/src`, which holds none.
///
/// Expected behavior:
/// - beside the hub of `tools`, the stage runs, and the file is one `GUIDE-009` finding at its first line, which names the hub;
/// - in the folder with no hub, the stage runs and finds nothing.
#[test]
fn a_claude_md_beside_a_hub_wakes_the_stage_and_is_a_finding() {
    let beside = Fake::clean()
        .with_file("/r/tools/CLAUDE.md", "See AGENTS.md.\n")
        .in_git("", "tools/CLAUDE.md\0");
    let alone = Fake::clean()
        .with_file("/r/tools/xtask/src/CLAUDE.md", "See AGENTS.md.\n")
        .in_git("", "tools/xtask/src/CLAUDE.md\0");

    let beside = run("verify --fast", &beside);
    let alone = run("verify --fast", &alone);

    assert_eq!(
        beside.out,
        [
            "[GUIDE-009] tools/CLAUDE.md:1: `tools/CLAUDE.md` sits beside the hub `tools/AGENTS.md`, and Claude Code then reads it and stops reading the hub. — fix: Move each of its lines to the hub, to the section that owns it, and remove the file."
        ]
    );
    assert_eq!(alone.out, Vec::<String>::new());
    assert!(note(&alone.err).is_some_and(|line| line.starts_with("note: `guides` ran in")));
}

/// A hub that is a symbolic link is a finding, and is still read through the link.
///
/// Scenario: on the fake tree the hub of the tool is a symbolic link, and the tool's first doc line reads another sentence than that hub holds, so that the hub and the map of `tools` are stale. `verify --fast` runs outside git.
///
/// Expected behavior:
/// - three findings: the stale map of `tools`, and two at the first line of the tool's hub;
/// - one of the two is the link, which says that a hub is a file of its own and what to do.
#[test]
fn a_hub_that_is_a_symbolic_link_is_a_finding_and_is_still_read_through_the_link() {
    let hub = "/r/tools/xtask/AGENTS.md";
    let fake = Fake::clean()
        .with_file(
            "/r/tools/xtask/src/lib.rs",
            "//! The tool, said another way.\n",
        )
        .linking(hub);

    let verified = run("verify --fast", &fake);

    assert_eq!(
        heads(&verified.out),
        [
            "[GUIDE-003] tools/AGENTS.md:6",
            "[GUIDE-003] tools/xtask/AGENTS.md:1",
            "[GUIDE-003] tools/xtask/AGENTS.md:1",
        ]
    );
    assert!(verified.out.contains(
        &"[GUIDE-003] tools/xtask/AGENTS.md:1: The hub is a symbolic link, and a hub is a file of its own: what a link leads to may lie outside the repository, and `cargo xtask gen` writes through no link. — fix: Replace the link by a file that holds the hub's text.".to_owned()
    ));
}
