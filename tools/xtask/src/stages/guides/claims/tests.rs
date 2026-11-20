// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a hub's claims are read as: which item a source defines, where a
//! link and a path lead, which span names code, and which hubs the root
//! reaches.

use super::{claimed, code_name, defines, ids, joined, link, unreached};
use crate::context::Context;
use crate::stages::guides::tree::Tree;

/// An item is defined by its keyword, with or without `pub`, or as a variant.
///
/// Scenario: a source that holds a function, a constant behind `pub(crate)`, a `const fn`, a unit struct, an enum, a trait, a static, a type, a `mod`, a macro, two variants and a local binding.
///
/// Expected behavior:
/// - each of the ten items and both variants is defined;
/// - a name that only begins an item's name, a local binding, a name that an item's name only ends with, and a name the source lacks are not.
#[test]
fn an_item_is_defined_by_its_keyword_or_as_a_variant() {
    let text = "pub fn run(x: u8) {}\npub(crate) const SHARED: [u8; 0] = [];\npub const fn code(self) -> u8 { 0 }\npub struct SystemClock;\nenum Exit {\n    TimedOut,\n    Usage(String),\n}\npub trait Stage: Sync {}\nstatic LIMIT: u8 = 0;\ntype Lines = Vec<u8>;\npub mod table;\nmacro_rules! planted {}\nlet run_it = 1;\n";

    for item in [
        "run",
        "SHARED",
        "code",
        "SystemClock",
        "Exit",
        "Stage",
        "LIMIT",
        "Lines",
        "table",
        "planted",
        "TimedOut",
        "Usage",
    ] {
        assert!(defines(text, item), "{item}");
    }
    for item in ["ru", "run_it", "System", "Clock", "answer", "timed"] {
        assert!(!defines(text, item), "{item}");
    }
}

/// A path is read from the hub's folder, and never leaves the repository.
///
/// Scenario: paths with `..`, with `.`, with a folder's `/` at the end, and one that climbs above the top are each read from a hub's folder; then links with an anchor, to an anchor alone, with a scheme and to a mail address.
///
/// Expected behavior:
/// - `..` climbs one folder, `.` stays, and a folder keeps its `/`;
/// - a path that climbs above the top is none;
/// - a link is its file, without its anchor; an anchor of the page itself, a link with a scheme and a mail address are not judged.
#[test]
fn a_path_is_read_from_the_hub_s_folder_and_never_leaves_the_repository() {
    assert_eq!(joined("docs", "../crates"), Some("crates".to_owned()));
    assert_eq!(
        joined("crates/faces", "../formats/AGENTS.md"),
        Some("crates/formats/AGENTS.md".to_owned())
    );
    assert_eq!(
        joined("tools", "./xtask/src/"),
        Some("tools/xtask/src/".to_owned())
    );
    assert_eq!(joined("", "../app"), None);
    assert_eq!(joined("tools", "../.."), None);
    assert_eq!(joined("tools", ".."), Some(String::new()));
    assert_eq!(
        link("docs", "spec/output.md#words"),
        Some("docs/spec/output.md".to_owned())
    );
    assert_eq!(link("docs", "#words"), None);
    assert_eq!(link("", "https://example.com/x"), None);
    assert_eq!(link("", "mailto:the-maintainers"), None);
}

