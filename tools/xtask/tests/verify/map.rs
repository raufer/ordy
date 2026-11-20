// SPDX-License-Identifier: MIT OR Apache-2.0
//! The map lint, each of its ids with a stand-in workspace that must fail,
//! and one clean stand-in that holds every exception and must pass. Each case
//! under `cases/map/` holds what cargo printed in that workspace, what
//! `verify --fast` printed there, and its manifests; the fake machine answers
//! with them, and the run must print what the real one printed.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, MAP, ROOT_MANIFEST, exits, heads, run, tool_lines};

/// The command line whose answer a case of the dependencies' policy records.
const DENY: &str = "cargo deny --offline --format json check licenses bans sources";

/// Returns the fake machine of a recorded case, and what `verify --fast`
/// printed in it. A case is a comment that says what it is, then sections,
/// each `=== <title>` and its body: what `cargo metadata` printed, what
/// `verify --fast` printed, what cargo-deny printed on standard error with
/// its exit in the title, and each manifest under its path.
pub(crate) fn planted(case: &str) -> (Fake, Vec<String>) {
    let mut fake = Fake::clean();
    let mut printed = Vec::new();
    for section in case.split("=== ").skip(1) {
        let (title, body) = section.split_once('\n').unwrap_or((section, ""));
        if title == "cargo metadata --format-version 1 --no-deps" {
            fake = fake.answering("cargo metadata", exits(0, body));
        } else if title == "verify --fast" {
            printed = body.lines().map(str::to_owned).collect();
        } else if let Some(code) = title
            .strip_prefix(DENY)
            .and_then(|rest| rest.strip_prefix(": exit "))
        {
            let code = code.parse().unwrap_or(1);
            fake = fake.answering(DENY, Answer::Exits(code, String::new(), body.to_owned()));
        } else {
            fake = fake.with_file(&format!("/r/{title}"), body);
        }
    }
    (fake, printed)
}

/// Runs `verify --fast` on a recorded case, and holds that it printed what
/// the real run printed, with the exit that earns; returns the start of each
/// line.
pub(crate) fn replayed(case: &str) -> Vec<String> {
    let (fake, printed) = planted(case);

    let run = run("verify --fast", &fake);

    assert_eq!(run.out, printed);
    let exit = if printed.is_empty() {
        Exit::Clean
    } else {
        Exit::Findings
    };
    assert_eq!(run.exit, exit);
    heads(&run.out)
}

/// The lines of a recorded manifest, from a case's text.
fn manifest<'c>(case: &'c str, path: &str) -> Vec<&'c str> {
    case.split(&format!("=== {path}\n"))
        .nth(1)
        .and_then(|rest| rest.split("=== ").next())
        .unwrap_or_default()
        .lines()
        .collect()
}

/// MAP-001: a crate depends only on what its row, its layer and the map of contexts give it.
///
/// Scenario: a stand-in workspace where `graph` depends on `facts`, on `run` and on `rules`; `rules` on `impact`; `run` on the face `cli` and on the session's `session`; `compat` on `run`; `session` on the engine's `ports`; and `ports`, in its tests, on `compat`. Each dependency sits from line 16 of its manifest, in the order given.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - every dependency but `graph` on `facts` is one `MAP-001` finding at its own line: an upward one from `graph` to `run` (line 17), `graph` on `rules` (line 18), `rules` on `impact`, the engine on a face and on the session, a crate of its own layer that the map does not name, the session's domain on a layer above it, and an upward one in tests.
#[test]
fn map_001_a_crate_depends_only_on_what_its_row_its_layer_and_the_contexts_give() {
    assert_eq!(
        replayed(include_str!("cases/map/map-001.txt")),
        [
            "[MAP-001] crates/contexts/engine/application/compat/Cargo.toml:16",
            "[MAP-001] crates/contexts/engine/application/run/Cargo.toml:16",
            "[MAP-001] crates/contexts/engine/application/run/Cargo.toml:17",
            "[MAP-001] crates/contexts/engine/domain/graph/Cargo.toml:17",
            "[MAP-001] crates/contexts/engine/domain/graph/Cargo.toml:18",
            "[MAP-001] crates/contexts/engine/domain/rules/Cargo.toml:16",
            "[MAP-001] crates/contexts/engine/ports/ports/Cargo.toml:16",
            "[MAP-001] crates/contexts/session/domain/session/Cargo.toml:16",
        ]
    );
}

