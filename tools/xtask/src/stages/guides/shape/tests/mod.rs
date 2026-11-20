// SPDX-License-Identifier: MIT OR Apache-2.0
//! `GUIDE-003`, judgment by judgment, on trees built by hand: where a hub
//! is owed and where one may stand here, and the form of one hub in `form`.

mod form;

use super::findings;
use crate::stages::guides::Scope;
use crate::stages::guides::tree::{Source, Tree};

/// What mends a stale generated line, as every such finding ends.
const GEN: &str = " — fix: Run `cargo xtask gen`, and commit what it writes.";

/// A tree of the program and the tool, where every owed hub stands in its
/// form: the root, `crates`, the row `hosts`, the program, `tools` and the
/// tool.
fn clean() -> Tree {
    let mut tree = Tree {
        crates: ["crates/hosts/importa", "tools/xtask"]
            .map(str::to_owned)
            .to_vec(),
        ..Tree::default()
    };
    let hubs = [
        (
            "",
            "The fake tree.\n\n## Rules\n\n- A rule.\n\n## Map\n\n<!-- begin generated map -->\n- [`crates/`](crates/AGENTS.md): the workspace.\n- [`tools/`](tools/AGENTS.md): the tools.\n<!-- end generated map -->\n",
        ),
        (
            "crates",
            "The workspace.\n\n## Map\n\n<!-- begin generated map -->\n- [`hosts/`](hosts/AGENTS.md): the programs.\n<!-- end generated map -->\n\n## Language\n\nOwns: no word.\n",
        ),
        (
            "crates/hosts",
            "The programs.\n\n## Map\n\n<!-- begin generated map -->\n- [`importa/`](importa/AGENTS.md): the program.\n<!-- end generated map -->\n",
        ),
        (
            "crates/hosts/importa",
            "The program.\n\n## Rules\n\n- A rule.\n",
        ),
        (
            "tools",
            "The tools.\n\n## Map\n\n<!-- begin generated map -->\n- [`xtask/`](xtask/AGENTS.md): the tool.\n<!-- end generated map -->\n",
        ),
        (
            "tools/xtask",
            "The tool.\n\n## Rules\n\n- A rule.\n\n## Language\n\nOwns: no word.\n\n## Commands\n\nNone.\n\n## Pointers\n\nNone.\n",
        ),
    ];
    for (folder, text) in hubs {
        tree.hubs.insert(folder.to_owned(), text.to_owned());
        tree.owed.insert(folder.to_owned());
    }
    tree.sources.insert(
        "crates/hosts".to_owned(),
        Source::Says("The programs.".to_owned()),
    );
    tree.rank.insert("crates/hosts".to_owned(), 0);
    for (folder, file, line) in [
        (
            "crates/hosts/importa",
            "crates/hosts/importa/src/main.rs",
            "The program.",
        ),
        ("tools/xtask", "tools/xtask/src/lib.rs", "The tool."),
    ] {
        tree.sources.insert(
            folder.to_owned(),
            Source::Doc {
                file: file.to_owned(),
                line: Some(line.to_owned()),
            },
        );
    }
    tree
}

