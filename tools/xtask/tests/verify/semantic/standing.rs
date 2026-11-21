// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a rule states against the tree, whatever a change touches: its
//! document is there, a rule over a part's language reads a hub that
//! states one, and it covers a tracked file.

use xtask::finding::Exit;

use crate::fake::{Fake, exits};
use crate::semantic::far::{ENDPOINT, Far, PATH, RULE, RULES, ran};

/// A rule of whole files over the Rust files of `crates/`, with the id of a
/// rule over a part's language, which sends `crates/AGENTS.md`, stated on
/// line 4.
const SPOKEN: &str = "- name: LANG-001.crates\n  where: \"crates/**/*.rs\"\n  each: file\n  context: crates/AGENTS.md\n  min: 70\n  gate: false\n  ensure: No name of this file says a word that its part never says.\n";

/// What a rule over a part's language that reads none is told to do.
const HUB: &str = "— fix: Set the rule's `context` to the hub that states the part's language, by its path from the root, or give that hub its `## Language` section.";

/// The machine whose change edits a page that no rule covers, with the rule
/// file `rules`, one Rust file of `crates/`, and each file of `more`.
fn aside(rules: &str, more: &[(&str, &str)]) -> Far {
    let fake = Fake::clean()
        .with_var("PERCH_BASE_URL", ENDPOINT)
        .in_git("M\0docs/page.md\0", "")
        .with_file(RULES, rules)
        .with_file("/r/docs/page.md", "A page.\n")
        .with_file(&format!("/r/{PATH}"), "// A file.\n");
    let held =
        |fake: Fake, (path, text): &(&str, &str)| fake.with_file(&format!("/r/{path}"), text);
    Far::on(more.iter().fold(fake, held))
}

/// A document that is not there, or that is a link, is a finding, whatever
/// the change touches.
///
/// Scenario: the stand-in rule sends `docs/guide.md`, a path from the root,
/// stated on line 4 of the rule file; the change edits a page that no rule
/// covers. The members are four runs: no file is at that path, in each of
/// the two modes; and a file is there and is a link on the machine, in
/// each of the two modes.
///
/// Expected behavior:
/// - each prints one finding of `semantic` at line 4 of the rule file,
///   which names the document: the first two, that no such file is in the
///   tree, and the last two, that it is a link;
/// - each exits 1, and starts no scan.
#[test]
fn a_document_that_is_not_there_or_is_a_link_is_a_finding_whatever_the_change_touches() {
    let rules = RULE.replace("  each: test\n", "  each: test\n  context: docs/guide.md\n");
    let absent = "no such file is in the tree";
    let linked = "it is a link, or lies under one, and a link is never read through";
    for (mode, why) in [
        ("report", absent),
        ("enforce", absent),
        ("report", linked),
        ("enforce", linked),
    ] {
        let far = if why == linked {
            aside(&rules, &[("docs/guide.md", "A guide.\n")])
                .later(|fake| fake.linking("/r/docs/guide.md"))
        } else {
            aside(&rules, &[])
        }
        .later(|fake| fake.with_var("IMPORTA_SEMANTIC", mode));

        let run = ran("semantic", &far);

        assert_eq!(
            run.out,
            [format!(
                "[semantic] .perch/rules/tests.yaml:4: The rule `TEST-005.outcomes` sends the document `docs/guide.md` with each unit, and {why}. — fix: Set the rule's `context` to a path from the root that is a file of the tree, or to a file's name."
            )],
            "{mode} {why}"
        );
        assert_eq!(run.exit, Exit::Findings, "{mode} {why}");
        assert_eq!(far.scans(), 0, "{mode} {why}");
    }
}