/// MAP-001 names both crates, their places and the list that refused the dependency.
///
/// Scenario: the recorded lines of `rules` on `impact` and of `graph` on `rules` are read.
///
/// Expected behavior:
/// - `rules` on `impact` says that the map names `measures`, `graph` and `facts` for `rules`, and so not `impact`;
/// - `graph` on `rules` says that the map names `facts` alone for `graph`.
#[test]
fn map_001_says_which_crates_of_its_own_layer_the_map_names() {
    let (_, printed) = planted(include_str!("cases/map/map-001.txt"));

    assert!(printed.contains(&"[MAP-001] crates/contexts/engine/domain/rules/Cargo.toml:16: `rules`, in layer `domain` of context `engine`, depends on `impact`, in layer `domain` of context `engine`, and a crate depends on a crate of its own layer only where its `may_also_depend_on` in `crates/map.toml` names that crate, and that of `rules` names `measures`, `graph` and `facts`. — fix: Remove the dependency, or move what `rules` needs into a crate that it may depend on. `crates/map.toml` says what each row, context and layer may depend on.".to_owned()));
    assert!(printed.iter().any(|line| line.starts_with("[MAP-001] crates/contexts/engine/domain/graph/Cargo.toml:18: `graph`, in layer `domain` of context `engine`, depends on `rules`,") && line.contains("and that of `graph` names `facts`.")));
}

/// The clean stand-in gives no finding, with every exception of the map in it.
///
/// Scenario: a stand-in workspace of nineteen crates, each in the folder that the map gives it: the domain in its one order, `run` on `compat`, `parse-ruff` on `fold`, the session on the engine's domain and ports, a face on `run` and `formats`, a host on everything below it, `replay` on `formats`; and in tests alone, `run` and the face `cli` on `parse-ruff`, three crates on `ports-suite`, and two on the tool `model`.
///
/// Expected behavior:
/// - the run prints nothing, as the real run did, and exits clean;
/// - the case does hold the exceptions: `parse-ruff` is declared under `[dev-dependencies]` of `run` and of `cli`.
#[test]
fn the_clean_stand_in_with_every_exception_gives_no_finding() {
    let case = include_str!("cases/map/map-control.txt");

    assert_eq!(replayed(case), Vec::<String>::new());

    for path in [
        "crates/contexts/engine/application/run/Cargo.toml",
        "crates/faces/cli/Cargo.toml",
    ] {
        let lines = manifest(case, path);
        let tests = lines
            .iter()
            .position(|line| *line == "[dev-dependencies]")
            .unwrap_or(lines.len());
        assert!(
            lines
                .iter()
                .skip(tests)
                .any(|line| line.starts_with("parse-ruff = ")),
            "{path}"
        );
    }
}

/// MAP-002: a crate in no row's folder, in no layer, in an unlisted tool's folder, or not named for its folder.
///
/// Scenario: a stand-in workspace with a crate in `crates/glossary`, one in `crates/contexts/engine/store`, one in `tools/helper`, and `importa-path` in `crates/utils/paths`.
///
/// Expected behavior:
/// - each is one `MAP-002` finding on the first line of its own manifest;
/// - the face `cli`, which sits in its row's folder under its own name, gives none.
#[test]
fn map_002_a_crate_in_no_row_layer_or_tool_and_a_folder_not_named_for_it() {
    assert_eq!(
        replayed(include_str!("cases/map/map-002-places.txt")),
        [
            "[MAP-002] crates/contexts/engine/store/Cargo.toml:1",
            "[MAP-002] crates/glossary/Cargo.toml:1",
            "[MAP-002] crates/utils/paths/Cargo.toml:1",
            "[MAP-002] tools/helper/Cargo.toml:1",
        ]
    );
}

