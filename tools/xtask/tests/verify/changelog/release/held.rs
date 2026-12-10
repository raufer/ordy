// SPDX-License-Identifier: MIT OR Apache-2.0
//! `CHANGE-003` and `CHANGE-004` in the stage, on machines built by hand:
//! what the entries give, a link where release data lies, and a change that
//! rewrites a release.

use super::stand_in::{LICENCE, MANIFEST, PROGRAM, TOP, entry, kept, page, waiting};
use crate::fake::{Fake, exits, heads, run};

/// Returns the stand-in's tree in git, whose change against `main` is `tracked` (`git diff --name-status -z`) and adds the files of `untracked`, and whose base holds the paths of `held`, one after each NUL. A commit of the branch answers for the root hub above a file that the change removes (`Guides-Ack`), so that the lints of a release's data are seen alone.
fn changed(tracked: &str, untracked: &str, held: &str) -> Fake {
    kept()
        .in_git(tracked, untracked)
        .answering("git ls-tree -r -z --name-only", exits(0, held))
        .answering(
            "git show 0123456789ab:./changes/a-fix.toml",
            exits(0, &waiting("output.v1")),
        )
        .answering(
            "trailers:key=Guides-Ack",
            exits(
                0,
                "Guides-Ack: AGENTS.md, no rule of the hub names the file\n",
            ),
        )
}

/// Returns the start of each line that `verify --fast` prints on `fake`.
fn found(fake: &Fake) -> Vec<String> {
    heads(&run("verify --fast", fake).out)
}

/// The stage finds a page with no entry, an entry that does not read, what is no entry under `releases/`, and a link where release data lies.
///
/// Scenario: `verify --fast` runs on the stand-in with one thing altered each time: no entry; an entry named `0.1.0.toml` that states the version `0.1.1`; a folder under `releases/` beside the entry; the entry a symbolic link; the page a symbolic link; the waiting file a symbolic link. As a control it runs on the stand-in as it is, with a file `.DS_Store` beside the entry.
///
/// Expected behavior:
/// - the first prints one `CHANGE-003` finding at line 1 of `CHANGELOG.md`;
/// - the second prints one at line 1 of the entry, and the third one at the folder;
/// - the fourth prints one `CHANGE-003` finding at the entry, the fifth one at the page, and the sixth one `CHANGE-001` finding at the waiting file;
/// - the control prints nothing.
#[test]
fn the_stage_finds_what_the_entries_do_not_give_and_a_link_where_release_data_lies() {
    let mut alone = kept();
    alone
        .files
        .retain(|(path, _)| !path.starts_with("/r/releases"));
    let misnamed = kept().with_file(
        "/r/releases/0.1.0.toml",
        &entry().replace("\"0.1.0\"", "\"0.1.1\""),
    );
    let folder = kept().with_file("/r/releases/old/0.1.0.toml", &entry());
    let control = kept().with_file("/r/releases/.DS_Store", "\u{1}");

    assert_eq!(found(&alone), ["[CHANGE-003] CHANGELOG.md:1"]);
    assert_eq!(found(&misnamed), ["[CHANGE-003] releases/0.1.0.toml:1"]);
    assert_eq!(found(&folder), ["[CHANGE-003] releases/old:1"]);
    assert_eq!(
        found(&kept().linking("/r/releases/0.1.0.toml")),
        ["[CHANGE-003] releases/0.1.0.toml:1"]
    );
    assert_eq!(
        found(&kept().linking("/r/CHANGELOG.md")),
        ["[CHANGE-003] CHANGELOG.md:1"]
    );
    assert_eq!(
        found(&kept().linking("/r/changes/a-fix.toml")),
        ["[CHANGE-001] changes/a-fix.toml:1"]
    );
    assert_eq!(found(&control), Vec::<String>::new());
}

/// With an entry, the stage holds the program's version to the newest entry's, and a patch's entry to no change that breaks.
///
/// Scenario: `verify --fast` runs on the stand-in with one thing altered each time: the program's manifest states `0.1.1`; the tree holds, with the page that they give, a second entry, of `0.1.1`, whose one change states `breaks = true`, and the program at `0.1.1`.
///
/// Expected behavior:
/// - the first prints one `CHANGE-003` finding at line 3 of the program's manifest, where its version is stated;
/// - the second prints one `CHANGE-003` finding at `releases/0.1.1.toml`, and nothing for the page or for the program.
#[test]
fn the_stage_holds_the_program_s_version_and_a_patch_s_entry() {
    let ahead = kept().with_file(MANIFEST, &PROGRAM.replace("0.1.0", "0.1.1"));
    let breaking = kept()
        .with_file(MANIFEST, &PROGRAM.replace("0.1.0", "0.1.1"))
        .with_file(
            "/r/releases/0.1.1.toml",
            &format!(
                "{LICENCE}version = \"0.1.1\"\nday = \"2026-11-28\"\n\n[[change]]\nname = \"drop\"\nkind = \"removed\"\nbreaks = true\nsurfaces = [\"output.v1\"]\ntext = \"The line loses a field.\"\n"
            ),
        )
        .with_file(
            "/r/CHANGELOG.md",
            &format!(
                "{TOP}\n## 0.1.1 - 2026-11-28\n\n### Removed\n\n- **Breaks.** The line loses a field. [`output.v1`]\n\n## 0.1.0 - 2026-11-21\n\nNo surface changed.\n"
            ),
        );

    assert_eq!(
        found(&ahead),
        ["[CHANGE-003] crates/hosts/ordy/Cargo.toml:3"]
    );
    assert_eq!(found(&breaking), ["[CHANGE-003] releases/0.1.1.toml:1"]);
}

