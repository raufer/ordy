// SPDX-License-Identifier: MIT OR Apache-2.0
//! The census of the table of lints, read from the tree: every row is
//! proved to bite, and the hub that a row names states the row's id.
//!
//! A lint is proved under each code that its findings are reported as: its
//! own id, or the codes of the outside tool that holds it. A code is proved
//! by a recorded case, a file under `cases/` that holds a line of what
//! `verify` printed, opening `[<code>] `, and that a Rust file of the tool
//! includes by its path; or by a test of the tool that writes such a line
//! out, a text that opens `"[<code>] `. A case that no file includes proves
//! nothing: nothing replays it.
//!
//! The census is of rows, so the other way is held too: every lint id that
//! the tool's sources hold outside their tests, in code or in a comment, is
//! a row, or a code that a row reports under. A lint that reported under an
//! id of no row would be proved by nothing and explained by nothing.

use std::fs;
use std::path::Path;

use xtask::lints::own::OWN_FINDINGS;
use xtask::lints::{Lint, Reported, TABLE, of_a_family};
use xtask::stages::guides::markdown::ids_in;
use xtask::stages::guides::tree::of_tests;

/// Every file under `folder`, by its path from `folder` with `/` between
/// its parts, with its text, in the order of the paths; a file that is no
/// text is left out.
fn files(folder: &Path) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(next) = folders.pop() {
        // A folder that cannot be listed gives no file, and the census then
        // names what is left unproved.
        let Ok(entries) = fs::read_dir(&next) else {
            continue;
        };
        for path in entries.flatten().map(|entry| entry.path()) {
            if path.is_dir() {
                folders.push(path);
            } else if let (Ok(text), Ok(inside)) =
                (fs::read_to_string(&path), path.strip_prefix(folder))
            {
                found.push((inside.to_string_lossy().replace('\\', "/"), text));
            }
        }
    }
    found.sort();
    found
}

/// The tool's own folder, from the repository's top.
const TOOL: &str = "tools/xtask/";

/// Each hub outside the tool's folder that a row of the table names, by its
/// path from the repository's top, with its text. Each is embedded, so that
/// a change to one is a change to what this crate is built from: a hub
/// that a row names and that is not here fails the test below until it is.
const OUTSIDE: [(&str, &str); 1] = [("AGENTS.md", include_str!("../../../../../AGENTS.md"))];

/// The tool's own hub, embedded like those outside its folder.
const OWN: (&str, &str) = ("tools/xtask/AGENTS.md", include_str!("../../../AGENTS.md"));

/// The folder of the tool's sources, from the repository's top: a hub of a
/// part of the tool is read from under it, as the tree holds it.
const SOURCES: &str = "tools/xtask/src/";

/// The text of the hub at `hub`, from the repository's top: of the tool's
/// sources as the tree holds it, and else as this file embeds it; none for
/// a hub that is in neither.
fn hub_text(hub: &str) -> Option<String> {
    if let Some(inside) = hub.strip_prefix(SOURCES) {
        let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        return fs::read_to_string(sources.join(inside)).ok();
    }
    OUTSIDE
        .iter()
        .chain([&OWN])
        .find(|(path, _)| *path == hub)
        .map(|(_, text)| (*text).to_owned())
}

/// The codes that the findings of `lint` are reported as.
fn codes(lint: &Lint) -> Vec<&'static str> {
    match lint.reported {
        Reported::Own => vec![lint.id],
        Reported::As(codes) => codes.to_vec(),
    }
}

/// Returns each code of `table` that nothing proves, as `<id>` or `<id>, as
/// <code>`: no case of `cases`, each by its path under `cases/`, that a file
/// of `sources` includes, and no text of `sources` that writes its line out.
fn unproved(
    table: &[Lint],
    cases: &[(String, String)],
    sources: &[(String, String)],
) -> Vec<String> {
    let included = |case: &str| {
        let named = format!("cases/{case}\"");
        sources.iter().any(|(_, text)| text.contains(&named))
    };
    let mut found = Vec::new();
    for lint in table {
        for code in codes(lint) {
            let line = format!("[{code}] ");
            let recorded = cases.iter().any(|(path, text)| {
                text.lines().any(|printed| printed.starts_with(&line)) && included(path)
            });
            let written = format!("\"{line}");
            let planted = sources.iter().any(|(_, text)| text.contains(&written));
            if !recorded && !planted {
                found.push(if code == lint.id {
                    code.to_owned()
                } else {
                    format!("{}, as {code}", lint.id)
                });
            }
        }
    }
    found
}

