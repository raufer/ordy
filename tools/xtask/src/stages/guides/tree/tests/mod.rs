// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree as the lints read it: a part's own line, the places and their
//! children, a chain, a class, and a hub that cannot be read. What the walk
//! enters, which names exist and which hub is a link are in `walk`, and what
//! git ignores in `ignored`.

use super::{Source, Tree, first_doc_paragraph, hub_folder, hub_path};
use crate::stages::guides::class::Class;
use crate::stages::guides::stub::{Stub, context, context_with};
use std::collections::BTreeMap;

mod ignored;
mod walk;

fn tree() -> Tree {
    let mut tree = Tree {
        crates: ["crates/formats", "crates/faces/cli", "tools/xtask"]
            .map(str::to_owned)
            .to_vec(),
        ..Tree::default()
    };
    for folder in [
        "",
        "crates",
        "crates/faces",
        "crates/faces/cli",
        "crates/formats",
        "tools",
        "tools/xtask",
        "tools/xtask/src/map",
        "docs",
        "docs/spec",
    ] {
        tree.hubs.insert(folder.to_owned(), String::new());
    }
    tree.owed.insert("crates/hosts".to_owned());
    tree.owed.insert("vendor/kept".to_owned());
    tree.rank.insert("crates/hosts".to_owned(), 0);
    tree.rank.insert("crates/faces".to_owned(), 1);
    tree.rank.insert("crates/formats".to_owned(), 3);
    tree
}

/// A hub that is listed and cannot be read is the tool's failure, which names the hub.
///
/// Scenario: a tree holds the root hub, the map and the hub of `tools`; the system lists the hub of `tools` and refuses to read it.
///
/// Expected behavior:
/// - no tree is read: the failure is the tool's own, names `tools/AGENTS.md` with the system's reason, and says what to do;
/// - with the hub readable, the same tree is read, and holds both hubs.
#[test]
fn a_hub_that_cannot_be_read_is_the_tool_s_failure() {
    let files = vec![
        ("AGENTS.md", "The tree.\n"),
        (
            "crates/map.toml",
            include_str!("../../../../../../../crates/map.toml"),
        ),
        ("tools/AGENTS.md", "The tools.\n"),
    ];
    let refused = Stub {
        files: files.clone(),
        unreadable: vec!["tools/AGENTS.md"],
        ..Stub::default()
    };
    let readable = Stub {
        files,
        ..Stub::default()
    };

    let failed = Tree::read(&context(), &refused).map_err(|failed| failed.to_string());
    let read = Tree::read(&context(), &readable).map(|tree| tree.hubs.into_keys().collect());

    assert_eq!(
        failed,
        Err("tool `xtask` failed: The file `tools/AGENTS.md` cannot be read: Permission denied. — fix: Make `tools/AGENTS.md` readable, and run `cargo xtask verify` again.".to_owned())
    );
    assert_eq!(read, Ok(vec![String::new(), "tools".to_owned()]));
}

/// A part's own line is the first paragraph of its file's `//!` text, joined into one line.
///
/// Scenario: a file whose first paragraph is one line after a licence comment; one whose first paragraph is wrapped over two lines; one whose two doc lines are followed by a line of code and then another `//!` line; one whose `//!` text opens with an empty line; one with no `//!` line; and one whose doc text is indented.
///
/// Expected behavior:
/// - one line is read as it is, and the paragraph after it is left out;
/// - a wrapped paragraph is joined by one space;
/// - a paragraph ends at a line of code, and a `//!` line after it is not part of it;
/// - an empty first line, and no `//!` line, give no line;
/// - a doc line that is indented is read.
#[test]
fn a_part_s_own_line_is_the_first_paragraph_of_its_doc_text() {
    assert_eq!(
        first_doc_paragraph("// A licence line.\n//! Reads a thing.\n//!\n//! More.\n"),
        Some("Reads a thing.".to_owned())
    );
    assert_eq!(
        first_doc_paragraph(
            "//! The map lint: holds every crate, from\n//! what the manifests declare.\n//!\n//! More.\n"
        ),
        Some("The map lint: holds every crate, from what the manifests declare.".to_owned())
    );
    assert_eq!(
        first_doc_paragraph("//! One.\n//! Two.\nuse std::io;\n//! Not this.\n"),
        Some("One. Two.".to_owned())
    );
    assert_eq!(first_doc_paragraph("//!\n//! Late.\n"), None);
    assert_eq!(first_doc_paragraph("fn main() {}\n"), None);
    assert_eq!(
        first_doc_paragraph("    //! Indented.\n"),
        Some("Indented.".to_owned())
    );
}

