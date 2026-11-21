// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded cases of the lints on the hubs, each replayed on the fake
//! machine: the run must print what the real one printed.

use xtask::finding::Exit;

pub(super) use super::case::{replayed, said};
use crate::fake::heads;

/// A stand-in whose hubs stand in their form, one of them edited by hand inside its allowance, gives nothing.
///
/// Scenario: a stand-in workspace of the program, its face and the published language, each owed hub as `cargo xtask gen` wrote it; the hub of `cli` gained a rule by hand, which names a lint id, a link, two paths and a code name of the tool, and two examples of a place: a path with `#L1` after it, and a path with `...` for the folders left out; and a second rule, which links the map with a query after its path, beside a definition that no link uses, which leads to the map too.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding: each of the five names resolves, neither example is taken for a path, the query is no part of the link's path, and the definition leads somewhere.
#[test]
fn a_stand_in_whose_hubs_stand_in_their_form_gives_nothing() {
    let (run, printed) = replayed(include_str!("../cases/guides/control.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), Vec::<String>::new());
}

/// GUIDE-003: a crate that owes a hub and has none is a finding, and so is the map above it, which linked the hub.
///
/// Scenario: the same stand-in, with the hub of the crate `cli` removed.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at the missing hub's first line, which names the crate;
/// - two at line 6 of the hub of `faces`, the one line of its map: the line is not the one that `gen` writes for a crate with no hub, and its link leads to nothing.
#[test]
fn guide_003_a_crate_that_owes_a_hub_and_has_none_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/no-hub.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-001] crates/faces/AGENTS.md:6",
            "[GUIDE-003] crates/faces/AGENTS.md:6",
            "[GUIDE-003] crates/faces/cli/AGENTS.md:1",
        ]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/faces/cli/AGENTS.md:1"),
        "The crate `crates/faces/cli` has no hub, and every crate has one."
    );
}

/// GUIDE-003: a hub where none is owed, and where no rule admits one, is a finding.
///
/// Scenario: the same stand-in, with a hub in `crates/shared`, which is no crate, no row of the table and no folder between a crate and the top; the hub of `crates` links it, so that a link reaches it.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at that hub's first line, and nothing else.
#[test]
fn guide_003_a_hub_where_none_is_owed_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/unowed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), ["[GUIDE-003] crates/shared/AGENTS.md:1"]);
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/shared/AGENTS.md:1"),
        "No hub is owed here, and none may stand here: the folder is no crate and lies in none, is no folder between a crate and the repository's top, and is no member."
    );
}

/// GUIDE-002: a hub over the lines of its class is a finding at the first line past them.
///
/// Scenario: the same stand-in, with the program's hub, a hub of 60 lines at most, given 61 lines that hold few tokens.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at line 61, which names the 61 lines and the 60 of a hub.
#[test]
fn guide_002_a_hub_over_its_lines_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/over-lines.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[GUIDE-002] crates/hosts/importa/AGENTS.md:61"]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-002] crates/hosts/importa/AGENTS.md:61"),
        "The hub holds 61 lines, and a hub holds 60 at most."
    );
}

/// GUIDE-002: a hub over the tokens of its class is a finding.
///
/// Scenario: the same stand-in, with the program's hub, a hub of 600 tokens at most, given 2,432 characters on nine lines: 608 tokens.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at line 1, which names the 608 tokens and the 600 of a hub; outside git no hub counts as grown.
#[test]
fn guide_002_a_hub_over_its_tokens_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/over-tokens.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[GUIDE-002] crates/hosts/importa/AGENTS.md:1"]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-002] crates/hosts/importa/AGENTS.md:1"),
        "The hub holds 608 tokens, four characters each, and a hub holds 600 at most."
    );
}

/// GUIDE-002: a chain whose allowances pass 7,800 tokens is a finding at its last hub.
///
/// Scenario: a stand-in that also holds `facts`, a crate with words of its own in the engine's domain, and a hub in `notes`, a folder inside it: the chain is the root, `crates`, `contexts`, the context, the layer, the crate and the folder.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at the hub of `notes`, which adds the seven allowances up to 7,900;
/// - the hub of `facts`, whose chain adds up to 7,300, gives none.
#[test]
fn guide_002_a_chain_whose_allowances_pass_7_800_tokens_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/chain.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    let hub = "[GUIDE-002] crates/contexts/engine/domain/facts/notes/AGENTS.md:1";
    assert_eq!(heads(&run.out), [hub]);
    assert_eq!(
        said(&run.out, hub),
        "The allowances of the hubs read on the way to this hub add up to 7,900 tokens (`AGENTS.md` 1,200, `crates/AGENTS.md` 800, `crates/contexts/AGENTS.md` 250, `crates/contexts/engine/AGENTS.md` 2,400, `crates/contexts/engine/domain/AGENTS.md` 250, `crates/contexts/engine/domain/facts/AGENTS.md` 2,400, `crates/contexts/engine/domain/facts/notes/AGENTS.md` 600), over the 7,800 that a chain holds."
    );
}

