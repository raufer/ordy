// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a hub's claims are read as: which item a source defines, where a
//! link and a path lead, which span names code, which word is a lint id, and
//! which hubs the root reaches.

use super::{Claim, claimed, code_name, defines, findings, joined, led, link, unreached};
use crate::context::Context;
use crate::stages::guides::Scope;
use crate::stages::guides::roster::{Guide, Kind};
use crate::stages::guides::stub::{Stub, context};
use crate::stages::guides::tree::Tree;

/// The claim of these paths.
fn paths(paths: &[&str]) -> Claim {
    Claim::Paths(paths.iter().map(|path| (*path).to_owned()).collect())
}

/// What `GUIDE-001` finds in a tree that holds the one hub `text` in
/// `folder`, and `entries` beside it.
fn found(folder: &str, text: &str, entries: &[&str]) -> Vec<String> {
    let mut tree = Tree::default();
    tree.hubs.insert(folder.to_owned(), text.to_owned());
    tree.entries = entries.iter().map(|path| (*path).to_owned()).collect();
    findings(&tree, &Scope::All, &[], &context(), &Stub::default())
        .iter()
        .map(ToString::to_string)
        .collect()
}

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

/// A path is read from the hub's folder, and a link from the top when it opens with `/`.
///
/// Scenario: paths with `..`, with `.`, with a folder's `/` at the end, and two that climb above the top are each read from a hub's folder; then links with an anchor, with a query, with a query and an anchor, to an anchor alone, to a query alone, with no destination, with a scheme, to a mail address, and one that opens with `/`.
///
/// Expected behavior:
/// - `..` climbs one folder, `.` stays, and a folder keeps its `/`;
/// - a path that climbs above the top is none, and one that climbs to the top exactly is the top;
/// - a link is its file, without its anchor and without its query; an anchor or a query of the page itself, an empty destination, a link with a scheme and a mail address are not judged;
/// - a link that opens with `/` is read from the top, whatever the hub's folder.
#[test]
fn a_path_is_read_from_the_hub_s_folder_and_a_link_from_the_top_when_it_opens_with_a_slash() {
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
        paths(&["docs/spec/output.md"])
    );
    for with_a_query in ["spec/output.md?plain=1", "spec/output.md?plain=1#L3"] {
        assert_eq!(
            link("docs", with_a_query),
            paths(&["docs/spec/output.md"]),
            "{with_a_query}"
        );
    }
    for unjudged in [
        "#words",
        "?plain=1",
        "",
        "https://example.com/x",
        "mailto:the-maintainers",
    ] {
        assert_eq!(link("docs", unjudged), Claim::Nothing, "{unjudged}");
    }
    assert_eq!(
        link("crates/faces", "/docs/spec/output.md"),
        paths(&["docs/spec/output.md"])
    );
}

/// A link or a path that climbs above the repository's top claims a place outside it, and is a finding of its own.
///
/// Scenario: the hub of `docs`, one folder below the top, links `../../etc/hosts`, names `../../nope/x.md` in a code span, links `../README.md`, which the tree holds, and names `spec/../../../x.md`, whose first part is beside the hub.
///
/// Expected behavior:
/// - the link that climbs two folders claims a place outside, and so does the span; the link that climbs one leads to the top's file;
/// - the link and the two spans are one finding each at their lines, which names what was written and says that it climbs above the top;
/// - the link to the file at the top gives nothing.
#[test]
fn a_link_or_a_path_that_climbs_above_the_top_is_a_finding_of_its_own() {
    let mut tree = Tree::default();
    for entry in ["docs", "docs/spec", "README.md"] {
        tree.entries.insert(entry.to_owned());
    }

    assert_eq!(link("docs", "../../etc/hosts"), Claim::Outside);
    assert_eq!(claimed(&tree, "docs", "../../nope/x.md"), Claim::Outside);
    assert_eq!(link("docs", "../README.md"), paths(&["README.md"]));
    let hub = "The pages.\n\n- [a](../../etc/hosts)\n- `../../nope/x.md`\n- [b](../README.md)\n- `spec/../../../x.md`\n";
    assert_eq!(
        found("docs", hub, &["docs", "docs/spec", "README.md"]),
        [
            "[GUIDE-001] docs/AGENTS.md:3: The link `../../etc/hosts` climbs above the repository's top, and a hub names nothing outside the repository. — fix: Name a file or a folder of the repository, or remove the line.",
            "[GUIDE-001] docs/AGENTS.md:4: The path `../../nope/x.md` climbs above the repository's top, and a hub names nothing outside the repository. — fix: Name a file or a folder of the repository, or remove the line.",
            "[GUIDE-001] docs/AGENTS.md:6: The path `spec/../../../x.md` climbs above the repository's top, and a hub names nothing outside the repository. — fix: Name a file or a folder of the repository, or remove the line.",
        ]
    );
}