/// The lines that the findings of `tree` print, every hub judged.
fn printed(tree: &Tree) -> Vec<String> {
    findings(tree, &Scope::All)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// The clean tree with the hub in `folder` rewritten by `change`.
fn with(folder: &str, change: impl Fn(&str) -> String) -> Tree {
    let mut tree = clean();
    let text = tree.hubs.get(folder).map(|text| change(text));
    if let Some(text) = text {
        tree.hubs.insert(folder.to_owned(), text);
    }
    tree
}

/// A tree where every owed hub stands in its form gives nothing.
///
/// Scenario: the tree of the program and the tool, with its six hubs, each in the fixed form with its generated lines current.
///
/// Expected behavior:
/// - the lint finds nothing.
#[test]
fn a_tree_whose_hubs_stand_in_their_form_gives_nothing() {
    assert_eq!(printed(&clean()), Vec::<String>::new());
}

/// Every part that owes a hub has one: the root, a crate, a member and a folder between a crate and the top.
///
/// Scenario: the clean tree loses, one at a time, its root hub, the program's hub, the hub of the member `tools`, and the hub of the row `hosts`; then `docs`, a member on disk, owes a hub and has none.
///
/// Expected behavior:
/// - each gives one finding at the hub that is missing, at line 1, which says what the folder is;
/// - the fix names `## Map` with its markers where the folder holds a part, and `## Language` where its class requires it: neither for the program, the map for `tools`, the language for `docs`.
#[test]
fn every_part_that_owes_a_hub_has_one() {
    let without = |folder: &str| {
        let mut tree = clean();
        tree.hubs.remove(folder);
        printed(&tree)
            .into_iter()
            .filter(|line| line.contains("has no root hub") || line.contains("has no hub"))
            .collect::<Vec<_>>()
    };
    let write = |path: &str, parts: &str| {
        format!(
            " — fix: Write `{path}`, short, from what is in fact under the folder: a first line that says what the part is, `## Rules` with what holds there{parts}; then run `cargo xtask gen`, which writes the generated lines."
        )
    };
    let map = ", `## Map` holding `<!-- begin generated map -->` and `<!-- end generated map -->`";

    assert_eq!(
        without(""),
        [format!(
            "[GUIDE-003] AGENTS.md:1: The repository has no root hub.{}",
            write("AGENTS.md", map)
        )]
    );
    assert_eq!(
        without("crates/hosts/importa"),
        [format!(
            "[GUIDE-003] crates/hosts/importa/AGENTS.md:1: The crate `crates/hosts/importa` has no hub, and every crate has one.{}",
            write("crates/hosts/importa/AGENTS.md", "")
        )]
    );
    assert_eq!(
        without("tools"),
        [format!(
            "[GUIDE-003] tools/AGENTS.md:1: The member `tools` has no hub, and every member has one.{}",
            write("tools/AGENTS.md", map)
        )]
    );
    assert_eq!(
        without("crates/hosts"),
        [format!(
            "[GUIDE-003] crates/hosts/AGENTS.md:1: The folder `crates/hosts` lies between a crate and the repository's top and has no hub, and every such folder has one.{}",
            write("crates/hosts/AGENTS.md", map)
        )]
    );
    let mut tree = clean();
    tree.owed.insert("docs".to_owned());
    assert!(printed(&tree).contains(&format!(
        "[GUIDE-003] docs/AGENTS.md:1: The member `docs` has no hub, and every member has one.{}",
        write("docs/AGENTS.md", ", `## Language`")
    )));
}

/// A hub stands only where one is owed, or inside a crate, or at a place of the table.
///
/// Scenario: the clean tree gains a hub in `docs/spec`, which is no crate, lies in none, is between no crate and the top, and is no member; then one in `tools/xtask/src/map`, a folder inside a crate; then one in `crates/utils`, a row of the table that holds no crate.
///
/// Expected behavior:
/// - the first gives one finding at that hub;
/// - the hub inside a crate and the hub of the listed row are admitted: neither is such a finding.
#[test]
fn a_hub_stands_only_where_one_is_owed_or_admitted() {
    let mut tree = clean();
    tree.hubs
        .insert("docs/spec".to_owned(), "The pages.\n".to_owned());

    assert_eq!(
        printed(&tree),
        [
            "[GUIDE-003] docs/spec/AGENTS.md:1: No hub is owed here, and none may stand here: the folder is no crate and lies in none, is no folder between a crate and the repository's top, and is no member. — fix: Move each of its rules to the hub of the folder above, and remove this hub."
        ]
    );
    for admitted in ["tools/xtask/src/map", "crates/utils"] {
        let mut tree = clean();
        tree.hubs
            .insert(admitted.to_owned(), "A part.\n".to_owned());
        let found = printed(&tree);
        assert!(
            found
                .iter()
                .all(|line| !line.contains("No hub is owed here")),
            "{admitted}: {found:?}"
        );
    }
}

/// A part whose file has no first doc paragraph gives its hub no line, and the hub's first line is then written by hand.
///
/// Scenario: the program's `src/main.rs` holds no `//!` paragraph, so the program has a source and no line; its hub opens with a sentence of its own.
///
/// Expected behavior:
/// - nothing is found: neither at the file, whose missing documentation is the compiler's to report, nor at the hub's first line, which is judged against no line.
#[test]
fn a_part_whose_file_has_no_doc_paragraph_gives_its_hub_no_line() {
    let mut tree = with("crates/hosts/importa", |text| {
        text.replace("The program.\n", "A program, said by hand.\n")
    });
    tree.sources.insert(
        "crates/hosts/importa".to_owned(),
        Source::Doc {
            file: "crates/hosts/importa/src/main.rs".to_owned(),
            line: None,
        },
    );
    let row = "- [`importa/`](importa/AGENTS.md): a program, said by hand.";
    let hosts = tree
        .hubs
        .get("crates/hosts")
        .map(|text| text.replace("- [`importa/`](importa/AGENTS.md): the program.", row));
    if let Some(hosts) = hosts {
        tree.hubs.insert("crates/hosts".to_owned(), hosts);
    }

    assert_eq!(printed(&tree), Vec::<String>::new());
}