/// GUIDE-002: the hubs of a chain that hold more than 32 KiB of real bytes are a finding at its last hub.
///
/// Scenario: the same stand-in, where the hub of the row `faces` and the hub of `cli` each gained one rule written in a character of three bytes, 9,000 and 2,200 of it. Each hub is inside its lines and its tokens: 2,303 of 2,400 and 559 of 600.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at the hub of `cli`, the last of the four hubs read on the way to it, which names their 34,395 bytes and the 32,768;
/// - the chain that ends at the row's hub, which holds fewer bytes, gives none, and no hub is over its tokens.
#[test]
fn guide_002_a_chain_whose_hubs_pass_32_kib_of_real_bytes_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/bytes.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[GUIDE-002] crates/faces/cli/AGENTS.md:1"]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-002] crates/faces/cli/AGENTS.md:1"),
        "The hubs read on the way to this hub hold 34,395 bytes together, over the 32,768 at which a reader stops adding hubs."
    );
}

/// GUIDE-002: a hub that the change grew ends at least 2% under its allowance.
///
/// Scenario: the stand-in in a git repository whose one commit is the base; after it, the hub of the row `hosts`, a hub of 600 tokens, grew from 45 tokens to 593, with nothing committed. The case holds what git printed, the hub's text at the base among it.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at line 1: 593 tokens are inside the 600 of a hub, and past the 588 that a hub grown by the change keeps to.
#[test]
fn guide_002_a_hub_that_the_change_grew_ends_two_percent_under_its_allowance() {
    let (run, printed) = replayed(include_str!("../cases/guides/grown.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), ["[GUIDE-002] crates/hosts/AGENTS.md:1"]);
    assert_eq!(
        said(&run.out, "[GUIDE-002] crates/hosts/AGENTS.md:1"),
        "The change grew the hub to 593 tokens, four characters each, and a hub that a change grows ends 2% under its allowance of 600: 588 at most."
    );
}

/// GUIDE-003: a section out of the fixed order is a finding.
///
/// Scenario: the same stand-in, with `## Rules` put after `## Language` in the hub of `formats`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at `## Rules`, line 7: the section before it stays, and it is the one out of order.
#[test]
fn guide_003_a_section_out_of_order_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/order.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), ["[GUIDE-003] crates/formats/AGENTS.md:7"]);
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/formats/AGENTS.md:7"),
        "`## Rules` is out of order: a hub's sections run `## Rules`, `## Map`, `## Language`, `## Commands`, `## Pointers`."
    );
}

/// GUIDE-003: a section that is none of the fixed ones is a finding.
///
/// Scenario: the same stand-in, with `## Notes` at the end of the hub of `formats`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at `## Notes`, line 7, which names the five sections.
#[test]
fn guide_003_a_section_that_is_none_of_the_fixed_ones_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/section.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), ["[GUIDE-003] crates/formats/AGENTS.md:7"]);
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/formats/AGENTS.md:7"),
        "`## Notes` is no section of a hub, which holds `## Rules`, `## Map`, `## Language`, `## Commands`, `## Pointers` alone."
    );
}

/// GUIDE-003: `## Language` missing where the class requires it is a finding, and so is one where the class does not carry it.
///
/// Scenario: the same stand-in, where the hub of `formats`, a language hub, lost `## Language`, and the hub of the program, a hub, gained one at line 3.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at line 1 of the hub of `formats`, which names its class;
/// - one at line 3 of the program's hub, which names its class.
#[test]
fn guide_003_language_missing_where_the_class_requires_it_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/language.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-003] crates/formats/AGENTS.md:1",
            "[GUIDE-003] crates/hosts/importa/AGENTS.md:3",
        ]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/formats/AGENTS.md:1"),
        "The hub is a language hub and has no `## Language`."
    );
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/hosts/importa/AGENTS.md:3"),
        "The hub is a hub and carries `## Language`, which only the workspace hub and a language hub carry."
    );
}

/// GUIDE-003: a first line that is not the part's own line is a finding.
///
/// Scenario: the same stand-in, with the first line of the hub of the row `hosts` written again by hand; the map gives the row its line.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at line 1, which names the map as the source and gives the row's line;
/// - the map of `crates`, which takes the row's own line and not its hub's, gives none.
#[test]
fn guide_003_a_stale_first_line_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/stale-line.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), ["[GUIDE-003] crates/hosts/AGENTS.md:1"]);
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/hosts/AGENTS.md:1"),
        "The hub's first line is not its part's own line, its `says` line in `crates/map.toml`, which reads: The programs: each composes, and holds no logic."
    );
}

/// GUIDE-003: a generated map that is not what the folder holds is a finding.
///
/// Scenario: the same stand-in, with one of the three lines of the map of `crates` written again by hand.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at line 7, the line written by hand, which counts three lines on each side.
#[test]
fn guide_003_a_stale_map_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/stale-map.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), ["[GUIDE-003] crates/AGENTS.md:7"]);
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/AGENTS.md:7"),
        "The generated map differs from this line on from what the parts under the folder give: `cargo xtask gen` writes 3 line(s) between the markers, and the hub holds 3."
    );
}