/// A change that alters, removes or renames an entry of the base is a finding, whatever it does to the page.
///
/// Scenario: in git, `verify --fast` judges four changes to the stand-in, whose base holds the entry of `0.1.0`: one that alters the entry's day, and the page with it; one that removes the entry and the page; one that renames the entry to `0.1.5.toml`, with its version and the product; and one that touches neither.
///
/// Expected behavior:
/// - the first prints one `CHANGE-004` finding at the entry, and nothing for the page, which is what the altered entry gives;
/// - the second prints one `CHANGE-004` finding at the entry removed;
/// - the third prints one `CHANGE-004` finding at the entry that left its name, and one at the entry under its new name, which the change adds while the stand-in's `changes/a-fix.toml` waits;
/// - the fourth prints nothing.
#[test]
fn a_change_that_alters_removes_or_renames_an_entry_of_the_base_is_a_finding() {
    let held = "releases/0.1.0.toml\0changes/a-fix.toml\0";
    let altered = changed("M\0releases/0.1.0.toml\0M\0CHANGELOG.md\0", "", held)
        .with_file(
            "/r/releases/0.1.0.toml",
            &entry().replace("2026-11-21", "2026-11-20"),
        )
        .with_file(
            "/r/CHANGELOG.md",
            &page().replace("2026-11-21", "2026-11-20"),
        );
    let mut removed = changed("D\0releases/0.1.0.toml\0D\0CHANGELOG.md\0", "", held);
    removed
        .files
        .retain(|(path, _)| !path.starts_with("/r/releases") && !path.ends_with("CHANGELOG.md"));
    let mut renamed = changed(
        "D\0releases/0.1.0.toml\0M\0CHANGELOG.md\0M\0crates/hosts/ordy/Cargo.toml\0",
        "releases/0.1.5.toml\0",
        held,
    )
    .with_file(
        "/r/releases/0.1.5.toml",
        &entry().replace("\"0.1.0\"", "\"0.1.5\""),
    )
    .with_file("/r/CHANGELOG.md", &page().replace("## 0.1.0", "## 0.1.5"))
    .with_file(MANIFEST, &PROGRAM.replace("0.1.0", "0.1.5"));
    renamed
        .files
        .retain(|(path, _)| !path.ends_with("releases/0.1.0.toml"));
    let untouched = changed("M\0README.md\0", "", held);

    assert_eq!(found(&altered), ["[CHANGE-004] releases/0.1.0.toml:1"]);
    assert_eq!(found(&removed), ["[CHANGE-004] releases/0.1.0.toml:1"]);
    assert_eq!(
        found(&renamed),
        [
            "[CHANGE-004] releases/0.1.0.toml:1",
            "[CHANGE-004] releases/0.1.5.toml:1"
        ]
    );
    assert_eq!(found(&untouched), Vec::<String>::new());
}

/// An entry that the base holds is history, and the form of a change's file is not asked of its changes.
///
/// Scenario: in git, `verify --fast` judges a change that touches no entry, on the stand-in whose base holds the entry of `0.1.0`. That entry holds one change, of the kind `removed`, which names `output.v9`, a surface that the table does not hold and that no release held, and whose text has no full stop and holds a bare address. The page is what that entry gives.
///
/// Expected behavior:
/// - the run prints nothing: the entry is not held as one that the change adds.
#[test]
fn an_entry_that_the_base_holds_is_not_held_as_a_waiting_file_is() {
    let fake = changed(
        "M\0README.md\0",
        "",
        "releases/0.1.0.toml\0changes/a-fix.toml\0",
    )
    .with_file(
        "/r/releases/0.1.0.toml",
        &format!(
            "{}\n[[change]]\nname = \"old\"\nkind = \"removed\"\nbreaks = false\nsurfaces = [\"output.v9\"]\ntext = \"See www.example.org\"\n",
            entry()
        ),
    )
    .with_file(
        "/r/CHANGELOG.md",
        &format!(
            "{TOP}\n## 0.1.0 - 2026-11-21\n\n### Removed\n\n- See www.example.org [`output.v9`]\n"
        ),
    );

    assert_eq!(found(&fake), Vec::<String>::new());
}

