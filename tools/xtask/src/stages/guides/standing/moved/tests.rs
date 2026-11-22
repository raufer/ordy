// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which file `GUIDE-011` holds, which hub a removed or moved file owes,
//! and what answers for a hub: the hub in the change, or a trailer.

use super::{findings, held, moves};
use crate::changed::{Change, Changed};
use crate::context::Context;
use crate::stages::guides::stub::{self, Stub};
use crate::stages::guides::tree::Tree;

/// The fix of a hub that the change does not bring.
const FIX: &str = "Read the hub against the change and commit what it must say now; or, where it says nothing that the change makes false, add the trailer";

/// A tree that holds a hub in each of `folders`.
fn tree(folders: &[&str]) -> Tree {
    let mut tree = Tree::default();
    for folder in folders {
        tree.hubs
            .insert((*folder).to_owned(), "A hub.\n".to_owned());
    }
    tree
}

/// A context whose change against `main` holds `paths`, each deleted or not.
fn context(paths: &[(&str, bool)]) -> Context {
    let mut paths: Vec<Changed> = paths
        .iter()
        .map(|(path, deleted)| Changed {
            path: (*path).to_owned(),
            deleted: *deleted,
        })
        .collect();
    paths.sort();
    let mut context = stub::context();
    context.change = Change::Known {
        base: "main".to_owned(),
        from: "0123456789ab".to_owned(),
        paths,
    };
    context
}

/// A machine whose git prints `renames` for the listing of moved files and
/// `trailers` for the branch's trailers.
fn machine(renames: &'static str, trailers: &'static str) -> Stub {
    Stub {
        git: vec![("git diff", renames), ("git log", trailers)],
        ..Stub::default()
    }
}