/// A code span claims a path when its first part is at the top or beside the hub, or when it starts `./` or `../`.
///
/// Scenario: a tree that holds `crates`, `crates/faces`, `crates/faces/cli` and `docs`; spans are read from the hubs of `crates/faces` and of `docs`.
///
/// Expected behavior:
/// - a span whose first part is beside the hub is tried beside the hub, then from the top;
/// - a span whose first part is at the top is tried the same two ways, and a full stop after it is not part of it;
/// - a span that starts `../` or `./` is tried from the hub alone;
/// - a span whose first part is nowhere, a command, a pattern, a code name, an absolute path, a home path, an option, a file name with no `/`, and an address claim no path.
#[test]
fn a_span_claims_a_path_when_its_first_part_is_at_the_top_or_beside_the_hub() {
    let mut tree = Tree::default();
    for entry in ["crates", "crates/faces", "crates/faces/cli", "docs"] {
        tree.entries.insert(entry.to_owned());
    }

    assert_eq!(
        claimed(&tree, "crates/faces", "cli/src/line/"),
        ["crates/faces/cli/src/line/", "cli/src/line/"]
    );
    assert_eq!(
        claimed(&tree, "crates/faces", "docs/spec/output.md."),
        ["crates/faces/docs/spec/output.md", "docs/spec/output.md"]
    );
    assert_eq!(claimed(&tree, "", "docs/spec/"), ["docs/spec/"]);
    assert_eq!(claimed(&tree, "docs", "../crates"), ["crates"]);
    assert_eq!(
        claimed(&tree, "docs", "./spec/gone.md"),
        ["docs/spec/gone.md"]
    );
    for prose in [
        "x/index.md",
        "cargo xtask verify",
        "schemas/<shape>.v1.json",
        "docs/*.md",
        "Output::line()",
        "/x/",
        "~/x/y",
        "--name=value",
        "Cargo.toml",
        "https://example.com/docs/x",
        "",
    ] {
        assert_eq!(
            claimed(&tree, "docs", prose),
            Vec::<String>::new(),
            "{prose}"
        );
    }
}

/// A code span names code when it is a path of Rust names whose first is a crate of the workspace.
///
/// Scenario: a workspace of the tool, `importa-formats` and `importa-cli`; spans name a crate by its word, by its library's name and by the tool's name, with and without `()`; others open with a name that is no crate, hold one name, or hold what is no Rust name.
///
/// Expected behavior:
/// - a span that opens with a crate gives the crate's folder and its last name;
/// - a span that opens with a `mod` of some crate, with a tool outside the workspace, a single name, and a path with a generic are not code names here.
#[test]
fn a_span_names_code_when_it_opens_with_a_crate_of_the_workspace() {
    let metadata = r#"{"packages":[
        {"name":"xtask","manifest_path":"/r/tools/xtask/Cargo.toml"},
        {"name":"importa-formats","manifest_path":"/r/crates/formats/Cargo.toml"},
        {"name":"importa-cli","manifest_path":"/r/crates/faces/cli/Cargo.toml"}],
        "workspace_root":"/r","target_directory":"/r/target","version":1}"#;
    let context = Context::from_metadata(metadata, "cargo").expect("the metadata is whole");
    let named = |span: &'static str| code_name(&context, span);

    assert_eq!(
        named("formats::Output::line()"),
        Some(("crates/formats".to_owned(), "line"))
    );
    assert_eq!(
        named("importa_formats::Output"),
        Some(("crates/formats".to_owned(), "Output"))
    );
    assert_eq!(
        named("cli::answer"),
        Some(("crates/faces/cli".to_owned(), "answer"))
    );
    assert_eq!(
        named("xtask::stage::Stage"),
        Some(("tools/xtask".to_owned(), "Stage"))
    );
    for span in [
        "stages::standard",
        "clippy::disallowed_methods",
        "formats",
        "formats::Vec<u8>",
        "formats::",
    ] {
        assert_eq!(named(span), None, "{span}");
    }
}

/// The hubs that no chain of links from the root reaches are found, and a tree with no root hub has none to reach from.
///
/// Scenario: the root links `crates`, which links `crates/faces` by a relative link and the root back; `tools` is linked by a code span alone, `docs` by a link inside fenced code, and `tools/xtask` by `tools`. Then the root hub is taken away.
///
/// Expected behavior:
/// - `docs`, `tools` and `tools/xtask` are not reached: a code span and fenced code are no link, and a hub reached only from an unreached hub is unreached;
/// - with no root hub, nothing is reported here.
#[test]
fn the_hubs_that_no_chain_of_links_from_the_root_reaches_are_found() {
    let mut tree = Tree::default();
    for (folder, text) in [
        (
            "",
            "Root.\n- [`crates/`](crates/AGENTS.md)\n- `tools/AGENTS.md`\n```\n[docs](docs/AGENTS.md)\n```\n",
        ),
        (
            "crates",
            "- [`faces/`](faces/AGENTS.md) and [up](../AGENTS.md)\n",
        ),
        ("crates/faces", "The faces.\n"),
        ("docs", "The pages.\n"),
        ("tools", "- [`xtask/`](xtask/AGENTS.md)\n"),
        ("tools/xtask", "The tool.\n"),
    ] {
        tree.hubs.insert(folder.to_owned(), text.to_owned());
    }

    assert_eq!(unreached(&tree), ["docs", "tools", "tools/xtask"]);

    tree.hubs.remove("");
    assert_eq!(unreached(&tree), Vec::<String>::new());
}