/// Returns the stand-in after a release of `0.1.1` that gathered the waiting file with `text` as its words: the entry, the page, the program's version raised, and the file gone.
fn released(text: &str) -> Fake {
    let mut fake = kept()
        .with_file(
            "/r/releases/0.1.1.toml",
            &format!(
                "{LICENCE}version = \"0.1.1\"\nday = \"2026-11-28\"\n\n[[change]]\nname = \"a-fix\"\nkind = \"fixed\"\nbreaks = false\nsurfaces = [\"output.v1\"]\ntext = \"{text}\"\n"
            ),
        )
        .with_file(
            "/r/CHANGELOG.md",
            &format!(
                "{TOP}\n## 0.1.1 - 2026-11-28\n\n### Fixed\n\n- {text} [`output.v1`]\n\n## 0.1.0 - 2026-11-21\n\nNo surface changed.\n"
            ),
        )
        .with_file(MANIFEST, &PROGRAM.replace("0.1.0", "0.1.1"));
    fake.files
        .retain(|(path, _)| !path.starts_with("/r/changes"));
    fake
}

/// A release is a change in which the stage finds nothing, whether it keeps a waiting file's words or rewords them; and only the entry that the change adds answers for a file that it removes.
///
/// Scenario: in git, `verify --fast` judges four changes that remove the waiting file `changes/a-fix.toml`, which the base held. The first adds the entry of `0.1.1`, which holds the file with its words, and the page. The second adds the same entry with other words. The third adds no entry, and the entry of `0.1.0`, which the base holds, is altered to hold the file. The fourth adds the entry of `0.1.1` and, beside it, the entry of `0.1.2`.
///
/// Expected behavior:
/// - the first and the second print nothing;
/// - the third prints one `CHANGE-004` finding at the entry altered and one `CHANGE-002` finding at the file removed;
/// - the fourth prints one `CHANGE-004` finding at the second entry added.
#[test]
fn only_the_entry_that_a_change_adds_answers_for_a_file_that_it_removes() {
    let release = "D\0changes/a-fix.toml\0M\0CHANGELOG.md\0M\0crates/hosts/ordy/Cargo.toml\0";
    let base = "changes/a-fix.toml\0";
    let git = |fake: Fake, tracked: &str, untracked: &str, held: &str| {
        fake.in_git(tracked, untracked)
            .answering("git ls-tree -r -z --name-only", exits(0, held))
            .answering(
                "git show 0123456789ab:./changes/a-fix.toml",
                exits(0, &waiting("output.v1")),
            )
    };
    let as_said = git(
        released("A refusal names its option."),
        release,
        "releases/0.1.1.toml\0",
        base,
    );
    let reworded = git(
        released("A refusal says which option it met."),
        release,
        "releases/0.1.1.toml\0",
        base,
    );
    let mut moved = git(
        kept()
            .with_file(
                "/r/releases/0.1.0.toml",
                &format!(
                    "{LICENCE}version = \"0.1.0\"\nday = \"2026-11-21\"\n\n[[change]]\nname = \"a-fix\"\nkind = \"fixed\"\nbreaks = false\nsurfaces = [\"output.v1\"]\ntext = \"A refusal names its option.\"\n"
                ),
            )
            .with_file(
                "/r/CHANGELOG.md",
                &format!(
                    "{TOP}\n## 0.1.0 - 2026-11-21\n\n### Fixed\n\n- A refusal names its option. [`output.v1`]\n"
                ),
            ),
        "D\0changes/a-fix.toml\0M\0releases/0.1.0.toml\0M\0CHANGELOG.md\0",
        "",
        "changes/a-fix.toml\0releases/0.1.0.toml\0",
    );
    moved
        .files
        .retain(|(path, _)| !path.starts_with("/r/changes"));
    let two = git(
        released("A refusal names its option.")
            .with_file(
                "/r/releases/0.1.2.toml",
                &format!("{LICENCE}version = \"0.1.2\"\nday = \"2026-11-29\"\n"),
            )
            .with_file(
                "/r/CHANGELOG.md",
                &format!(
                    "{TOP}\n## 0.1.2 - 2026-11-29\n\nNo surface changed.\n\n## 0.1.1 - 2026-11-28\n\n### Fixed\n\n- A refusal names its option. [`output.v1`]\n\n## 0.1.0 - 2026-11-21\n\nNo surface changed.\n"
                ),
            )
            .with_file(MANIFEST, &PROGRAM.replace("0.1.0", "0.1.2")),
        release,
        "releases/0.1.1.toml\0releases/0.1.2.toml\0",
        base,
    );

    assert_eq!(found(&as_said), Vec::<String>::new());
    assert_eq!(found(&reworded), Vec::<String>::new());
    assert_eq!(
        found(&moved),
        [
            "[CHANGE-002] changes/a-fix.toml:1",
            "[CHANGE-004] releases/0.1.0.toml:1"
        ]
    );
    assert_eq!(found(&two), ["[CHANGE-004] releases/0.1.2.toml:1"]);
}