/// GUIDE-001: a link that leads to nothing is a finding.
///
/// Scenario: the same stand-in, where line 5 of the hub of `cli` links `gone.md`, which is not beside it.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at line 5, which names the link and the path it was resolved to.
#[test]
fn guide_001_a_dead_link_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/link.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[GUIDE-001] crates/faces/cli/AGENTS.md:5"]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-001] crates/faces/cli/AGENTS.md:5"),
        "The link `gone.md` leads to nothing: no file or folder is at `crates/faces/cli/gone.md`."
    );
}

/// GUIDE-001: a path that does not exist is a finding.
///
/// Scenario: the same stand-in, where line 5 of the hub of `cli` names `src/gone.rs` in a code span; `src` is beside the hub, and no such file is.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at line 5, which names the path and both places it was sought: beside the hub, then from the top.
#[test]
fn guide_001_a_path_that_does_not_exist_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/path.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[GUIDE-001] crates/faces/cli/AGENTS.md:5"]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-001] crates/faces/cli/AGENTS.md:5"),
        "The path `src/gone.rs` names nothing: no file or folder is at `crates/faces/cli/src/gone.rs` or `src/gone.rs`."
    );
}

/// GUIDE-001: a lint id that the tool's table of lints does not hold is a finding, however its source is split and whether or not the table holds an id of its family; a word of no family of the fixed list is no lint id.
///
/// Scenario: the same stand-in, where the hub of `cli` names at line 5 `MAP-099`, an id of the map's family that the table does not hold, and `PEP-484`, whose family is none of the list; at line 6 `GUIDE-998`, with its hyphen escaped; and at line 7 `CHANGE-999`, an id of the changelog's family that the table does not hold, and `ZZZ-001`, of no family.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at each of the three lines, which names the id as it renders and the table's file;
/// - `PEP-484` and `ZZZ-001` give nothing.
#[test]
fn guide_001_a_lint_id_that_the_table_does_not_hold_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/lint.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-001] crates/faces/cli/AGENTS.md:5",
            "[GUIDE-001] crates/faces/cli/AGENTS.md:6",
            "[GUIDE-001] crates/faces/cli/AGENTS.md:7",
        ]
    );
    for (line, id) in [(5, "MAP-099"), (6, "GUIDE-998"), (7, "CHANGE-999")] {
        assert_eq!(
            said(
                &run.out,
                &format!("[GUIDE-001] crates/faces/cli/AGENTS.md:{line}")
            ),
            format!(
                "`{id}` names no lint: the table of the lints that the tool holds, `tools/xtask/src/lints.rs`, has no such id."
            )
        );
    }
}

/// GUIDE-001: a code name that no source of its crate defines is a finding.
///
/// Scenario: the same stand-in, where line 5 of the hub of `cli` names `formats::gone`; `formats` is a crate of the workspace, and none of its sources defines `gone`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at line 5, which names the code name, the crate's sources and the item.
#[test]
fn guide_001_a_code_name_that_nothing_defines_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/code.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[GUIDE-001] crates/faces/cli/AGENTS.md:5"]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-001] crates/faces/cli/AGENTS.md:5"),
        "The code name `formats::gone` names nothing: no source of `crates/formats/src/` defines `gone`."
    );
}

/// GUIDE-001: a hub that no chain of links from the root reaches is a finding.
///
/// Scenario: the same stand-in, where the hub of the row `hosts` lost its map, the one link to the program's hub.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one `GUIDE-001` finding at the program's hub, which no link reaches;
/// - one `GUIDE-003` finding at the row's hub, which holds a part and no generated map.
#[test]
fn guide_001_a_hub_that_no_link_reaches_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/unreached.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-003] crates/hosts/AGENTS.md:1",
            "[GUIDE-001] crates/hosts/importa/AGENTS.md:1",
        ]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-001] crates/hosts/importa/AGENTS.md:1"),
        "No chain of links from the root hub reaches this hub, so an agent reading down from the root never meets it."
    );
    assert_eq!(
        said(&run.out, "[GUIDE-003] crates/hosts/AGENTS.md:1"),
        "The hub has no generated map, and its folder holds 1 part(s) that the map lists."
    );
}

/// GUIDE-001: a link and a path that climb above the repository's top are each a finding of their own.
///
/// Scenario: the same stand-in, where the hub of `cli`, three folders below the top, links a page four folders up at line 5, and names a path four folders up at line 6.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at each line, which names what was written and says that it climbs above the top.
#[test]
fn guide_001_a_link_or_a_path_that_climbs_above_the_top_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/outside.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-001] crates/faces/cli/AGENTS.md:5",
            "[GUIDE-001] crates/faces/cli/AGENTS.md:6",
        ]
    );
    assert_eq!(
        said(&run.out, "[GUIDE-001] crates/faces/cli/AGENTS.md:5"),
        "The link `../../../../outside.md` climbs above the repository's top, and a hub names nothing outside the repository."
    );
    assert_eq!(
        said(&run.out, "[GUIDE-001] crates/faces/cli/AGENTS.md:6"),
        "The path `../../../../outside/x.md` climbs above the repository's top, and a hub names nothing outside the repository."
    );
}