/// A rule over a part's language reads a hub that states one.
///
/// Scenario: the change edits a page that no rule covers. The members are
/// seven trees. In four, a rule whose id opens with `LANG-` sends
/// `crates/AGENTS.md`: a hub with a `## Language` section; a hub with
/// other sections alone; a hub whose only heading of that name is of the
/// third level, with `## Language` inside a code block; and no hub of the
/// first kind, the rule stating no `context`. In the fifth, the rule sends
/// the nearest `NOTES.md`, and the one above the tree's Rust file, at
/// `crates/`, states no language. In the sixth, a rule of another id sends
/// a hub that states none; in the seventh, a rule whose id only holds
/// `LANG-` inside it, `MY-LANG-001.crates`, does.
///
/// Expected behavior:
/// - the first, the sixth and the seventh print nothing, and exit 0: a
///   rule is one over a part's language by what opens its id;
/// - the second and the third print one finding of `semantic` at the line
///   of the rule's `context`, line 4, that the document holds no
///   `## Language` section;
/// - the fourth prints one at the rule's line, that it states no `context`;
/// - the fifth prints one at line 4, which names `crates/NOTES.md`;
/// - each of those four exits 1, and no member starts a scan.
#[test]
fn a_rule_over_a_part_s_language_reads_a_hub_that_states_one() {
    let inside = SPOKEN.replace("LANG-001.crates", "MY-LANG-001.crates");
    let stated = "The crates.\n\n## Language\n\nOwns: crate.\n";
    let other = "The crates.\n\n## Rules\n\n- One.\n";
    let deeper = "The crates.\n\n### Language\n\n```text\n## Language\n```\n";
    let silent = |at: u32, what: &str| {
        vec![format!(
            "[semantic] .perch/rules/tests.yaml:{at}: The rule `LANG-001.crates` is a rule over a part's language, by its id, and {what}. {HUB}"
        )]
    };
    let unsaid = "its document `crates/AGENTS.md` holds no `## Language` section";
    let bare = SPOKEN.replace("  context: crates/AGENTS.md\n", "");
    let nearest = SPOKEN.replace("crates/AGENTS.md", "NOTES.md");
    let another = SPOKEN.replace("LANG-001.crates", "LAYER-001.crates");
    let members = [
        (SPOKEN, ("crates/AGENTS.md", stated), Vec::new()),
        (SPOKEN, ("crates/AGENTS.md", other), silent(4, unsaid)),
        (SPOKEN, ("crates/AGENTS.md", deeper), silent(4, unsaid)),
        (
            bare.as_str(),
            ("crates/AGENTS.md", stated),
            silent(
                1,
                "states no `context`, so it has no hub to read a language from",
            ),
        ),
        (
            nearest.as_str(),
            ("crates/NOTES.md", other),
            silent(
                4,
                "its document `crates/NOTES.md` holds no `## Language` section",
            ),
        ),
        (another.as_str(), ("crates/AGENTS.md", other), Vec::new()),
        (inside.as_str(), ("crates/AGENTS.md", other), Vec::new()),
    ];
    for (rules, hub, printed) in members {
        let far = aside(rules, &[hub]);

        let run = ran("semantic", &far);

        let exit = if printed.is_empty() {
            Exit::Clean
        } else {
            Exit::Findings
        };
        assert_eq!(run.out, printed, "{rules} {hub:?}");
        assert_eq!(run.exit, exit, "{rules} {hub:?}");
        assert_eq!(far.scans(), 0, "{rules} {hub:?}");
    }
}

/// A rule over a part's language is held to the nearest document of each
/// file that it covers.
///
/// Scenario: a rule whose id opens with `LANG-` sends the nearest
/// `NOTES.md`. The one at `crates/` states no language, and the one at
/// `crates/a/`, nearer the tree's one Rust file, states one. The change
/// edits a page that no rule covers.
///
/// Expected behavior:
/// - nothing is printed, and the exit is 0: the document that the file
///   would be sent with states a language.
#[test]
fn a_rule_over_a_part_s_language_is_held_to_the_nearest_document_of_each_file() {
    let nearest = SPOKEN.replace("crates/AGENTS.md", "NOTES.md");
    let far = aside(
        &nearest,
        &[
            ("crates/NOTES.md", "The crates.\n"),
            (
                "crates/a/NOTES.md",
                "The crate.\n\n## Language\n\nOwns: a.\n",
            ),
        ],
    );

    let run = ran("semantic", &far);

    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(run.exit, Exit::Clean);
}

/// A rule that covers no tracked file is a finding at its `where`.
///
/// Scenario: the tree tracks one Rust file of `crates/`, one of
/// `upstream/` and a page, and the change edits the page. The members are
/// five rule files, each the stand-in rule, of tests, with its `where` on
/// line 2: one over a folder that is not there; one over `upstream/`,
/// whose files no rule is put to; one over `crates/` with an `except` that
/// spares all of it; one over the pages, where a rule of tests reads no
/// file; and the stand-in rule as it is.
///
/// Expected behavior:
/// - each of the first four prints one finding of `semantic` at line 2 of
///   the rule file, that the rule covers no tracked file and is put to
///   nothing, and exits 1;
/// - the last prints nothing, and exits 0;
/// - no member starts a scan.
#[test]
fn a_rule_that_covers_no_tracked_file_is_a_finding_at_its_where() {
    let found = "[semantic] .perch/rules/tests.yaml:2: The rule `TEST-005.outcomes` covers no tracked file, so it is put to nothing. — fix: Correct the rule's `where` and its `except`, so that it covers the files that it is to judge; no rule is put to a file under `.perch/` or `upstream/`.";
    let over = |glob: &str| RULE.replace("crates/**/*.rs", glob);
    let spared = RULE.replace("  each: test\n", "  except: \"crates/**\"\n  each: test\n");
    let members = [
        (over("crates/nowhere/**/*.rs"), true),
        (over("upstream/**/*.rs"), true),
        (spared, true),
        (over("docs/**"), true),
        (RULE.to_owned(), false),
    ];
    for (rules, faulty) in members {
        let far = aside(&rules, &[("upstream/a/src/lib.rs", "// Another's.\n")]);

        let run = ran("semantic", &far);

        let printed = if faulty { vec![found] } else { Vec::new() };
        let exit = if faulty { Exit::Findings } else { Exit::Clean };
        assert_eq!(run.out, printed, "{rules}");
        assert_eq!(run.exit, exit, "{rules}");
        assert_eq!(far.scans(), 0, "{rules}");
    }
}

