// SPDX-License-Identifier: MIT OR Apache-2.0
//! The entry that a change adds: each change of it held as a waiting file
//! is, at the line of its own table.

use super::held;
use crate::changelog::release::entry::read;
use crate::changelog::surfaces::{self, Table};

/// The licence's line, as an entry opens.
const LICENCE: &str = concat!("# SPDX-", "License-Identifier: MIT OR Apache-2.0\n");

/// A table of one surface, `output.v1`.
fn table() -> Table {
    surfaces::read(
        "tools/xtask/surfaces.toml",
        "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"a/*.json\"]\n",
    )
    .expect("the table reads")
}

/// Returns the entry of `0.1.1` with three changes, `a`, `b` and `c`, whose tables start at the lines 5, 12 and 19; `b` is written as `second` gives its kind, its surfaces and its text.
fn entry(second: &str) -> String {
    format!(
        "{LICENCE}version = \"0.1.1\"\nday = \"2026-11-28\"\n\n[[change]]\nname = \"a\"\nkind = \"fixed\"\nbreaks = false\nsurfaces = [\"output.v1\"]\ntext = \"A refusal names its option.\"\n\n[[change]]\nname = \"b\"\n{second}\n\n[[change]]\nname = \"c\"\nkind = \"added\"\nbreaks = false\nsurfaces = [\"output.v1\"]\ntext = \"See `https://example.org`.\"\n"
    )
}

/// Returns the findings of the entry whose second change is `second`, each as its line; `left` names the surfaces that left the table or that a release held.
fn found(second: &str, left: &[&str]) -> Vec<String> {
    let text = entry(second);
    let entry = read("0.1.1.toml", &text).expect("the entry has its form");
    let left: Vec<String> = left.iter().map(|name| (*name).to_owned()).collect();
    held("releases/0.1.1.toml", &text, &entry, &table(), &left)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// An entry whose changes each have the form of a change's file gives no finding.
///
/// Scenario: the entry of `0.1.1` is held, with three changes: two that name a row of the table, one of which holds an address in a code span, and one of the kind `removed` that names `records.v1`, a surface that a release held.
///
/// Expected behavior:
/// - no finding.
#[test]
fn an_entry_whose_changes_each_have_the_form_of_a_change_s_file_gives_no_finding() {
    assert_eq!(
        found(
            "kind = \"removed\"\nbreaks = true\nsurfaces = [\"records.v1\"]\ntext = \"Records are gone.\"",
            &["records.v1"]
        ),
        [""; 0]
    );
}

/// A change of an added entry that a waiting file could not have said is a finding at the line of that change's table.
///
/// Scenario: the entry is held four times, with its second change, whose table starts at line 12, altered: it names `output.v9`, which is no row and which no release held; it is of the kind `removed` and names `records.v1`, which no release held either; its text has no full stop; its text holds a bare address, and it names `output.v1` twice.
///
/// Expected behavior:
/// - each finding is `CHANGE-001`, at line 12 of the entry, and opens by naming the change `b`;
/// - the first says that `surfaces` names `output.v9`, and gives the nearest row;
/// - the second says the same of `records.v1`;
/// - the third says that `text` does not end with a full stop;
/// - the fourth is two findings: the surface named twice, and the bare address.
#[test]
fn a_change_of_an_added_entry_that_a_waiting_file_could_not_have_said_is_a_finding() {
    let at = "[CHANGE-001] releases/0.1.1.toml:12: The change `b` of this entry:";
    let nearest = "Name the surface as the table spells it; the nearest is `output.v1`.";
    let text =
        "Give `text` one sentence for a person, as a text on one line that ends with a full stop.";

    assert_eq!(
        found(
            "kind = \"fixed\"\nbreaks = false\nsurfaces = [\"output.v9\"]\ntext = \"A fix.\"",
            &[]
        ),
        [format!(
            "{at} `surfaces` names `output.v9`, which is no surface of `tools/xtask/surfaces.toml`. — fix: {nearest}"
        )]
    );
    assert_eq!(
        found(
            "kind = \"removed\"\nbreaks = true\nsurfaces = [\"records.v1\"]\ntext = \"Records are gone.\"",
            &[]
        ),
        [format!(
            "{at} `surfaces` names `records.v1`, which is no surface of `tools/xtask/surfaces.toml`. — fix: {nearest}"
        )]
    );
    assert_eq!(
        found(
            "kind = \"fixed\"\nbreaks = false\nsurfaces = [\"output.v1\"]\ntext = \"No full stop\"",
            &[]
        ),
        [format!(
            "{at} `text` does not end with a full stop. — fix: {text}"
        )]
    );
    assert_eq!(
        found(
            "kind = \"fixed\"\nbreaks = false\nsurfaces = [\"output.v1\", \"output.v1\"]\ntext = \"See www.example.org.\"",
            &[]
        ),
        [
            format!("{at} `surfaces` names `output.v1` twice. — fix: Name each surface once."),
            format!(
                "{at} `text` holds the bare address `www.example.org`, which a renderer of the changelog makes a link. — fix: Write the address in a code span, between backticks: the page then shows it as text, and no renderer makes it a link."
            ),
        ]
    );
}