/// The lint ids that a file names are every id in its text, each once.
///
/// Scenario: a source whose lines name two ids, one of them twice, beside a word that only looks like one.
///
/// Expected behavior:
/// - the set holds the two ids, sorted.
#[test]
fn the_ids_that_a_file_names_are_every_id_in_its_text() {
    let found: Vec<String> = ids("//! | `MAP-002` | a place |\nconst ID: &str = \"GUIDE-001\";\n// MAP-002 again, and LINT-ID.\n")
        .into_iter()
        .collect();

    assert_eq!(found, ["GUIDE-001", "MAP-002"]);
}

/// A span that holds a character no path holds, or that opens as an option, an absolute path or a home path, claims no path; a mark of punctuation after a path is not part of it.
///
/// Scenario: a tree that holds `docs`, `httpd`, and two folders named `-docs` and `~docs`. A span is `docs/a`, then that with each of the nineteen characters a path never holds put in it; then `-docs/a`, `/docs/a` and `~docs/a`; then `docs/a` with each of `.`, `,`, `;` and `:` after it; then `httpd/conf`.
///
/// Expected behavior:
/// - `docs/a` claims the path `docs/a`;
/// - with any of the nineteen characters inside it it claims none, a space, a colon and each bracket among them;
/// - a span that opens with `-`, `/` or `~` claims none, though a folder of that name is there;
/// - with any of the four marks after it, it claims `docs/a`, without the mark;
/// - a folder whose name begins like an address is a folder: `httpd/conf` claims a path.
#[test]
fn a_span_with_a_character_no_path_holds_claims_no_path() {
    let mut tree = Tree::default();
    for entry in ["docs", "httpd", "-docs", "~docs"] {
        tree.entries.insert(entry.to_owned());
    }
    let none = Vec::<String>::new();

    assert_eq!(claimed(&tree, "", "docs/a"), ["docs/a"]);
    for character in [
        '<', '>', '*', '{', '}', '$', '|', '=', '?', ',', ';', '(', ')', '[', ']', '"', '\'', ':',
        ' ',
    ] {
        let span = format!("docs/a{character}b");
        assert_eq!(claimed(&tree, "", &span), none, "{span}");
    }
    for span in ["-docs/a", "/docs/a", "~docs/a"] {
        assert_eq!(claimed(&tree, "", span), none, "{span}");
    }
    for mark in ['.', ',', ';', ':'] {
        let span = format!("docs/a{mark}");
        assert_eq!(claimed(&tree, "", &span), ["docs/a"], "{span}");
    }
    assert_eq!(claimed(&tree, "", "httpd/conf"), ["httpd/conf"]);
}

/// A variant is defined where its name opens a line and a comma, a parenthesis, a space or a brace follows it.
///
/// Scenario: the body of an enum with a unit variant, a tuple variant, a variant with a value and a variant with fields; a line that only opens with a variant's name; and three lines that open with a name in small letters: a field, a name alone before a comma, and a call.
///
/// Expected behavior:
/// - each of the four variants is defined;
/// - a longer name that opens with a variant's is not, and neither is a name in small letters that opens a line, whatever follows it.
#[test]
fn a_variant_is_defined_where_its_name_opens_a_line() {
    let text = "    Clean,\n    Refused(String),\n    Signal = 9,\n    Exited{ code: i32 },\n    Cleaner\n    value: u8,\n    retries,\n    settle(outcome);\n";

    for item in ["Clean", "Refused", "Signal", "Exited"] {
        assert!(defines(text, item), "{item}");
    }
    for item in ["Clea", "Cleaner", "value", "code", "retries", "settle"] {
        assert!(!defines(text, item), "{item}");
    }
}