/// MAP-002: the list of members and the folders agree.
///
/// Scenario: the root manifest names `crates/formats` on line 9, the pattern `crates/utils/*` on line 10 and `./crates/formats` again on line 11, and the disk holds a crate in `crates/faces/cli` that no entry names.
///
/// Expected behavior:
/// - the pattern is a finding on line 10 of the root manifest, and the repeat on line 11;
/// - the crate that no entry names is a finding on its own manifest.
#[test]
fn map_002_members_names_a_crate_twice_by_a_pattern_and_misses_one() {
    assert_eq!(
        replayed(include_str!("cases/map/map-002-members.txt")),
        [
            "[MAP-002] Cargo.toml:10",
            "[MAP-002] Cargo.toml:11",
            "[MAP-002] crates/faces/cli/Cargo.toml:1",
        ]
    );
}

/// MAP-002: a tool depends only on what the map lists, and nothing depends on a tool outside tests.
///
/// Scenario: `replay` depends on `fold`, which its list does not hold; the host depends on `replay`; and `graph` depends on `model` outside its tests.
///
/// Expected behavior:
/// - each is one `MAP-002` finding at line 16, where its manifest declares the dependency.
#[test]
fn map_002_the_tools_depend_only_on_what_the_map_lists_and_nothing_depends_on_them() {
    assert_eq!(
        replayed(include_str!("cases/map/map-002-tools.txt")),
        [
            "[MAP-002] crates/contexts/engine/domain/graph/Cargo.toml:16",
            "[MAP-002] crates/hosts/importa/Cargo.toml:16",
            "[MAP-002] tools/replay/Cargo.toml:16",
        ]
    );
}

/// MAP-003: of a context, a face depends on a crate of its application alone.
///
/// Scenario: the face `cli` depends on the domain crate `graph` on line 16, and in its tests on `ports` on line 19.
///
/// Expected behavior:
/// - each is one `MAP-003` finding at its line, in tests too.
#[test]
fn map_003_a_face_never_depends_on_a_domain_crate() {
    assert_eq!(
        replayed(include_str!("cases/map/map-003.txt")),
        [
            "[MAP-003] crates/faces/cli/Cargo.toml:16",
            "[MAP-003] crates/faces/cli/Cargo.toml:19",
        ]
    );
}

/// MAP-004: `facts` depends on no crate of the workspace.
///
/// Scenario: `facts` depends on `fold` on line 16, and in its tests on the tool `model` on line 19.
///
/// Expected behavior:
/// - each is one `MAP-004` finding at its line: the tests' too, though any other crate may depend on `model` there.
#[test]
fn map_004_facts_depends_on_no_crate_of_the_workspace_in_its_tests_either() {
    assert_eq!(
        replayed(include_str!("cases/map/map-004.txt")),
        [
            "[MAP-004] crates/contexts/engine/domain/facts/Cargo.toml:16",
            "[MAP-004] crates/contexts/engine/domain/facts/Cargo.toml:19",
        ]
    );
}

/// MAP-005: `formats`, and every crate of `mechanisms` and of `utils`, depends on no crate of the workspace.
///
/// Scenario: `formats` and `fold` each depend on the crate `paths` of `utils`, and `clock`, of `utils` too, depends on it in its tests.
///
/// Expected behavior:
/// - each is one `MAP-005` finding at line 16 of its manifest.
#[test]
fn map_005_formats_mechanisms_and_utils_depend_on_no_crate_of_the_workspace() {
    assert_eq!(
        replayed(include_str!("cases/map/map-005.txt")),
        [
            "[MAP-005] crates/formats/Cargo.toml:16",
            "[MAP-005] crates/mechanisms/fold/Cargo.toml:16",
            "[MAP-005] crates/utils/clock/Cargo.toml:16",
        ]
    );
}