/// The Rust files of the tool, its sources and its tests, each with its text.
fn sources() -> Vec<(String, String)> {
    let mut found = files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
    found.extend(files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests")));
    found.retain(|(path, _)| {
        Path::new(path)
            .extension()
            .is_some_and(|extension| extension == "rs")
    });
    found
}

/// Every lint of the table has a recorded case that a test includes, or a test that writes its finding out.
///
/// Scenario: the table is held to the tree: the files under the tool's `tests/verify/cases/`, and the Rust files of its sources and its tests.
///
/// Expected behavior:
/// - no code of the table is unproved: each id that the tool reports itself, and each of Clippy's five codes that carry `OUT-001`.
#[test]
fn every_lint_of_the_table_has_a_case_that_must_fail() {
    let cases = files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/verify/cases"));

    let unproved = unproved(TABLE, &cases, &sources());

    assert_eq!(
        unproved,
        Vec::<String>::new(),
        "each of these has no recorded case that a test includes, and no test that writes its finding out"
    );
}

/// The census names a lint that nothing proves, and counts neither a case that no test includes nor a line that is no finding.
///
/// Scenario: a table of six rows is held to two cases and two sources. `ONE-001` has a recorded line in a case that a source includes; `TWO-001` has a line that a test writes out; `THREE-001` has a recorded line in a case that no source includes; `FOUR-001` is named in a case and in a source, and never at the start of a printed line or of a text; `FIVE-001` is reported as two outside codes, one with a recorded line and one with none; `SIX-001` has nothing.
///
/// Expected behavior:
/// - `ONE-001` and `TWO-001` are proved;
/// - `THREE-001`, `FOUR-001` and `SIX-001` are unproved, each by its id;
/// - `FIVE-001` is unproved under the one code that has no line, which is named beside its id.
#[test]
fn the_census_names_a_lint_that_nothing_proves() {
    let row = |id: &'static str, reported: Reported| Lint {
        id,
        holds: "",
        hub: "",
        mend: "",
        reported,
    };
    let table = [
        row("ONE-001", Reported::Own),
        row("TWO-001", Reported::Own),
        row("THREE-001", Reported::Own),
        row("FOUR-001", Reported::Own),
        row("FIVE-001", Reported::As(&["tool::held", "tool::lost"])),
        row("SIX-001", Reported::Own),
    ];
    let text = |path: &str, text: &str| (path.to_owned(), text.to_owned());
    let cases = [
        text(
            "a/replayed.txt",
            "=== verify\n[ONE-001] a.rs:1: One. — fix: Mend.\n[tool::held] a.rs:2: Held. — fix: Mend.\nsee [FOUR-001] here\n",
        ),
        text(
            "a/forgotten.txt",
            "=== verify\n[THREE-001] a.rs:1: Three.\n",
        ),
    ];
    let sources = [
        text(
            "tests/a.rs",
            "let case = include_str!(\"../cases/a/replayed.txt\");\nassert_eq!(line, \"[TWO-001] a.rs:1: Two.\");\n",
        ),
        text(
            "src/b.rs",
            "// FOUR-001 is named here, and [FOUR-001] too\n",
        ),
    ];

    assert_eq!(
        unproved(&table, &cases, &sources),
        [
            "THREE-001",
            "FOUR-001",
            "FIVE-001, as tool::lost",
            "SIX-001"
        ]
    );
}

/// The hub that a row names is a hub of the tree, and states the row's id.
///
/// Scenario: for each row of the table, the hub that it names is read: a hub of the tool's own folder from the tree, and a hub outside it from the texts that this file embeds.
///
/// Expected behavior:
/// - the hubs outside the tool's folder that the rows name are exactly the ones embedded: the root hub alone;
/// - each hub is there, and holds the row's id as a word of a lint id's form.
#[test]
fn the_hub_that_a_row_names_states_the_row_s_id() {
    let mut outside: Vec<&str> = TABLE
        .iter()
        .map(|lint| lint.hub)
        .filter(|hub| !hub.starts_with(TOOL))
        .collect();
    outside.sort_unstable();
    outside.dedup();
    let embedded: Vec<&str> = OUTSIDE.iter().map(|(path, _)| *path).collect();
    assert_eq!(
        outside, embedded,
        "a hub outside the tool's folder that a row names is embedded in `OUTSIDE`, and no other"
    );
    assert_eq!(embedded, ["AGENTS.md"]);

    let silent: Vec<String> = TABLE
        .iter()
        .filter(|lint| {
            let text = hub_text(lint.hub).unwrap_or_default();
            !ids_in(&text).iter().any(|id| id == lint.id)
        })
        .map(|lint| format!("{} in {}", lint.id, lint.hub))
        .collect();

    assert_eq!(
        silent,
        Vec::<String>::new(),
        "each of these hubs is missing, or does not name the id of the row that names it"
    );
}

