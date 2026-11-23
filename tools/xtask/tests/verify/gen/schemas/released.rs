// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `schemas` before and after the first release: a base that
//! holds no release entry is held to nothing, and the stage's note says so;
//! which file of the base's `releases/` is a release entry; and a base that
//! git cannot list or show.

use xtask::changed::Base;
use xtask::context::Context;
use xtask::finding::{Outcome, ToolFailure};
use xtask::r#gen::stage::Schemas;
use xtask::stage::Stage;

use crate::fake::{Answer, Fake, exits};

/// The licence's line, as a release entry opens.
const LICENCE: &str = concat!("# SPDX-", "License-Identifier: MIT OR Apache-2.0\n");

/// What the generator prints for the refusal's `args` removed, as a real run printed it.
const BREAK: &str = "{\"reason\":\"build-finished\",\"success\":true}\nbreak crates/formats/schemas/output.v1.json: the property `args` of `#/$defs/Refusal` is removed\n";

/// Returns the release entry of `0.1.0`, of 21 November 2026, in the form that the release's command writes: it gathered one waiting file.
pub(super) fn entry() -> String {
    format!(
        "{LICENCE}version = \"0.1.0\"\nday = \"2026-11-21\"\n\n[[change]]\nname = \"describe-command\"\nkind = \"added\"\nbreaks = false\nsurfaces = [\"importa describe\"]\ntext = \"`importa describe` prints the command tree.\"\n"
    )
}

/// The same machine, whose base holds each of `files` directly under `releases/`, a name with its text, as git lists and shows them at the fake's commit.
pub(super) fn holding(fake: Fake, files: &[(&str, &str)]) -> Fake {
    let listed = files
        .iter()
        .map(|(name, _)| {
            format!("100644 blob 4444444444444444444444444444444444444444\treleases/{name}\0")
        })
        .collect::<Vec<_>>()
        .concat();
    files.iter().fold(
        fake.answering(
            "git ls-tree -z 0123456789ab -- releases/",
            exits(0, &listed),
        ),
        |fake, (name, text)| {
            fake.answering(
                &format!("git ls-tree -z --name-only 0123456789ab -- releases/{name}"),
                exits(0, &format!("releases/{name}\0")),
            )
            .answering(
                &format!("git show 0123456789ab:./releases/{name}"),
                exits(0, text),
            )
        },
    )
}

/// A machine in git whose change alters the committed schema of an output and its source, whose base holds a release entry and the folder's two files, and whose generator answers with the break of the refusal's `args` removed.
fn broken() -> Fake {
    super::with_the_base_s_folder(Fake::clean().in_git(
        "M\0crates/formats/schemas/output.v1.json\0M\0crates/formats/src/output/schema.rs\0",
        "",
    ))
    .answering("--against", exits(1, BREAK))
}

/// Returns what the stage finds on `fake`, measured against `HEAD` as the recorded runs were, and what its note adds.
fn noted(fake: &Fake) -> Result<(Outcome, Option<String>), ToolFailure> {
    let mut context = Context::load(fake)?;
    context.measure(fake, &Base::Given("HEAD".to_owned()))?;
    let stage = Schemas::default();
    let found = stage.run(&context, fake);

    Ok((found, stage.detail(&context)))
}

/// What the stage's note adds where the base, `HEAD`, holds no release entry.
const UNRELEASED: &str = "It judged nothing: the base `HEAD` holds no release entry under `releases/`, and before the first release no reader of a format exists.";

/// The case of the refusal's `args` removed from the source and from the committed schema alike, against a base that holds no release entry.
const BEFORE: &str = include_str!("../../cases/gen/unreleased.txt");

/// Before the first release, a break written into the source and into the committed schema alike is no finding, and the stage's note says why.
///
/// Scenario: a real `verify` judged, against a base that holds no release entry, a change that drops the refusal's `args` from the source of the schemas and, by hand, from the committed schema of an output, which `gen --check` passed; the stage runs on a machine that answers git as it answered it.
///
/// Expected behavior:
/// - the stage finds nothing, and the real `verify` printed no `OUT-003`;
/// - its note adds exactly the sentence that the base `HEAD` holds no release entry under `releases/`, and that before the first release no reader of a format exists;
/// - the real run's one note of the stage ends with that sentence;
/// - the stage listed the base's `releases/` and asked git for nothing else of the base, and started no generator.
#[test]
fn before_the_first_release_a_break_in_the_source_and_the_committed_schema_is_no_finding() {
    let case = super::recorded(BEFORE);

    let (found, note) = noted(&case.fake).expect("the fake answers cargo and git");

    assert_eq!(
        (found, super::refused(&case.printed)),
        (Outcome::default(), Vec::new())
    );
    assert_eq!(note.as_deref(), Some(UNRELEASED));
    assert!(
        matches!(case.noted.as_slice(), [line] if line.ends_with(&format!(" {UNRELEASED}"))),
        "{:?}",
        case.noted
    );
    assert_eq!(
        (
            case.fake.lines("git ls-tree").len(),
            case.fake.lines("-- releases/").len()
        ),
        (1, 1)
    );
    assert!(!case.fake.ran("git show") && !case.fake.ran("--against"));
}