/// Each place is the child of the nearest place above it, in the map's order and then by path.
///
/// Scenario: a tree with hubs at the root, `crates`, the row `faces` and its crate, the crate `formats`, `tools`, the tool and a folder inside it, `docs`, and a hub in `docs/spec`, which has no class; `crates/hosts` and `vendor/kept` owe a hub and hold none.
///
/// Expected behavior:
/// - the root's children are `crates`, `docs`, `tools` and `vendor/kept`, by path, since nothing above `vendor/kept` is a place;
/// - the children of `crates` are the rows in the map's order, `hosts` first though it holds no hub;
/// - a folder inside a crate is the crate's child, and a crate with none has none;
/// - the hub with no class is no place: `docs` has no child.
#[test]
fn each_place_is_the_child_of_the_nearest_place_above_it_in_the_map_s_order() {
    let tree = tree();

    assert_eq!(
        tree.children(""),
        ["crates", "docs", "tools", "vendor/kept"]
    );
    assert_eq!(
        tree.children("crates"),
        ["crates/hosts", "crates/faces", "crates/formats"]
    );
    assert_eq!(tree.children("crates/faces"), ["crates/faces/cli"]);
    assert_eq!(tree.children("tools"), ["tools/xtask"]);
    assert_eq!(tree.children("tools/xtask"), ["tools/xtask/src/map"]);
    assert_eq!(tree.children("crates/formats"), Vec::<String>::new());
    assert_eq!(tree.children("docs"), Vec::<String>::new());
}

/// A chain is the root and each place down to the folder, and a hub's path is its folder's.
///
/// Scenario: the chains of a folder inside the tool, of a folder that is no place, and of the root are read from the same tree.
///
/// Expected behavior:
/// - the chain of `tools/xtask/src/map` is the root, `tools`, `tools/xtask` and itself: `src`, no place, is not on it;
/// - the chain of a folder that is no place ends at the last place above it;
/// - the root's chain is the root alone;
/// - a hub's path is `AGENTS.md` under its folder, and a path is a hub's only where its file is named `AGENTS.md`.
#[test]
fn a_chain_is_the_root_and_each_place_down_to_the_folder() {
    let tree = tree();

    assert_eq!(
        tree.chain("tools/xtask/src/map"),
        ["", "tools", "tools/xtask", "tools/xtask/src/map"]
    );
    assert_eq!(tree.chain("docs/spec"), ["", "docs"]);
    assert_eq!(tree.chain(""), [""]);
    assert_eq!(hub_path(""), "AGENTS.md");
    assert_eq!(hub_path("crates/faces"), "crates/faces/AGENTS.md");
    assert_eq!(hub_folder("AGENTS.md"), Some(""));
    assert_eq!(hub_folder("crates/faces/AGENTS.md"), Some("crates/faces"));
    assert_eq!(hub_folder("crates/faces/NOT-AGENTS.md"), None);
    assert_eq!(hub_folder("crates/faces/README.md"), None);
}