/// The hub that an own finding names is a hub of the tree, and states the finding's word as a finding prints it.
///
/// Scenario: for each own finding of the tool's table of them, the hub that it names is read, as the test above reads a row's.
///
/// Expected behavior:
/// - each hub is there, and holds the word between `[` and `]` in a code span, as `` `[map]` ``.
#[test]
fn the_hub_that_an_own_finding_names_states_its_word() {
    let silent: Vec<String> = OWN_FINDINGS
        .iter()
        .filter(|own| {
            let text = hub_text(own.hub).unwrap_or_default();
            !text.contains(&format!("`[{}]`", own.word))
        })
        .map(|own| format!("{} in {}", own.word, own.hub))
        .collect();

    assert_eq!(
        silent,
        Vec::<String>::new(),
        "each of these hubs is missing, or does not name the own finding that names it"
    );
}

/// Returns each lint id that `sources`, each by its path under the tool's
/// `src/`, hold outside their tests and that is no row of `table` and no
/// code that a row reports under, as `<id> in <path>`. A lint id is a word
/// of the form and of a family of the tool's list; a file's tests are a
/// file of tests by its place, and what follows the first `#[cfg(test)]`
/// of any other.
fn strays(table: &[Lint], sources: &[(String, String)]) -> Vec<String> {
    let held = |word: &str| {
        table
            .iter()
            .any(|lint| lint.id == word || codes(lint).contains(&word))
    };
    let mut found = Vec::new();
    for (path, text) in sources.iter().filter(|(path, _)| !of_tests(path)) {
        let own = text.split("#[cfg(test)]").next().unwrap_or_default();
        let mut ids = ids_in(own);
        ids.retain(|word| of_a_family(word) && !held(word));
        ids.dedup();
        found.extend(ids.iter().map(|id| format!("{id} in {path}")));
    }
    found
}

/// Every lint id that the tool's sources hold outside their tests is a row of the table.
///
/// Scenario: the Rust files under the tool's `src/` are read from the tree, each without its tests.
///
/// Expected behavior:
/// - no word of a lint id's form and of a family of the list is held that is no row's id and no code that a row reports under.
#[test]
fn every_lint_id_that_the_sources_hold_is_a_row_of_the_table() {
    let mut sources = files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
    sources.retain(|(path, _)| {
        Path::new(path)
            .extension()
            .is_some_and(|extension| extension == "rs")
    });

    assert_eq!(
        strays(TABLE, &sources),
        Vec::<String>::new(),
        "each of these ids is held by a source of the tool, and no row of the table has it"
    );
}

/// The census names a lint id that a source holds and no row has, and reads neither a file's tests nor a word of no family.
///
/// Scenario: a table of two rows, `MAP-001` and `OUT-001`, which is reported as the outside code `TREE-900`, is held to four sources. The first holds the first row's id in a constant, the second row's id and its outside code, `MAP-002` in a comment, `PEP-484`, which is of no family, and, after its `#[cfg(test)]`, `MAP-777`. The second, a `tests.rs`, holds `MAP-778`, and the third, under a folder `tests`, `MAP-779`. The fourth holds `GUIDE-012` in a doc comment, twice.
///
/// Expected behavior:
/// - `MAP-002` and `GUIDE-012` are named, each once with its file;
/// - the two rows' ids, the code that a row reports under, the word of no family and the three ids that only tests hold are not.
#[test]
fn the_census_names_a_lint_id_that_a_source_holds_and_no_row_has() {
    let row = |id: &'static str, reported: Reported| Lint {
        id,
        holds: "",
        hub: "",
        mend: "",
        reported,
    };
    let table = [
        row("MAP-001", Reported::Own),
        row("OUT-001", Reported::As(&["TREE-900"])),
    ];
    let text = |path: &str, text: &str| (path.to_owned(), text.to_owned());
    let sources = [
        text(
            "a.rs",
            "pub const ID: &str = \"MAP-001\"; // OUT-001 as TREE-900, never MAP-002 or PEP-484\n#[cfg(test)]\nmod tests {\n    const PLANTED: &str = \"MAP-777\";\n}\n",
        ),
        text("a/tests.rs", "const PLANTED: &str = \"MAP-778\";\n"),
        text("tests/b.rs", "const PLANTED: &str = \"MAP-779\";\n"),
        text("c.rs", "/// `GUIDE-012` is planted, and GUIDE-012 again.\n"),
    ];

    assert_eq!(
        strays(&table, &sources),
        ["MAP-002 in a.rs", "GUIDE-012 in c.rs"]
    );
}