/// MAP-007: only a host depends on `infrastructure`, and the exception holds in tests alone.
///
/// Scenario: `run` and the face `cli` each depend on `parse-ruff` outside their tests; `compat` depends on it in its tests, and `ports-suite` on `tree-git` in its tests, neither of which the exception names; and the face `python` depends on `parse-ruff` in its tests while it has an example.
///
/// Expected behavior:
/// - each is one `MAP-007` finding at line 16 of its manifest;
/// - the findings on `parse-ruff` say whose tests alone may depend on it, and the example's says that Cargo gives it the tests' dependency.
#[test]
fn map_007_only_a_host_depends_on_infrastructure() {
    let case = include_str!("cases/map/map-007.txt");

    assert_eq!(
        replayed(case),
        [
            "[MAP-007] crates/contexts/engine/application/compat/Cargo.toml:16",
            "[MAP-007] crates/contexts/engine/application/run/Cargo.toml:16",
            "[MAP-007] crates/contexts/engine/ports/ports-suite/Cargo.toml:16",
            "[MAP-007] crates/faces/cli/Cargo.toml:16",
            "[MAP-007] crates/faces/python/Cargo.toml:16",
        ]
    );
    let (_, printed) = planted(case);
    assert!(printed.contains(&"[MAP-007] crates/faces/cli/Cargo.toml:16: `cli`, in row `faces`, depends on `parse-ruff`, in layer `infrastructure` of context `engine`, and only row `hosts` may depend on layer `infrastructure`. The tests of the crate `run` of context `engine` and of a crate of row `faces` alone may depend on `parse-ruff`. — fix: Depend on the port that `parse-ruff` implements, and let a host pass `parse-ruff` in.".to_owned()));
    assert!(printed.contains(&"[MAP-007] crates/faces/python/Cargo.toml:16: `python` depends in its tests on `parse-ruff`, and Cargo gives its example `demo` that dependency too, while only tests may reach `parse-ruff`. — fix: Move the example `demo` to a crate whose tests do not depend on `parse-ruff`, or remove it.".to_owned()));
}

/// MAP-012: `ports-suite` is only ever a test's dependency.
///
/// Scenario: `run` and the host each depend on `ports-suite` outside their tests.
///
/// Expected behavior:
/// - each is one `MAP-012` finding at line 16 of its manifest, though each may depend on it in its tests.
#[test]
fn map_012_a_suite_is_only_ever_a_test_s_dependency() {
    assert_eq!(
        replayed(include_str!("cases/map/map-012.txt")),
        [
            "[MAP-012] crates/contexts/engine/application/run/Cargo.toml:16",
            "[MAP-012] crates/hosts/importa/Cargo.toml:16",
        ]
    );
}

/// A dependency declared under another key than its crate's name is found at that key.
///
/// Scenario: line 16 of the recorded manifest of `cli` declares the crate `importa-graph` under the key `graph`.
///
/// Expected behavior:
/// - the finding is at line 16, and names the crate by its word, `graph`.
#[test]
fn a_renamed_dependency_is_found_at_its_own_key() {
    let case = include_str!("cases/map/map-003.txt");
    let (_, printed) = planted(case);

    assert!(printed.iter().any(|line| line.starts_with(
        "[MAP-003] crates/faces/cli/Cargo.toml:16: `cli`, in row `faces`, depends on `graph`,"
    )));
    assert_eq!(
        manifest(case, "crates/faces/cli/Cargo.toml").get(15),
        Some(
            &"graph = { path = \"../../contexts/engine/domain/graph\", package = \"importa-graph\" }"
        )
    );
}

/// The tree's own map holds the tree's own crates.
///
/// Scenario: `verify --fast` runs on the clean machine, which holds the tree's map and root manifest and describes the tool alone.
///
/// Expected behavior:
/// - it exits clean;
/// - the note of `map` says that it ran and found nothing.
#[test]
fn the_tree_s_own_map_holds_its_own_crates() {
    let run = run("verify --fast", &Fake::clean());

    assert_eq!(run.exit, Exit::Clean);
    assert!(
        run.err
            .iter()
            .any(|line| line.starts_with("note: `map` ran in ")
                && line.ends_with("with 0 finding(s) and 0 failed tool(s)."))
    );
}