/// A folder that owes a hub and that the table does not list is a map hub, and a hub that is not owed there has no class.
///
/// Scenario: `vendor/kept` owes a hub and the table lists no `vendor`; `docs/spec` holds a hub, owes none and is in no crate.
///
/// Expected behavior:
/// - `vendor/kept` is a map hub;
/// - `docs/spec` has no class;
/// - a listed folder keeps the table's class.
#[test]
fn an_owed_folder_that_the_table_does_not_list_is_a_map_hub() {
    let tree = tree();

    assert_eq!(tree.class("vendor/kept"), Some(Class::MapHub));
    assert_eq!(tree.class("docs/spec"), None);
    assert_eq!(tree.class("crates/hosts"), Some(Class::Hub));
    assert_eq!(tree.class("tools/xtask"), Some(Class::LanguageHub));
}

/// Under the row of the contexts, only a folder that the map names, a crate, a folder inside one, or a folder that owes a hub has a class.
///
/// Scenario: the map names the context `engine` and its layer `domain`. The crate `facts` lies in that layer, and a folder `src/kinds` inside the crate. A folder `notes` stands beside `engine`, and a folder `drafts` inside `engine`: the map names neither, and neither holds a crate. A folder `legacy` beside `engine` holds a crate, `old`, two folders down, so that `legacy` and `legacy/kept` each owe a hub.
///
/// Expected behavior:
/// - the row is a map hub, the context a language hub, the layer a map hub, the crate a language hub, and the folder inside it a hub;
/// - `notes` and `drafts` have no class, though the table's patterns fit them;
/// - `legacy`, which owes a hub, has the class of its place, a language hub, `legacy/kept` a map hub, and the crate in it a hub.
#[test]
fn under_the_contexts_only_a_named_folder_a_crate_or_an_owed_folder_has_a_class() {
    let mut tree = Tree {
        crates: [
            "crates/contexts/engine/domain/facts",
            "crates/contexts/legacy/kept/old",
        ]
        .map(str::to_owned)
        .to_vec(),
        ..Tree::default()
    };
    for named in [
        "crates/contexts",
        "crates/contexts/engine",
        "crates/contexts/engine/domain",
    ] {
        tree.rank.insert(named.to_owned(), 0);
    }
    for owed in ["crates/contexts/legacy", "crates/contexts/legacy/kept"] {
        tree.owed.insert(owed.to_owned());
    }
    let class = |folder: &str| tree.class(folder);

    assert_eq!(class("crates/contexts"), Some(Class::MapHub));
    assert_eq!(class("crates/contexts/engine"), Some(Class::LanguageHub));
    assert_eq!(class("crates/contexts/engine/domain"), Some(Class::MapHub));
    assert_eq!(
        class("crates/contexts/engine/domain/facts"),
        Some(Class::LanguageHub)
    );
    assert_eq!(
        class("crates/contexts/engine/domain/facts/src/kinds"),
        Some(Class::Hub)
    );
    assert_eq!(class("crates/contexts/notes"), None);
    assert_eq!(class("crates/contexts/engine/drafts"), None);
    assert_eq!(class("crates/contexts/legacy"), Some(Class::LanguageHub));
    assert_eq!(class("crates/contexts/legacy/kept"), Some(Class::MapHub));
    assert_eq!(class("crates/contexts/legacy/kept/old"), Some(Class::Hub));
}

/// A source names where its line comes from, and gives the line when it has one.
///
/// Scenario: a file with a first paragraph, a file with none, and a `says` line.
///
/// Expected behavior:
/// - the first gives its line and names its file;
/// - the second gives no line;
/// - the third gives the `says` line and names the map.
#[test]
fn a_source_names_where_its_line_comes_from() {
    let doc = |line: Option<&str>| Source::Doc {
        file: "crates/formats/src/lib.rs".to_owned(),
        line: line.map(str::to_owned),
    };

    assert_eq!(doc(Some("The language.")).line(), Some("The language."));
    assert_eq!(
        doc(Some("The language.")).named(),
        "the first `//!` paragraph of `crates/formats/src/lib.rs`"
    );
    assert_eq!(doc(None).line(), None);
    let says = Source::Says("The programs.".to_owned());
    assert_eq!(says.line(), Some("The programs."));
    assert_eq!(says.named(), "its `says` line in `crates/map.toml`");
}

