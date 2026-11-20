// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the stage `guides` reads of the tree, on the fake machine: the
//! folders its walk never enters, where a part's own line comes from, where
//! a link and a path may lead, and which files hold a lint.

use std::path::Path;

use xtask::stages::guides::markdown;

use crate::fake::{Fake, exits, heads, metadata, run};

const BEGIN: &str = "<!-- begin generated map -->";
const END: &str = "<!-- end generated map -->";

/// The hub of `tools` in the fake tree, with `pointers` under `## Pointers`.
fn tools_hub(pointers: &str) -> String {
    format!(
        "The tools.\n\n## Map\n\n{BEGIN}\n- [`xtask/`](xtask/AGENTS.md): the tool.\n{END}\n\n## Pointers\n\n{pointers}"
    )
}

/// The lines of a run of `verify --fast` on `fake` that are about `path`.
fn about(fake: &Fake, path: &str) -> Vec<String> {
    let head = format!("] {path}:");
    run("verify --fast", fake)
        .out
        .into_iter()
        .filter(|line| line.contains(&head))
        .collect()
}

/// The walk leaves out the build output, and each folder it never enters.
///
/// Scenario: a hub stands in the target directory, in a folder named `target` below the top, in `node_modules`, in a `__pycache__`, and in a folder whose name starts with `.`; one more stands in `kept`, a folder like any other where no hub is owed.
///
/// Expected behavior:
/// - the hub in `kept` is the one finding: no hub is owed there;
/// - none of the five others is read.
#[test]
fn the_walk_leaves_out_the_build_output_and_the_folders_it_never_enters() {
    let mut fake = Fake::clean();
    for folder in [
        "target",
        "crates/target",
        "node_modules",
        "tools/__pycache__",
        ".hidden",
        "kept",
    ] {
        fake = fake.with_file(&format!("/r/{folder}/AGENTS.md"), "A hub.\n");
    }

    let run = run("verify --fast", &fake);

    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-001] kept/AGENTS.md:1",
            "[GUIDE-003] kept/AGENTS.md:1"
        ]
    );
}

/// The build output is left out wherever cargo puts it.
///
/// Scenario: cargo says that the target directory is `out`, a folder at the top; a hub stands in it, and one in a folder below it. Then cargo says `target`, as usual, and the same two hubs stand in `out`.
///
/// Expected behavior:
/// - where `out` is the build output, neither hub is read, and the run finds nothing;
/// - where it is a folder like any other, each of the two hubs is found: no hub is owed there, and no link reaches it.
#[test]
fn the_build_output_is_left_out_wherever_cargo_puts_it() {
    let with_hubs = || {
        Fake::clean()
            .with_file("/r/out/AGENTS.md", "A hub.\n")
            .with_file("/r/out/doc/AGENTS.md", "A hub.\n")
    };
    let elsewhere = metadata("0.13.6").replace(
        r#""target_directory":"/r/target""#,
        r#""target_directory":"/r/out""#,
    );
    let built_there = with_hubs().answering("cargo metadata", exits(0, &elsewhere));

    let left_out = run("verify --fast", &built_there);
    let read = run("verify --fast", &with_hubs());

    assert_eq!(left_out.out, Vec::<String>::new());
    assert_eq!(
        heads(&read.out),
        [
            "[GUIDE-001] out/AGENTS.md:1",
            "[GUIDE-003] out/AGENTS.md:1",
            "[GUIDE-001] out/doc/AGENTS.md:1",
            "[GUIDE-003] out/doc/AGENTS.md:1",
        ]
    );
}

/// A link may lead to a file or a folder that the walk does not enter, and to the top.
///
/// Scenario: the hub of `tools` links a file of `.cargo`, a folder of `.github`, the top of the repository, and a file of `.cargo` that does not exist. The fake holds the first file, and one file in the folder.
///
/// Expected behavior:
/// - the three links that lead somewhere give nothing: a file that can be read, a folder that lists an entry, and the top;
/// - the fourth is one finding at its line, which names where it was sought.
#[test]
fn a_link_may_lead_to_a_file_or_a_folder_that_the_walk_does_not_enter() {
    let hub = tools_hub(
        "- [the configuration](../.cargo/config.toml)\n- [the workflows](../.github/workflows/)\n- [the top](../)\n- [gone](../.cargo/gone.toml)\n",
    );
    let fake = Fake::clean()
        .with_file("/r/tools/AGENTS.md", &hub)
        .with_file("/r/.cargo/config.toml", "[alias]\n")
        .with_file("/r/.github/workflows/ci.yml", "name: ci\n");

    let run = run("verify --fast", &fake);

    assert_eq!(
        run.out,
        [
            "[GUIDE-001] tools/AGENTS.md:14: The link `../.cargo/gone.toml` leads to nothing: no file or folder is at `.cargo/gone.toml`. — fix: Point the link at the present path of what it names, or remove the line when the thing is gone."
        ]
    );
}