/// A rule that nothing measures is a finding in a change's run.
///
/// Scenario: the stand-in rule is in force, and the file of the cases is
/// empty; the change edits a page that no rule covers. The members are
/// the two modes.
///
/// Expected behavior:
/// - each prints one finding of `semantic` at the rule's line, that the
///   rule has no labelled case;
/// - each exits 1, and starts no scan.
#[test]
fn a_rule_that_nothing_measures_is_a_finding_in_a_change_s_run() {
    for mode in ["report", "enforce"] {
        let far = aside(RULE, &[(".perch/rules/cases.toml", "")])
            .later(|fake| fake.with_var("IMPORTA_SEMANTIC", mode));

        let run = ran("semantic", &far);

        assert_eq!(
            run.out,
            [
                "[semantic] .perch/rules/tests.yaml:1: The rule `TEST-005.outcomes` has no labelled case. — fix: Add a case that must fire and exemplars that must stay quiet to `.perch/rules/cases.toml`."
            ],
            "{mode}"
        );
        assert_eq!(run.exit, Exit::Findings, "{mode}");
        assert_eq!(far.scans(), 0, "{mode}");
    }
}

/// A document named by a file's name is there for every tracked file that
/// the rule covers.
///
/// Scenario: the stand-in rule sends the nearest `NOTES.md`, stated on
/// line 4 of the rule file; the change edits a page that no rule covers.
/// The members are four trees. In three, git tracks two Rust files of
/// `crates/`, in `a` and in `b`: with no `NOTES.md` anywhere; with one at
/// `crates/a/` alone; and with one at `crates/`, above both. In the fourth,
/// git tracks the file of `a` alone, and no `NOTES.md` is anywhere.
///
/// Expected behavior:
/// - the first prints one finding of `semantic` at line 4, which names the
///   file of `a`, the first, and 1 other tracked file;
/// - the second prints one at line 4, which names the file of `b` alone;
/// - the third prints nothing, and exits 0;
/// - the fourth prints one at line 4, which names its one file alone;
/// - each of those three exits 1, and no member starts a scan.
#[test]
fn a_document_named_by_a_file_s_name_is_there_for_every_file_that_the_rule_covers() {
    let rules = RULE.replace("  each: test\n", "  each: test\n  context: NOTES.md\n");
    let (a, b) = ("crates/a/src/lib.rs", "crates/b/src/lib.rs");
    let found = |said: &str| {
        vec![format!(
            "[semantic] .perch/rules/tests.yaml:4: The rule `TEST-005.outcomes` sends the nearest `NOTES.md` with each unit, and no folder above {said} — fix: Set the rule's `context` to a path from the root that is a file of the tree, add a file of that name above each such file, or spare them with the rule's `except`."
        )]
    };
    let several = found(
        "`crates/a/src/lib.rs`, or above 1 other tracked file(s) that the rule covers, holds one: the rule is put to none of them.",
    );
    let alone = |path: &str| {
        found(&format!(
            "`{path}`, a tracked file that the rule covers, holds one: the rule is not put to it."
        ))
    };
    let both = format!("{a}\0{b}\0docs/page.md\0");
    let one = format!("{a}\0docs/page.md\0");
    let members = [
        (both.as_str(), None, several),
        (both.as_str(), Some("crates/a/NOTES.md"), alone(b)),
        (both.as_str(), Some("crates/NOTES.md"), Vec::new()),
        (one.as_str(), None, alone(a)),
    ];
    for (tracked, notes, printed) in members {
        let held: Vec<(&str, &str)> = (notes.iter().map(|path| (*path, "Notes.\n")))
            .chain([(b, "// Another file.\n")])
            .collect();
        let far = aside(&rules, &held)
            .later(|fake| fake.answering("git ls-files -z --cached", exits(0, tracked)));

        let run = ran("semantic", &far);

        let exit = if printed.is_empty() {
            Exit::Clean
        } else {
            Exit::Findings
        };
        assert_eq!(run.out, printed, "{notes:?}");
        assert_eq!(run.exit, exit, "{notes:?}");
        assert_eq!(far.scans(), 0, "{notes:?}");
    }
}
