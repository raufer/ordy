// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded cases of what a hub's Markdown is read as: a line that only
//! looks like a fence, a link of each form, a heading of each form, raw
//! HTML, and a hub with no header; and, on the fake tree, hubs whose lines
//! end `\r\n`.

use xtask::finding::Exit;

use super::recorded::{replayed, said};
use crate::fake::{Fake, HUBS, heads, run};

/// GUIDE-001: a line that only looks like a fence, and a fence that holds a line of the other kind, hide nothing after them.
///
/// Scenario: the same stand-in, where the hub of `cli` holds at line 5 a line that opens with three backticks and is a code span, and at lines 9 to 11 fenced code of backticks that holds a line of three tildes; it links a page that does not exist after each, at lines 7 and 13.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - each of the two links is one finding at its line: neither is read as code.
#[test]
fn guide_001_a_line_that_only_looks_like_a_fence_hides_no_link_after_it() {
    let (run, printed) = replayed(include_str!("../cases/guides/fence.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-001] crates/faces/cli/AGENTS.md:7",
            "[GUIDE-001] crates/faces/cli/AGENTS.md:13",
        ]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-001] crates/faces/cli/AGENTS.md:13"),
        "The link `gone-too.md` leads to nothing: no file or folder is at `crates/faces/cli/gone-too.md`."
    );
}

/// GUIDE-001: a link by reference, with a title, in angle brackets or after a stray backtick is read like any other, and so is a definition that no link uses.
///
/// Scenario: the same stand-in, where lines 5 to 8 of the hub of `cli` each link a page that does not exist: by a reference that line 10 defines, with a title, in angle brackets, and after a stray backtick; line 11 defines a reference that nothing uses, to a fifth such page.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at each of the four lines, and one at line 11, the definition that nothing uses; the definition that a link uses gives none of its own;
/// - each names the destination alone: what the reference defines, and neither the title nor the angle brackets.
#[test]
fn guide_001_a_link_of_any_form_is_read() {
    let (run, printed) = replayed(include_str!("../cases/guides/reference.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-001] crates/faces/cli/AGENTS.md:5",
            "[GUIDE-001] crates/faces/cli/AGENTS.md:6",
            "[GUIDE-001] crates/faces/cli/AGENTS.md:7",
            "[GUIDE-001] crates/faces/cli/AGENTS.md:8",
            "[GUIDE-001] crates/faces/cli/AGENTS.md:11",
        ]
    );
    for (line, page) in [
        (5, "gone-one.md"),
        (6, "gone-two.md"),
        (7, "gone-three.md"),
        (8, "gone-four.md"),
        (11, "gone-five.md"),
    ] {
        assert_eq!(
            said(
                &run.out,
                &format!("[GUIDE-001] crates/faces/cli/AGENTS.md:{line}")
            ),
            format!(
                "The link `{page}` leads to nothing: no file or folder is at `crates/faces/cli/{page}`."
            )
        );
    }
}

/// GUIDE-003: a first-level heading, a heading underlined with `-` and an indented heading are each judged as the heading they are.
///
/// Scenario: the same stand-in, where the hub of `formats` holds, after its one section, `# Notes` at line 7, `History` underlined with `-` at line 11, and `## Dates` indented by one space at line 16.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - the first-level heading is one finding at line 7, which names it and the five sections;
/// - the underlined heading and the indented one are second-level headings: one finding each, at lines 11 and 16, which says that it is no section of a hub.
#[test]
fn guide_003_a_heading_of_any_form_is_judged_as_the_heading_it_is() {
    let (run, printed) = replayed(include_str!("../cases/guides/headings.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-003] crates/formats/AGENTS.md:7",
            "[GUIDE-003] crates/formats/AGENTS.md:11",
            "[GUIDE-003] crates/formats/AGENTS.md:16",
        ]
    );
    let fixed = "`## Rules`, `## Map`, `## Language`, `## Commands`, `## Pointers` alone.";
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/formats/AGENTS.md:7"),
        format!(
            "`# Notes` is a first-level heading, and a hub holds none: its sections are {fixed}"
        )
    );
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/formats/AGENTS.md:11"),
        format!("`## History` is no section of a hub, which holds {fixed}")
    );
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/formats/AGENTS.md:16"),
        format!("`## Dates` is no section of a hub, which holds {fixed}")
    );
}

/// GUIDE-003: raw HTML in a hub is a finding, and so is a marker of the generated map beyond the two of the hub's one map.
///
/// Scenario: the same stand-in, where the hub of `formats` holds a block of HTML at line 9 and a link written in HTML at line 13, and the hub of the row `faces` a second pair of markers at lines 13 and 15, after its map.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - the block and the link are one finding each at their lines, which says that a hub is Markdown;
/// - each marker of the second pair is one finding at its line;
/// - the link written in HTML is not read as a link: nothing says that its page does not exist.
#[test]
fn guide_003_raw_html_and_a_marker_beyond_the_one_map_are_findings() {
    let (run, printed) = replayed(include_str!("../cases/guides/html.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-003] crates/faces/AGENTS.md:13",
            "[GUIDE-003] crates/faces/AGENTS.md:15",
            "[GUIDE-003] crates/formats/AGENTS.md:9",
            "[GUIDE-003] crates/formats/AGENTS.md:13",
        ]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/formats/AGENTS.md:9"),
        "The hub holds raw HTML, and a hub is Markdown: the only HTML it holds is `<!-- begin generated map -->` and `<!-- end generated map -->`, each flush left on a line of its own."
    );
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/faces/AGENTS.md:13"),
        "The hub holds a marker of the generated map beyond the two of its one map."
    );
}

/// GUIDE-003: a hub that opens with its first section, and no header, is a finding at its first line.
///
/// Scenario: the same stand-in, where the hub of the program lost its first line and opens with `## Rules`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at line 1, which says that the hub does not open with its header;
/// - the map of the row above, which takes the program's own line and not its hub's, gives none.
#[test]
fn guide_003_a_hub_with_no_header_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/header.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[GUIDE-003] crates/hosts/importa/AGENTS.md:1"]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/hosts/importa/AGENTS.md:1"),
        "The hub does not open with its header, the one sentence that says what the part is: its first line is blank, a heading, or no line of text."
    );
}

/// GUIDE-003: hubs whose lines end `\r\n` give nothing, as the same hubs do with `\n`.
///
/// Scenario: the fake tree, where each hub, the root's and the one of `tools` with their generated maps among them, and the tool's first doc line are written with `\r\n` at the end of every line; `verify --fast` runs outside git, where every hub is judged.
///
/// Expected behavior:
/// - the run prints nothing: no marker counts twice, and each generated line is current.
#[test]
fn guide_003_hubs_whose_lines_end_with_a_carriage_return_give_nothing() {
    let mut fake = Fake::clean();
    for (path, text) in HUBS {
        fake = fake.with_file(path, &text.replace('\n', "\r\n"));
    }

    let run = run("verify --fast", &fake);

    assert_eq!(run.out, Vec::<String>::new());
}