/// A crate's own line comes from `src/lib.rs`, or else from `src/main.rs`, and a crate with neither, or with no doc text, gives its hub no line.
///
/// Scenario: the tool's hub opens with "The tool.". The tool's `src/lib.rs` gives that line; then it is gone and `src/main.rs` gives it; then both give a line, and only `src/main.rs` gives the hub's; then neither file is there; then `src/lib.rs` holds no doc text; last, a file `tools/xtask.rs` with a doc line of its own stands beside the crate's folder.
///
/// Expected behavior:
/// - from `src/lib.rs`, and from `src/main.rs` alone, the hub's line is current: nothing; and where `src/main.rs` alone says another sentence, the hub's first line is a finding that names that file;
/// - with both, `src/lib.rs` is read: the hub's first line is a finding that names it;
/// - with neither, and with no doc text, nothing: the hub's first line is then written by hand, and the map above takes it from the hub;
/// - a file beside the crate's folder that bears its name gives it no line: that is where a folder inside a crate takes its own.
#[test]
fn a_crate_s_own_line_comes_from_its_library_or_else_its_program() {
    let library = "/r/tools/xtask/src/lib.rs";
    let program = "/r/tools/xtask/src/main.rs";
    let without = || {
        let mut fake = Fake::clean();
        fake.files.retain(|(path, _)| path != Path::new(library));
        fake
    };
    let none = Vec::<String>::new();

    assert_eq!(run("verify --fast", &Fake::clean()).out, none);
    let from_program = without().with_file(program, "//! The tool.\n");
    assert_eq!(run("verify --fast", &from_program).out, none);
    let another = without().with_file(program, "//! The program.\n");
    assert_eq!(
        about(&another, "tools/xtask/AGENTS.md"),
        [
            "[GUIDE-003] tools/xtask/AGENTS.md:1: The hub's first line is not its part's own line, the first `//!` paragraph of `tools/xtask/src/main.rs`, which reads: The program. — fix: Run `cargo xtask gen`, and commit what it writes."
        ]
    );
    let both = Fake::clean()
        .with_file(library, "//! The library.\n")
        .with_file(program, "//! The tool.\n");
    assert_eq!(
        about(&both, "tools/xtask/AGENTS.md"),
        [
            "[GUIDE-003] tools/xtask/AGENTS.md:1: The hub's first line is not its part's own line, the first `//!` paragraph of `tools/xtask/src/lib.rs`, which reads: The library. — fix: Run `cargo xtask gen`, and commit what it writes."
        ]
    );
    assert_eq!(run("verify --fast", &without()).out, none);
    let undocumented = Fake::clean().with_file(library, "pub mod stage;\n");
    assert_eq!(run("verify --fast", &undocumented).out, none);
    let beside = Fake::clean().with_file("/r/tools/xtask.rs", "//! Something else.\n");
    assert_eq!(run("verify --fast", &beside).out, none);
}

/// The own line of a folder inside a crate comes from its `mod.rs`, or else from the file beside it of its name; with neither, its hub's first line is written by hand.
///
/// Scenario: a hub stands in `src/map`, a folder of the tool, and opens with "Another line."; the tool's hub lists it. The folder's `mod.rs` says "The map lint."; then `mod.rs` is gone and `src/map.rs` says it; then both are there, and `src/map.rs` says something else; then neither is.
///
/// Expected behavior:
/// - with `mod.rs`: one finding at the hub's first line, which names `mod.rs` and gives its sentence;
/// - with `src/map.rs` alone: the same, naming that file;
/// - with both: `mod.rs` is the one read;
/// - with neither: nothing, since the line is written by hand.
#[test]
fn the_own_line_of_a_folder_inside_a_crate_comes_from_its_mod_file() {
    let hub = "tools/xtask/src/map/AGENTS.md";
    let inside = |files: &[(&str, &str)]| {
        let listed = if files.is_empty() {
            "another line."
        } else {
            "the map lint."
        };
        let tool = format!(
            "The tool.\n\n## Map\n\n{BEGIN}\n- [`src/map/`](src/map/AGENTS.md): {listed}\n{END}\n\n## Language\n\nOwns: no word.\n"
        );
        let mut fake = Fake::clean()
            .with_file("/r/tools/xtask/AGENTS.md", &tool)
            .with_file(&format!("/r/{hub}"), "Another line.\n");
        for (path, text) in files {
            fake = fake.with_file(&format!("/r/tools/xtask/src/{path}"), text);
        }
        run("verify --fast", &fake).out
    };
    let stale = |file: &str| {
        vec![format!(
            "[GUIDE-003] {hub}:1: The hub's first line is not its part's own line, the first `//!` paragraph of `tools/xtask/src/{file}`, which reads: The map lint. — fix: Run `cargo xtask gen`, and commit what it writes."
        )]
    };

    assert_eq!(
        inside(&[("map/mod.rs", "//! The map lint.\n")]),
        stale("map/mod.rs")
    );
    assert_eq!(
        inside(&[("map.rs", "//! The map lint.\n")]),
        stale("map.rs")
    );
    assert_eq!(
        inside(&[
            ("map/mod.rs", "//! The map lint.\n"),
            ("map.rs", "//! Something else.\n")
        ]),
        stale("map/mod.rs")
    );
    assert_eq!(inside(&[]), Vec::<String>::new());
}