/// A map that cannot be judged by is a finding, and no crate is judged by it.
///
/// Scenario: the stand-in of `MAP-001`, which earns eight findings, is judged by a map in which `mechanisms`, on line 42, may depend on `faces`, a row above it.
///
/// Expected behavior:
/// - the one finding is `[map]` at line 42, with its fix;
/// - none of the eight findings is printed.
#[test]
fn a_map_that_cannot_be_judged_by_is_a_finding_and_no_crate_is_judged() {
    let map = MAP.1.replace(
        "says = \"Closed formal machinery that knows no word of importa.\"\nholds = \"crates\"\nmay_depend_on = []",
        "says = \"Closed formal machinery that knows no word of importa.\"\nholds = \"crates\"\nmay_depend_on = [\"faces\"]",
    );
    let (fake, _) = planted(include_str!("cases/map/map-001.txt"));
    let fake = fake.with_file(MAP.0, &map);

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[map] crates/map.toml:42: `mechanisms` may depend on `faces`, a row above it, and dependencies run downward. — fix: Remove `faces` from `may_depend_on` of `mechanisms`."
        ]
    );
}

/// A missing map is a finding.
///
/// Scenario: the clean machine loses `crates/map.toml`.
///
/// Expected behavior:
/// - `verify --fast` exits with one `[map]` finding on line 1, that the map cannot be read, with the system's reason and the fix.
#[test]
fn a_missing_map_is_a_finding() {
    let mut fake = Fake::clean();
    fake.files.retain(|(path, _)| path.to_str() != Some(MAP.0));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[map] crates/map.toml:1: The map cannot be read: No such file or directory. — fix: Restore `crates/map.toml`, which says what each row, context and layer may depend on."
        ]
    );
}

/// A root manifest that cannot be read is the tool's own failure, and no finding.
///
/// Scenario: the clean machine loses the root `Cargo.toml`.
///
/// Expected behavior:
/// - `verify --fast` exits 2, with no finding;
/// - its one failed tool is `xtask`, with the system's reason and the fix.
#[test]
fn a_root_manifest_that_cannot_be_read_is_the_tool_s_failure() {
    let mut fake = Fake::clean();
    fake.files
        .retain(|(path, _)| path.to_str() != Some(ROOT_MANIFEST.0));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `xtask` failed: The root `Cargo.toml` cannot be read: No such file or directory. — fix: Make the root `Cargo.toml` readable TOML, and run `cargo xtask verify` again."
        ]
    );
}

/// A change to a manifest or to the map runs the lint, and any other change does not.
///
/// Scenario: in git, the one changed path is first `crates/map.toml`, and then `tools/AGENTS.md`.
///
/// Expected behavior:
/// - both runs exit clean;
/// - for the map, the lint asks cargo for the members, after the one description that every run reads: two in all;
/// - for the hub, it asks nothing more, and its note says what the change does not touch.
#[test]
fn a_change_to_a_manifest_or_the_map_runs_the_lint_and_any_other_does_not() {
    let fake = Fake::clean().in_git("M\0crates/map.toml\0", "");

    let watched = run("verify --fast", &fake);

    assert_eq!(watched.exit, Exit::Clean);
    assert_eq!(fake.lines("cargo metadata").len(), 2);

    let fake = Fake::clean().in_git("M\0tools/AGENTS.md\0", "");

    let unwatched = run("verify --fast", &fake);

    assert_eq!(unwatched.exit, Exit::Clean);
    assert_eq!(fake.lines("cargo metadata").len(), 1);
    assert!(unwatched.err.contains(
        &"note: `map` did not run. The change touches no `Cargo.toml`, not `crates/map.toml`, and no example or bench.".to_owned()
    ));
}