/// A release whose head holds a file of `changes/` that it did not gather is a finding in the stage, and a file there that is no change's is not.
///
/// Scenario: in git, `verify --fast` judges the release of `0.1.1`, which removes the waiting file `changes/a-fix.toml` and adds its entry, after `main` brought in `changes/b-later.toml`, which the change does not touch; and, as a control, the same release with `changes/.keep` beside it in place of that file.
///
/// Expected behavior:
/// - the first prints one `CHANGE-004` finding at the entry that the change adds;
/// - the control prints nothing.
#[test]
fn a_release_that_main_overtook_is_a_finding_at_its_entry() {
    let release = "D\0changes/a-fix.toml\0M\0CHANGELOG.md\0M\0crates/hosts/ordy/Cargo.toml\0";
    let git = |fake: Fake| {
        fake.in_git(release, "releases/0.1.1.toml\0")
            .answering(
                "git ls-tree -r -z --name-only",
                exits(0, "changes/a-fix.toml\0"),
            )
            .answering(
                "git show 0123456789ab:./changes/a-fix.toml",
                exits(0, &waiting("output.v1")),
            )
    };
    let overtaken = git(released("A refusal names its option.")
        .with_file("/r/changes/b-later.toml", &waiting("output.v1")));
    let kept_aside = git(released("A refusal names its option.").with_file("/r/changes/.keep", ""));

    assert_eq!(found(&overtaken), ["[CHANGE-004] releases/0.1.1.toml:1"]);
    assert_eq!(found(&kept_aside), Vec::<String>::new());
}

/// Each change of the entry that a change adds is held as a waiting file is.
///
/// Scenario: in git, `verify --fast` judges a release of `0.1.1` whose entry was then altered by hand: beside the change that it gathered, `a-fix`, the entry holds a second, `by-hand`, at line 12, of the kind `removed`, which names `output.v9`, a surface that the table does not hold and that no release before this one held, and whose text has no full stop. The page is what that entry gives.
///
/// Expected behavior:
/// - the run prints two `CHANGE-001` findings at line 12 of the entry, one for the surface, which the entry's own naming of it does not make a released one, and one for the text;
/// - it prints nothing for the change that was gathered, and nothing for the page.
#[test]
fn each_change_of_the_entry_that_a_change_adds_is_held_as_a_waiting_file_is() {
    let by_hand = "\n[[change]]\nname = \"by-hand\"\nkind = \"removed\"\nbreaks = false\nsurfaces = [\"output.v9\"]\ntext = \"No full stop\"\n";
    let fake = released("A refusal names its option.")
        .with_file(
            "/r/releases/0.1.1.toml",
            &format!(
                "{LICENCE}version = \"0.1.1\"\nday = \"2026-11-28\"\n\n[[change]]\nname = \"a-fix\"\nkind = \"fixed\"\nbreaks = false\nsurfaces = [\"output.v1\"]\ntext = \"A refusal names its option.\"\n{by_hand}"
            ),
        )
        .with_file(
            "/r/CHANGELOG.md",
            &format!(
                "{TOP}\n## 0.1.1 - 2026-11-28\n\n### Removed\n\n- No full stop [`output.v9`]\n\n### Fixed\n\n- A refusal names its option. [`output.v1`]\n\n## 0.1.0 - 2026-11-21\n\nNo surface changed.\n"
            ),
        )
        .in_git(
            "D\0changes/a-fix.toml\0M\0CHANGELOG.md\0M\0crates/hosts/ordy/Cargo.toml\0",
            "releases/0.1.1.toml\0",
        )
        .answering(
            "git ls-tree -r -z --name-only",
            exits(0, "changes/a-fix.toml\0"),
        )
        .answering(
            "git show 0123456789ab:./changes/a-fix.toml",
            exits(0, &waiting("output.v1")),
        );

    let run = run("verify --fast", &fake);

    assert_eq!(
        heads(&run.out),
        [
            "[CHANGE-001] releases/0.1.1.toml:12",
            "[CHANGE-001] releases/0.1.1.toml:12"
        ]
    );
    assert!(
        run.out[0].contains("`surfaces` names `output.v9`"),
        "{}",
        run.out[0]
    );
    assert!(
        run.out[1].contains("`text` does not end with a full stop."),
        "{}",
        run.out[1]
    );
}