/// A code name resolves in the Rust sources of its crate, and nowhere else.
///
/// Scenario: line 11 of the hub of `tools` names `xtask::held`. A Rust file under the tool's `src/` defines a function `held`; then a page under `src/` holds the same line, and no Rust file; then a test of the tool does.
///
/// Expected behavior:
/// - defined in a Rust source of the crate, the name resolves;
/// - held by a page under `src/`, or by a file outside `src/`, it is one finding at line 11, which names the crate's sources and the item.
#[test]
fn a_code_name_resolves_in_the_rust_sources_of_its_crate_and_nowhere_else() {
    let hub = tools_hub("- `xtask::held`\n");
    let holding = |path: &str| {
        let fake = Fake::clean()
            .with_file("/r/tools/AGENTS.md", &hub)
            .with_file(path, "pub fn held() {}\n");
        run("verify --fast", &fake).out
    };
    let unresolved = [
        "[GUIDE-001] tools/AGENTS.md:11: The code name `xtask::held` names nothing: no source of `tools/xtask/src/` defines `held`. — fix: Name the item as the code spells it, or remove the line when the thing is gone.",
    ];

    assert_eq!(holding("/r/tools/xtask/src/held.rs"), Vec::<String>::new());
    assert_eq!(holding("/r/tools/xtask/src/held.md"), unresolved);
    assert_eq!(holding("/r/tools/xtask/tests/held.rs"), unresolved);
}

/// A lint id resolves when a source of the tool, `clippy.toml` or the root `Cargo.toml` names it, and nowhere else.
///
/// Scenario: line 11 of the hub of `tools` names four ids of the map's family. A source of the tool names the first, `clippy.toml` the second, the root `Cargo.toml` the third, and a test of the tool and a page the fourth.
///
/// Expected behavior:
/// - the first three resolve;
/// - the fourth is one finding at line 11: a test of the tool and a page hold no lint.
#[test]
fn a_lint_id_resolves_where_a_lint_is_held_and_nowhere_else() {
    let hub = tools_hub("- MAP-091, MAP-092, MAP-093 and MAP-094.\n");
    let fake = Fake::clean()
        .with_file("/r/tools/AGENTS.md", &hub)
        .with_file(
            "/r/tools/xtask/src/held.rs",
            "const ID: &str = \"MAP-091\";\n",
        )
        .with_file("/r/clippy.toml", "# MAP-092: a threshold.\n")
        .with_file(
            "/r/Cargo.toml",
            "[workspace]\nmembers = [\"tools/xtask\"]\n# MAP-093: a lint of the table.\n",
        )
        .with_file("/r/tools/xtask/tests/held.rs", "// MAP-094\n")
        .with_file("/r/README.md", "MAP-094\n");

    let found = about(&fake, "tools/AGENTS.md");

    assert_eq!(
        found,
        [
            "[GUIDE-001] tools/AGENTS.md:11: `MAP-094` names no lint: no source of `tools/xtask/src/`, no `clippy.toml` and no root `Cargo.toml` holds it. — fix: Name the lint that holds the rule, or remove the id and keep the rule."
        ]
    );
}

/// A lint id may hold digits after its first capital, and never opens with one.
///
/// Scenario: a line names `B2B-123`, `A1-001`, `1A-001` and `2-001`.
///
/// Expected behavior:
/// - the first two are ids;
/// - the two that open with a digit are not.
#[test]
fn a_lint_id_may_hold_digits_after_its_first_capital() {
    assert_eq!(
        markdown::ids_in("B2B-123, A1-001, 1A-001 and 2-001"),
        ["B2B-123", "A1-001"]
    );
}