/// A lint id resolves in the tool's table of lints, whatever splits its source, and a word of no family of the fixed list is no lint id.
///
/// Scenario: line 3 of a hub names `MAP-001` in its text and `GUIDE-003` in a code span, which the table holds; `GUIDE-999` in its text and `TEST-017` in a code span, of families of which the table holds other ids; and `PEP-484`, `SHA-512`, `ECMA-404` and `ZZZ-001`, of no family of the list. Line 5 names `CHANGE-999` and `WORD-999`, of families of the list of which the table holds no id. Line 7 names three ids that the table does not hold with their source split: by an escaped hyphen, by an entity, and by emphasis.
///
/// Expected behavior:
/// - the two ids that the table holds give nothing;
/// - the two of line 3 that it does not hold are one finding each, which names the id and the table's file;
/// - the two of line 5 are one finding each: a lint id of the list is one before any lint of its family is in the table;
/// - the three of line 7 are one finding each, each named as it renders;
/// - the four words of no family give nothing.
#[test]
fn a_lint_id_resolves_in_the_table_and_a_word_of_no_family_is_no_lint_id() {
    let hub = "The tool.\n\nHeld by MAP-001 and `GUIDE-003`, by GUIDE-999 and `TEST-017`, with PEP-484, SHA-512, ECMA-404 and ZZZ-001.\n\nHeld by CHANGE-999 and WORD-999.\n\nHeld by GUIDE\\-998, GUIDE&#45;997 and **GUIDE**-996.\n";
    let unheld = |line: u32, id: &str| {
        format!(
            "[GUIDE-001] AGENTS.md:{line}: `{id}` names no lint: the table of the lints that the tool holds, `tools/xtask/src/lints.rs`, has no such id. — fix: Name the lint that holds the rule, or remove the id and keep the rule."
        )
    };

    assert_eq!(
        found("", hub, &[]),
        [
            unheld(3, "GUIDE-999"),
            unheld(3, "TEST-017"),
            unheld(5, "CHANGE-999"),
            unheld(5, "WORD-999"),
            unheld(7, "GUIDE-998"),
            unheld(7, "GUIDE-997"),
            unheld(7, "GUIDE-996"),
        ]
    );
}

