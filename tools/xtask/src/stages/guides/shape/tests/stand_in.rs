// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree of the program and the tool where every owed hub stands in its
//! form, and what the lint prints of it as it is and with one hub
//! rewritten.

use crate::stages::guides::Scope;
use crate::stages::guides::shape::findings;
use crate::stages::guides::tree::{Source, Tree};

/// What mends a stale generated line, as every such finding ends.
pub(super) const GEN: &str = " — fix: Run `cargo xtask gen`, and commit what it writes.";

/// A tree of the program and the tool, where every owed hub stands in its
/// form: the root, `crates`, the row `hosts`, the program, `tools` and the
/// tool.
pub(super) fn clean() -> Tree {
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
pub(super) fn printed(tree: &Tree) -> Vec<String> {
    findings(tree, &Scope::All)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// The clean tree with the hub in `folder` rewritten by `change`.
pub(super) fn with(folder: &str, change: impl Fn(&str) -> String) -> Tree {
    let mut tree = clean();
    let text = tree.hubs.get(folder).map(|text| change(text));
    if let Some(text) = text {
        tree.hubs.insert(folder.to_owned(), text);
    }
    tree
}