/// A file of the base's `releases/` that does not read as a release entry is no release.
///
/// Scenario: the change alters the committed schema of an output, and the generator would answer with a break; the members are four bases, whose `releases/` holds in turn a note, `README.md`; the entry of `0.1.0` under the name `0.2.0.toml`; a file `0.1.0.toml` that is the entry without its licence's line; and a folder, `drafts`, alone.
///
/// Expected behavior:
/// - for each member, the stage finds nothing;
/// - for each member, its note adds exactly the sentence that the base `HEAD` holds no release entry;
/// - for each member, it starts no generator.
#[test]
fn a_file_under_releases_that_does_not_read_as_a_release_entry_is_no_release() {
    let entry = entry();
    let unlicensed = entry.replacen(LICENCE, "", 1);
    let members = [
        (
            "a note",
            holding(
                broken(),
                &[("README.md", "Each file here is one release.\n")],
            ),
        ),
        (
            "another version's name",
            holding(broken(), &[("0.2.0.toml", &entry)]),
        ),
        (
            "no licence's line",
            holding(broken(), &[("0.1.0.toml", &unlicensed)]),
        ),
        (
            "a folder",
            broken().answering(
                "git ls-tree -z 0123456789ab -- releases/",
                exits(
                    0,
                    "040000 tree 5555555555555555555555555555555555555555\treleases/drafts\0",
                ),
            ),
        ),
    ];

    for (member, fake) in &members {
        let (found, note) = noted(fake).expect("the fake answers cargo and git");

        assert_eq!(found, Outcome::default(), "{member}");
        assert_eq!(note.as_deref(), Some(UNRELEASED), "{member}");
        assert!(!fake.ran("--against"), "{member}");
    }
}

/// A release entry that stands beside another file of the base's `releases/` is a release, and a break is `OUT-003` from it on.
///
/// Scenario: the change alters the committed schema of an output, and the generator answers with the break of the refusal's `args` removed; the base's `releases/` holds a note, `README.md`, and then the entry of `0.1.0`, which reads.
///
/// Expected behavior:
/// - the one finding is exactly the line below, `OUT-003` at the committed schema, with the generator's sentence and its mend;
/// - the stage's note adds nothing;
/// - it ran the generator once.
#[test]
fn a_release_entry_beside_another_file_is_a_release_and_a_break_is_out_003() {
    let fake = holding(
        broken(),
        &[
            ("README.md", "Each file here is one release.\n"),
            ("0.1.0.toml", &entry()),
        ],
    );

    let (found, note) = noted(&fake).expect("the fake answers cargo and git");

    let lines: Vec<String> = found.findings.iter().map(ToString::to_string).collect();
    assert_eq!(
        lines,
        [
            "[OUT-003] crates/formats/schemas/output.v1.json:1: The sources now give a file that breaks a reader written against the committed one: the property `args` of `#/$defs/Refusal` is removed. — fix: Undo the change under `crates/formats/src/` that an older reader cannot read, one of the kinds that 3.3 of `docs/spec/output.md` lists, then run `cargo xtask gen`."
        ]
    );
    assert_eq!(note, None);
    assert_eq!(fake.lines("--against").len(), 1);
}

/// A base that git cannot list or show is a failed tool, and never a base without a release.
///
/// Scenario: the change alters the committed schema of an output, and the generator would answer with a break; the members are two bases: git exits 128 for the listing of the first's `releases/`, as in a shallow history that does not reach the commit; and it lists the second's entry of `0.1.0` and exits 128 for its text, as where the store lost the file.
///
/// Expected behavior:
/// - for each member, the one failed tool is exactly the line beside it: git's, with what was being read, git's own words and the fix;
/// - for each member, the stage finds nothing, and its note adds nothing, so none says that the base holds no release entry;
/// - for each member, it starts no generator.
#[test]
fn a_base_that_git_cannot_list_or_show_is_a_failed_tool_and_no_base_without_a_release() {
    let refuses = |said: &str| Answer::Exits(128, String::new(), format!("{said}\n"));
    let members = [
        (
            broken().answering(
                "git ls-tree -z 0123456789ab -- releases/",
                refuses("fatal: Not a valid object name 0123456789ab"),
            ),
            "tool `git` failed: `git ls-tree` failed while the base's folder of release entries was read. It printed: fatal: Not a valid object name 0123456789ab. — fix: Run `git ls-tree` in the repository to read its error, and correct what stops it; a shallow history needs `git fetch --deepen`.",
        ),
        (
            holding(broken(), &[("0.1.0.toml", &entry())]).answering(
                "git show 0123456789ab:./releases/0.1.0.toml",
                refuses("fatal: bad object 0123456789ab:./releases/0.1.0.toml"),
            ),
            "tool `git` failed: `git show` failed while the base's folder of release entries was read. It printed: fatal: bad object 0123456789ab:./releases/0.1.0.toml. — fix: Run `git show` in the repository to read its error, and correct what stops it; a shallow history needs `git fetch --deepen`.",
        ),
    ];

    for (fake, failed) in &members {
        let (found, note) = noted(fake).expect("the fake answers cargo and git");

        let failures: Vec<String> = found.failures.iter().map(ToString::to_string).collect();
        assert_eq!(failures, [*failed]);
        assert_eq!((found.findings.len(), note), (0, None), "{failed}");
        assert!(!fake.ran("--against"), "{failed}");
    }
}