/// A link definition that no link uses is judged like a link, at its own line.
///
/// Scenario: the hub of `docs` links a folder by the reference `kept`, which it defines; it defines three more that nothing uses: one to a page that does not exist, one that climbs above the top, and one to the folder, with a query.
///
/// Expected behavior:
/// - the definition to no page is one finding at its line, 6, which names the destination and where it was sought;
/// - the definition that climbs above the top is one finding at its line, 7;
/// - the definition that a link uses, and the unused one that leads somewhere, give nothing.
#[test]
fn a_link_definition_that_no_link_uses_is_judged_like_a_link_at_its_own_line() {
    let hub = "The pages.\n\n- [a][kept]\n\n[kept]: spec/\n[gone]: nope.md\n[above]: ../../x.md\n[spare]: spec/?plain=1\n";

    assert_eq!(
        found("docs", hub, &["docs", "docs/spec"]),
        [
            "[GUIDE-001] docs/AGENTS.md:6: The link `nope.md` leads to nothing: no file or folder is at `docs/nope.md`. — fix: Point the link at the present path of what it names, or remove the line when the thing is gone.",
            "[GUIDE-001] docs/AGENTS.md:7: The link `../../x.md` climbs above the repository's top, and a hub names nothing outside the repository. — fix: Name a file or a folder of the repository, or remove the line.",
        ]
    );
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
        paths(&["crates/faces/cli/src/line/", "cli/src/line/"])
    );
    assert_eq!(
        claimed(&tree, "crates/faces", "docs/spec/output.md."),
        paths(&["crates/faces/docs/spec/output.md", "docs/spec/output.md"])
    );
    assert_eq!(claimed(&tree, "", "docs/spec/"), paths(&["docs/spec/"]));
    assert_eq!(claimed(&tree, "docs", "../crates"), paths(&["crates"]));
    assert_eq!(
        claimed(&tree, "docs", "./spec/gone.md"),
        paths(&["docs/spec/gone.md"])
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
        assert_eq!(claimed(&tree, "docs", prose), Claim::Nothing, "{prose}");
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
/// Scenario: the root links `crates`, which links `crates/faces` by a relative link and the root back; the root links `upstream` by a reference; `tools` is linked by a code span alone, `docs` by a link inside fenced code, `python` by a definition that no link uses, and `tools/xtask` by `tools`. Then the root hub is taken away.
///
/// Expected behavior:
/// - `docs`, `python`, `tools` and `tools/xtask` are not reached: a code span, fenced code and a definition that no link uses are no link, and a hub reached only from an unreached hub is unreached;
/// - `upstream` is reached: a link by reference is a link;
/// - with no root hub, nothing is reported here.
#[test]
fn the_hubs_that_no_chain_of_links_from_the_root_reaches_are_found() {
    let mut tree = Tree::default();
    for (folder, text) in [
        (
            "",
            "Root.\n\n- [`crates/`](crates/AGENTS.md)\n- `tools/AGENTS.md`\n- [the upstream tests][up]\n\n```\n[docs](docs/AGENTS.md)\n```\n\n[up]: upstream/AGENTS.md\n[spare]: python/AGENTS.md\n",
        ),
        (
            "crates",
            "- [`faces/`](faces/AGENTS.md) and [up](../AGENTS.md)\n",
        ),
        ("crates/faces", "The faces.\n"),
        ("docs", "The pages.\n"),
        ("python", "The Python member.\n"),
        ("tools", "- [`xtask/`](xtask/AGENTS.md)\n"),
        ("tools/xtask", "The tool.\n"),
        ("upstream", "The upstream tests.\n"),
    ] {
        tree.hubs.insert(folder.to_owned(), text.to_owned());
    }

    assert_eq!(unreached(&tree), ["docs", "python", "tools", "tools/xtask"]);

    tree.hubs.remove("");
    assert_eq!(unreached(&tree), Vec::<String>::new());
}

/// A span that holds a character no path holds, or that opens as an option, an absolute path or a home path, claims no path; a mark of punctuation after a path is not part of it.
///
/// Scenario: a tree that holds `docs`, `httpd`, and two folders named `-docs` and `~docs`. A span is `docs/a`, then that with each of the twenty-one characters a path never holds put in it; then `docs/a.md#L12`, `docs/.../a.md` and `docs/…/a.md`, as an example writes a place; then `docs/../docs/a`, which holds two dots and no more; then `-docs/a`, `/docs/a` and `~docs/a`; then `docs/a` with each of `.`, `,`, `;` and `:` after it; then `httpd/conf`.
///
/// Expected behavior:
/// - `docs/a` claims the path `docs/a`;
/// - with any of the twenty-one characters inside it it claims none, a space, a colon, a `#`, a `…` and each bracket among them;
/// - a place in a file after `#`, and a path with three dots or `…` for the folders left out, claim none, and a path with `..` in it is still read;
/// - a span that opens with `-`, `/` or `~` claims none, though a folder of that name is there;
/// - with any of the four marks after it, it claims `docs/a`, without the mark;
/// - a folder whose name begins like an address is a folder: `httpd/conf` claims a path.
#[test]
fn a_span_with_a_character_no_path_holds_claims_no_path() {
    let mut tree = Tree::default();
    for entry in ["docs", "httpd", "-docs", "~docs"] {
        tree.entries.insert(entry.to_owned());
    }
    let none = Claim::Nothing;

    assert_eq!(claimed(&tree, "", "docs/a"), paths(&["docs/a"]));
    for character in [
        '<', '>', '*', '{', '}', '$', '|', '=', '?', ',', ';', '(', ')', '[', ']', '"', '\'', ':',
        ' ', '#', '…',
    ] {
        let span = format!("docs/a{character}b");
        assert_eq!(claimed(&tree, "", &span), none, "{span}");
    }
    for span in ["docs/a.md#L12", "docs/.../a.md", "docs/…/a.md"] {
        assert_eq!(claimed(&tree, "", span), none, "{span}");
    }
    assert_eq!(claimed(&tree, "", "docs/../docs/a"), paths(&["docs/a"]));
    for span in ["-docs/a", "/docs/a", "~docs/a"] {
        assert_eq!(claimed(&tree, "", span), none, "{span}");
    }
    for mark in ['.', ',', ';', ':'] {
        let span = format!("docs/a{mark}");
        assert_eq!(claimed(&tree, "", &span), paths(&["docs/a"]), "{span}");
    }
    assert_eq!(claimed(&tree, "", "httpd/conf"), paths(&["httpd/conf"]));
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

/// A guide that is no hub is judged as a hub is, from its own folder, and is called a guide.
///
/// Scenario: a tree with no hub holds a page of the specification, `tools` and `crates`. A reference of a skill, four folders down, links that page and a page that is gone; names in code spans a file of `tools` that is gone, a lint id that the table does not hold, and an example of a place with `<row>` in it; links a place above the top; and shows a path that is gone inside a fenced block.
///
/// Expected behavior:
/// - the link to the page that is there, the example and the fenced block give nothing;
/// - the dead link is a finding at line 3, which names the path from the top that it leads to;
/// - the dead path is a finding at line 5, tried beside the reference and then from the top, and the lint id is one at the same line;
/// - the link above the top is a finding at line 7, which says that a guide names nothing outside the repository.
#[test]
fn a_guide_that_is_no_hub_is_judged_as_a_hub_is_and_called_a_guide() {
    let reference = Guide {
        path: ".agents/skills/x/references/a.md".to_owned(),
        kind: Kind::Reference,
        text: "# A reference\n\nSee [the page](../../../../docs/spec/output.md) and [a gone one](../../../../docs/gone.md).\n\nThe file `tools/gone.rs` holds `MAP-099`, and `crates/<row>/<name>` is a place.\n\n[Above](../../../../../x.md) the top.\n\n```text\ntools/also-gone.rs\n```\n".to_owned(),
    };
    let tree = Tree {
        entries: [
            "docs",
            "docs/spec",
            "docs/spec/output.md",
            "tools",
            "crates",
        ]
        .iter()
        .map(|path| (*path).to_owned())
        .collect(),
        ..Tree::default()
    };

    let mut lines: Vec<String> = findings(
        &tree,
        &Scope::All,
        &[reference],
        &context(),
        &Stub::default(),
    )
    .iter()
    .map(ToString::to_string)
    .collect();
    lines.sort();

    assert_eq!(
        lines,
        [
            "[GUIDE-001] .agents/skills/x/references/a.md:3: The link `../../../../docs/gone.md` leads to nothing: no file or folder is at `docs/gone.md`. — fix: Point the link at the present path of what it names, or remove the line when the thing is gone.",
            "[GUIDE-001] .agents/skills/x/references/a.md:5: The path `tools/gone.rs` names nothing: no file or folder is at `.agents/skills/x/references/tools/gone.rs` or `tools/gone.rs`. — fix: Name the present path of what it means, or remove the line when the thing is gone.",
            "[GUIDE-001] .agents/skills/x/references/a.md:5: `MAP-099` names no lint: the table of the lints that the tool holds, `tools/xtask/src/lints.rs`, has no such id. — fix: Name the lint that holds the rule, or remove the id and keep the rule.",
            "[GUIDE-001] .agents/skills/x/references/a.md:7: The link `../../../../../x.md` climbs above the repository's top, and a guide names nothing outside the repository. — fix: Name a file or a folder of the repository, or remove the line.",
        ]
    );
}

/// A link leads to one path from the top, and a link that claims no path of the repository leads to none.
///
/// Scenario: from a skill's folder, a link beside it, one with `./` and an anchor, one from the top, one with a scheme, one to an anchor of its own page, and one above the top.
///
/// Expected behavior:
/// - the first three lead to their path from the top;
/// - the last three lead to none.
#[test]
fn a_link_leads_to_one_path_from_the_top_or_to_none() {
    let folder = ".agents/skills/x";

    assert_eq!(
        led(folder, "references/a.md"),
        Some(".agents/skills/x/references/a.md".to_owned())
    );
    assert_eq!(
        led(folder, "./references/b.md#part"),
        Some(".agents/skills/x/references/b.md".to_owned())
    );
    assert_eq!(
        led(folder, "/docs/spec/output.md"),
        Some("docs/spec/output.md".to_owned())
    );
    assert_eq!(led(folder, "https://example.invalid/a.md"), None);
    assert_eq!(led(folder, "#part"), None);
    assert_eq!(led(folder, "../../../../a.md"), None);
}

/// A skill's front matter is no Markdown: what looks like a link or a path there claims nothing, and the same in the index's text does.
///
/// Scenario: a skill's index whose description holds a path in backticks and a link, to a file and a page that are not there, and whose text below the front matter holds the same two.
///
/// Expected behavior:
/// - the two of the text are findings, at line 6: the link, and the path;
/// - the two of the description, at line 3, give none.
#[test]
fn a_skill_s_front_matter_is_no_markdown_and_claims_nothing() {
    let index = Guide {
        path: ".agents/skills/x/SKILL.md".to_owned(),
        kind: Kind::Index,
        text: "---\nname: x\ndescription: \"See `tools/gone.rs` and [a page](gone.md). Use when y.\"\n---\n\nSee `tools/gone.rs` and [a page](gone.md).\n".to_owned(),
    };
    let tree = Tree {
        entries: ["tools"].iter().map(|path| (*path).to_owned()).collect(),
        ..Tree::default()
    };

    let heads: Vec<String> = findings(&tree, &Scope::All, &[index], &context(), &Stub::default())
        .iter()
        .map(|finding| format!("{}:{} {}", finding.path, finding.line, finding.message))
        .collect();

    assert_eq!(
        heads,
        [
            ".agents/skills/x/SKILL.md:6 The link `gone.md` leads to nothing: no file or folder is at `.agents/skills/x/gone.md`.",
            ".agents/skills/x/SKILL.md:6 The path `tools/gone.rs` names nothing: no file or folder is at `.agents/skills/x/tools/gone.rs` or `tools/gone.rs`.",
        ]
    );
}