/// Holds that `GUIDE-011` judges with no failed tool, and returns the lines
/// that it prints.
fn assert_judged(tree: &Tree, context: &Context, stub: &Stub) -> Vec<String> {
    findings(tree, context, stub)
        .unwrap_or_else(|failed| panic!("{failed:?}"))
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// A removed file owes the hub of its folder, or of the first folder above that holds one.
///
/// Scenario: hubs at the top, in `crates` and in `crates/formats`. The change removes a file three folders under `crates/formats`, and a page under `docs`, which holds no hub; no hub is in the change, and git pairs no file.
///
/// Expected behavior:
/// - the lint judges the stand-in with no failed tool;
/// - one finding at the hub of `crates/formats`, which names the file and the trailer that would answer;
/// - one finding at the root hub, for the page;
/// - the hub of `crates`, which is not the nearest above either file, gives none.
#[test]
fn a_removed_file_owes_the_hub_nearest_above_it() {
    let tree = tree(&["", "crates", "crates/formats"]);
    let context = context(&[
        ("crates/formats/src/output/text.rs", true),
        ("docs/old.md", true),
    ]);

    assert_eq!(
        assert_judged(&tree, &context, &machine("", "")),
        [
            format!(
                "[GUIDE-011] AGENTS.md:1: The change removes `docs/old.md`, and this hub, the nearest above, is not in the change: what it says of its part may no longer hold. — fix: {FIX} `Guides-Ack: AGENTS.md, <reason>` to a commit of the branch."
            ),
            format!(
                "[GUIDE-011] crates/formats/AGENTS.md:1: The change removes `crates/formats/src/output/text.rs`, and this hub, the nearest above, is not in the change: what it says of its part may no longer hold. — fix: {FIX} `Guides-Ack: crates/formats/AGENTS.md, <reason>` to a commit of the branch."
            ),
        ]
    );
}

/// A hub that the change brings answers for the files under it, and no other hub does.
///
/// Scenario: hubs at the top, in `crates` and in `crates/formats`, and a file removed under `crates/formats`. First the change also holds the hub of `crates/formats`; then the hub of `crates` in its place; then the hub of `crates/formats` as a path that the change deletes.
///
/// Expected behavior:
/// - the lint judges the stand-in with no failed tool;
/// - with its own hub in the change, nothing is found;
/// - with the hub above in the change, the finding stands at the hub of `crates/formats`;
/// - a hub that the change deletes is not brought, and the finding stands.
#[test]
fn a_hub_in_the_change_answers_for_the_files_under_it_and_no_other_does() {
    let tree = tree(&["", "crates", "crates/formats"]);
    let gone = ("crates/formats/src/text.rs", true);
    let heads = |context: &Context| -> Vec<String> {
        assert_judged(&tree, context, &machine("", ""))
            .iter()
            .filter_map(|line| line.split(": ").next().map(str::to_owned))
            .collect()
    };

    assert_eq!(
        heads(&context(&[gone, ("crates/formats/AGENTS.md", false)])),
        Vec::<String>::new()
    );
    assert_eq!(
        heads(&context(&[gone, ("crates/AGENTS.md", false)])),
        ["[GUIDE-011] crates/formats/AGENTS.md:1"]
    );
    assert_eq!(
        heads(&context(&[gone, ("crates/formats/AGENTS.md", true)])),
        ["[GUIDE-011] crates/formats/AGENTS.md:1"]
    );
}

/// A file that git pairs as moved owes the hub above its old place and the hub above its new one.
///
/// Scenario: hubs in `crates/formats` and `crates/faces/cli`. The change deletes a source of `formats` and adds one of `cli`, and git pairs the two as a rename; it lists a copy and a changed file beside it. First no hub is in the change; then the hub of `cli` is.
///
/// Expected behavior:
/// - the lint judges the stand-in with no failed tool;
/// - with no hub in the change, each of the two hubs is a finding, which says where the file moved from and to;
/// - with the new place's hub in the change, the old place's alone is a finding;
/// - the copy and the changed file are no move.
#[test]
fn a_moved_file_owes_the_hub_above_its_old_place_and_the_hub_above_its_new_one() {
    let tree = tree(&["", "crates/formats", "crates/faces/cli"]);
    let listing = "C075\0crates/formats/src/kept.rs\0crates/formats/src/copy.rs\0M\0README.md\0R096\0crates/formats/src/line.rs\0crates/faces/cli/src/line.rs\0";
    let said = "The change moves `crates/formats/src/line.rs` to `crates/faces/cli/src/line.rs`, and this hub, the nearest above, is not in the change: what it says of its part may no longer hold.";
    let moved = [
        ("crates/formats/src/line.rs", true),
        ("crates/faces/cli/src/line.rs", false),
        ("crates/formats/src/copy.rs", false),
        ("README.md", false),
    ];
    let lines = |context: &Context| -> Vec<String> {
        assert_judged(&tree, context, &machine(listing, ""))
            .iter()
            .filter_map(|line| line.split(" — fix: ").next().map(str::to_owned))
            .collect()
    };

    assert_eq!(
        lines(&context(&moved)),
        [
            format!("[GUIDE-011] crates/faces/cli/AGENTS.md:1: {said}"),
            format!("[GUIDE-011] crates/formats/AGENTS.md:1: {said}"),
        ]
    );
    let mut brought = moved.to_vec();
    brought.push(("crates/faces/cli/AGENTS.md", false));
    assert_eq!(
        lines(&context(&brought)),
        [format!("[GUIDE-011] crates/formats/AGENTS.md:1: {said}")]
    );
}

/// A file moved into a folder of tests owes the hub above its old place alone.
///
/// Scenario: hubs in `crates/formats` and `crates/faces/cli`. The change moves a source of `formats` under the `tests` folder of `cli`, as git pairs it, and brings no hub.
///
/// Expected behavior:
/// - the lint judges the stand-in with no failed tool;
/// - the hub of `formats`, above the old place, is the one finding, which says where the file moved to;
/// - the hub of `cli` gives none: the new place is a file of tests, which this lint does not hold.
#[test]
fn a_file_moved_into_a_folder_of_tests_owes_the_hub_above_its_old_place_alone() {
    let tree = tree(&["", "crates/formats", "crates/faces/cli"]);
    let context = context(&[
        ("crates/formats/src/data.rs", true),
        ("crates/faces/cli/tests/it/data.rs", false),
    ]);
    let listing = "R100\0crates/formats/src/data.rs\0crates/faces/cli/tests/it/data.rs\0";

    let lines: Vec<String> = assert_judged(&tree, &context, &machine(listing, ""))
        .iter()
        .filter_map(|line| line.split(", and this hub").next().map(str::to_owned))
        .collect();

    assert_eq!(
        lines,
        [
            "[GUIDE-011] crates/formats/AGENTS.md:1: The change moves `crates/formats/src/data.rs` to `crates/faces/cli/tests/it/data.rs`"
        ]
    );
}

/// Git's listing gives each rename, and no other entry, as a move.
///
/// Scenario: a listing with an added file, a rename, a copy, a deletion and a second rename, as `git diff --name-status -z -M` prints them; then an empty listing, and one cut off after a rename's first path.
///
/// Expected behavior:
/// - the two renames are the two moves, each from its old path to its new one;
/// - the empty listing and the cut one give none.
#[test]
fn git_s_listing_gives_each_rename_and_no_other_entry_as_a_move() {
    let listing = "A\0new.rs\0R100\0a/old.rs\0b/new.rs\0C100\0kept.rs\0copy.rs\0D\0gone.rs\0R051\0x.md\0y.md\0";

    let found: Vec<(String, String)> = moves(listing).into_iter().collect();

    assert_eq!(
        found,
        [
            ("a/old.rs".to_owned(), "b/new.rs".to_owned()),
            ("x.md".to_owned(), "y.md".to_owned()),
        ]
    );
    assert_eq!(moves("").len(), 0);
    assert_eq!(moves("R100\0a/old.rs\0").len(), 0);
}

/// One hub is one finding, which names its first file and counts the rest.
///
/// Scenario: a hub at the top and in `tools`; the change removes three files under `tools`, and no hub is in the change.
///
/// Expected behavior:
/// - the lint judges the stand-in with no failed tool;
/// - one finding at the hub of `tools`, which names the first file by path and says that two more were removed or moved.
#[test]
fn one_hub_is_one_finding_which_names_its_first_file_and_counts_the_rest() {
    let tree = tree(&["", "tools"]);
    let context = context(&[
        ("tools/b.sh", true),
        ("tools/a.sh", true),
        ("tools/deep/c.sh", true),
    ]);

    assert_eq!(
        assert_judged(&tree, &context, &machine("", "")),
        [format!(
            "[GUIDE-011] tools/AGENTS.md:1: The change removes `tools/a.sh`, and removes or moves 2 more file(s) under this hub, and this hub, the nearest above, is not in the change: what it says of its part may no longer hold. — fix: {FIX} `Guides-Ack: tools/AGENTS.md, <reason>` to a commit of the branch."
        )]
    );
}

/// A `Guides-Ack` trailer answers for the hub it names when it gives a reason, and for no other hub.
///
/// Scenario: hubs at the top and in `tools`, and a file removed under `tools`. The branch's trailers are, in turn: one that names the hub and gives a reason; one that names the hub and stops at the comma; one whose reason is the place a fix leaves for it; one that names the hub with no comma before its words; one that names the root hub; and one of another key.
///
/// Expected behavior:
/// - the lint judges the stand-in with no failed tool;
/// - the trailer with a reason leaves nothing;
/// - the trailer with no reason, and the one with the fix's own place for it, are each a finding that says the trailer gives no reason, with the form to write;
/// - the trailer with no comma, the trailer for another hub and the trailer of another key do not answer, and the finding of the hub stands.
#[test]
fn a_guides_ack_trailer_answers_for_the_hub_it_names_when_it_gives_a_reason() {
    let tree = tree(&["", "tools"]);
    let context = context(&[("tools/a.sh", true)]);
    let lines = |trailers: &'static str| assert_judged(&tree, &context, &machine("", trailers));
    let unanswered = format!(
        "[GUIDE-011] tools/AGENTS.md:1: The change removes `tools/a.sh`, and this hub, the nearest above, is not in the change: what it says of its part may no longer hold. — fix: {FIX} `Guides-Ack: tools/AGENTS.md, <reason>` to a commit of the branch."
    );
    let no_reason = "[GUIDE-011] tools/AGENTS.md:1: A `Guides-Ack` trailer of the branch names this hub and gives no reason, and the change removes `tools/a.sh`. — fix: Say after the comma why the hub needs no change: `Guides-Ack: tools/AGENTS.md, <reason>`.";

    assert_eq!(
        lines("Guides-Ack: tools/AGENTS.md, the script was named by no rule\n"),
        Vec::<String>::new()
    );
    assert_eq!(lines("Guides-Ack: tools/AGENTS.md,\n"), [no_reason]);
    assert_eq!(
        lines("Guides-Ack: tools/AGENTS.md, <reason>\n"),
        [no_reason]
    );
    for trailers in [
        "Guides-Ack: tools/AGENTS.md the script was named by no rule\n",
        "Guides-Ack: AGENTS.md, the script was named by no rule\n",
        "Test-Change: tools/AGENTS.md, the script was named by no rule\n",
    ] {
        assert_eq!(lines(trailers), [unanswered.as_str()], "{trailers}");
    }
}

/// A file of a part's tests, a file under `upstream/` and a file under `changes/` are not held, and any other file is.
///
/// Scenario: twelve paths: three of tests, under a folder named `tests` at two depths and a file named `tests.rs`; two under `upstream/`; one under `changes/`; and six that only resemble those: a folder whose name only ends like `tests`, a file whose name only ends like `tests.rs`, a folder whose name only opens like `upstream`, a file named `upstream` in another folder, a folder whose name only opens like `changes`, and a folder named `changes` under another. Then a change that removes one file of each of the three kinds, on a machine with no git.
///
/// Expected behavior:
/// - the three of tests, the two under `upstream/` and the one under `changes/` are not held;
/// - the six others are held;
/// - the change that removes only files that are not held gives nothing, and asks git nothing.
#[test]
fn a_file_of_tests_and_a_file_under_upstream_or_changes_are_not_held() {
    for path in [
        "crates/formats/src/output/tests/mod.rs",
        "tools/xtask/tests/verify/cases/guides/lint.txt",
        "crates/faces/cli/src/line/tests.rs",
        "upstream/grimp/PIN.toml",
        "upstream/ledger.toml",
        "changes/output-line.toml",
    ] {
        assert!(!held(path), "{path}");
    }
    for path in [
        "crates/formats/src/contests/mod.rs",
        "crates/formats/src/latests.rs",
        "upstreams/notes.md",
        "docs/upstream",
        "changesets/notes.md",
        "docs/changes/notes.md",
    ] {
        assert!(held(path), "{path}");
    }
    let context = context(&[
        ("crates/formats/src/output/tests/mod.rs", true),
        ("upstream/grimp/PIN.toml", true),
        ("changes/output-line.toml", true),
    ]);
    assert_eq!(
        findings(&tree(&[""]), &context, &Stub::default()),
        Ok(Vec::new())
    );
}

/// Where no change is measured nothing is judged, and under `--all` the change against the base still is.
///
/// Scenario: a hub at the top and a file removed under it. The changed set is unknown; then the repository holds no commit; then the changed set is unknown while the change measured against the base, as `--all` keeps it, removes the file.
///
/// Expected behavior:
/// - the lint judges the stand-in with no failed tool;
/// - with an unknown changed set, and with no commit, nothing is found, and git is asked nothing;
/// - with the change measured against the base, the root hub is a finding.
#[test]
fn where_no_change_is_measured_nothing_is_judged_and_under_all_the_change_still_is() {
    let tree = tree(&[""]);
    let known = context(&[("old.md", true)]);
    let mut unknown = known.clone();
    unknown.change = Change::Unknown("Not read.".to_owned());
    let mut none = known.clone();
    none.change = Change::Known {
        base: "HEAD".to_owned(),
        from: "no commit".to_owned(),
        paths: vec![Changed {
            path: "old.md".to_owned(),
            deleted: true,
        }],
    };
    let mut all = unknown.clone();
    all.measured = Some(known.change.clone());

    assert_eq!(findings(&tree, &unknown, &Stub::default()), Ok(Vec::new()));
    assert_eq!(findings(&tree, &none, &Stub::default()), Ok(Vec::new()));
    let found = assert_judged(&tree, &all, &machine("", ""));
    assert_eq!(
        found
            .iter()
            .filter_map(|line| line.split(": ").next())
            .collect::<Vec<_>>(),
        ["[GUIDE-011] AGENTS.md:1"]
    );
}

/// A git that does not answer is a failed tool, and no finding.
///
/// Scenario: a hub at the top and a file removed under it, on a machine with no git.
///
/// Expected behavior:
/// - the answer is a failure of `git`, which says what was being read and that the program was not found.
#[test]
fn a_git_that_does_not_answer_is_a_failed_tool() {
    let failed = findings(
        &tree(&[""]),
        &context(&[("old.md", true)]),
        &Stub::default(),
    )
    .expect_err("git is not there");

    assert_eq!(failed.tool, "git");
    assert_eq!(
        failed.message,
        "`git diff` failed while what the change moves was read. The program `git` was not found on `PATH`."
    );
}