/// A map of two rows, two contexts and two layers, which the map's reader takes whole.
const SMALL_MAP: &str = "rows = [\"hosts\", \"contexts\"]\ncontexts = [\"engine\", \"session\"]\nlayers = [\"application\", \"domain\"]\n\n[row.hosts]\nsays = \"The programs.\"\nholds = \"crates\"\nmay_depend_on = [\"contexts\"]\n\n[row.contexts]\nsays = \"The contexts.\"\nholds = \"contexts\"\nmay_depend_on = []\n\n[context.engine]\nsays = \"The engine.\"\nmay_depend_on = []\n\n[context.session]\nsays = \"The session's.\"\nmay_depend_on = []\n\n[layer.application]\nsays = \"What applies.\"\nmay_depend_on = [\"domain\"]\n\n[layer.domain]\nsays = \"The core.\"\nmay_depend_on = []\n";

/// The map gives its line and its place to each row, to each context of the row that holds them, and to each layer of each context, and to no folder of another row.
///
/// Scenario: a map of the rows `hosts` and `contexts`, the contexts `engine` and `session`, and the layers `application` and `domain`. The workspace holds the tool and two hosts, one of them named `session`, as a context is; no file of a crate is on disk.
///
/// Expected behavior:
/// - each row, each context under `crates/contexts`, and each layer of each context has the `says` line of its section;
/// - each has its place in its own list: the rows 0 and 1, the contexts 0 and 1, the layers 0 and 1 in each context;
/// - nothing under `crates/hosts` has a line or a place from the map: the host named `session` has its crate's source, a file with no line, and no place in a list.
#[test]
fn the_map_gives_each_row_context_and_layer_its_line_and_its_place() {
    let stub = Stub {
        files: vec![("crates/map.toml", SMALL_MAP)],
        ..Stub::default()
    };
    let context = context_with(&["crates/hosts/session", "crates/hosts/alpha"]);

    let tree = Tree::read(&context, &stub).unwrap_or_else(|failed| panic!("{failed}"));

    let says = |line: &str| Source::Says(line.to_owned());
    let unread = |home: &str| Source::Doc {
        file: format!("{home}/src/lib.rs"),
        line: None,
    };
    let sources: BTreeMap<String, Source> = [
        ("crates/contexts", says("The contexts.")),
        ("crates/contexts/engine", says("The engine.")),
        ("crates/contexts/engine/application", says("What applies.")),
        ("crates/contexts/engine/domain", says("The core.")),
        ("crates/contexts/session", says("The session's.")),
        ("crates/contexts/session/application", says("What applies.")),
        ("crates/contexts/session/domain", says("The core.")),
        ("crates/hosts", says("The programs.")),
        ("crates/hosts/alpha", unread("crates/hosts/alpha")),
        ("crates/hosts/session", unread("crates/hosts/session")),
        ("tools/xtask", unread("tools/xtask")),
    ]
    .into_iter()
    .map(|(folder, source)| (folder.to_owned(), source))
    .collect();
    let rank: BTreeMap<String, usize> = [
        ("crates/contexts", 1),
        ("crates/contexts/engine", 0),
        ("crates/contexts/engine/application", 0),
        ("crates/contexts/engine/domain", 1),
        ("crates/contexts/session", 1),
        ("crates/contexts/session/application", 0),
        ("crates/contexts/session/domain", 1),
        ("crates/hosts", 0),
    ]
    .into_iter()
    .map(|(folder, place)| (folder.to_owned(), place))
    .collect();
    assert_eq!(tree.sources, sources);
    assert_eq!(tree.rank, rank);
    assert_eq!(
        tree.children("crates/hosts"),
        ["crates/hosts/alpha", "crates/hosts/session"]
    );
}
