// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded cases of the lints on every guide, each replayed on the
//! fake machine: a stand-in workspace that holds a skill, a pattern and a
//! rule card beside its hubs, with its plants, and one control. And, on the
//! fake tree, which guides a change wakes the stage for.

use xtask::finding::Exit;

use super::recorded::{replayed, said};
use crate::fake::{Fake, heads, run};

/// A stand-in whose guides are each in their form, and name only what is there, gives nothing.
///
/// Scenario: a stand-in workspace of the program, its face and the published language, with a skill of one index and one reference, a pattern and a rule card. The index has its front matter and links its reference, the pattern and the card; it names a to-do mark, a run of every test and a date in code spans, a version, a count and a year alone in its prose, and a date and a promise in a fenced block. The reference names the map, a lint id of the table and two examples of a place; the pattern names a trait of the tool. The hubs of `formats` and of the tool each own one word, the tool's naming a type that its source defines, and the hub of `cli` forbids two runs of a whole tier in the code spans of a rule.
///
/// Expected behavior:
/// - the run prints nothing and exits clean, as the real run did.
#[test]
fn a_stand_in_whose_guides_are_in_their_form_and_true_gives_nothing() {
    let (heads, _) = replayed(include_str!("../cases/guides/every-control.txt"));

    assert_eq!(heads, Vec::<String>::new());
}

/// GUIDE-004, and what GUIDE-001 and GUIDE-002 hold of a skill and a card: each fault of the guides that are no hub is a finding.
///
/// Scenario: the same stand-in, where the skill's index names another skill than its folder, gives no cue, holds a third key, and links a reference that is not there; one reference names a path and a lint id that are not there, and another is linked by no index; a second skill's folder holds a script and no index; and of three rule cards one holds 31 lines, and the three hold 4,062 characters together.
///
/// Expected behavior:
/// - ten findings, in the order of their places: the skill with no index; the index's three faults of front matter at its line 1, and its dead link at line 9; the reference's dead path and unknown lint id at its line 3; the reference that no index links; the cards' 1,016 tokens at the largest card; and the card's 31st line;
/// - each says what its rule says: the name and the folder, the missing cue, the third key, the 1,016 tokens over 1,000 with the largest card's 600, and the 31 lines over 30.
#[test]
fn guide_004_each_fault_of_a_skill_and_of_a_card_is_a_finding() {
    let (heads, lines) = replayed(include_str!("../cases/guides/skills.txt"));

    let index = ".agents/skills/placing/SKILL.md";
    assert_eq!(
        heads,
        [
            "[GUIDE-004] .agents/skills/empty/SKILL.md:1".to_owned(),
            format!("[GUIDE-004] {index}:1"),
            format!("[GUIDE-004] {index}:1"),
            format!("[GUIDE-004] {index}:1"),
            format!("[GUIDE-001] {index}:9"),
            "[GUIDE-001] .agents/skills/placing/references/rows.md:3".to_owned(),
            "[GUIDE-001] .agents/skills/placing/references/rows.md:3".to_owned(),
            "[GUIDE-004] .agents/skills/placing/references/unlinked.md:1".to_owned(),
            "[GUIDE-002] .claude/rules/a.md:1".to_owned(),
            "[GUIDE-004] .claude/rules/long.md:31".to_owned(),
        ]
    );
    let told: Vec<&str> = lines
        .iter()
        .filter_map(|line| line.split_once(": ").map(|(_, rest)| rest))
        .filter_map(|rest| rest.split(" — fix: ").next())
        .collect();
    assert_eq!(
        told,
        [
            "The skill `empty` has no index: its folder holds no `SKILL.md`, which is the file that a harness lists a skill by.",
            "The description holds no `Use when`, the cue that says when to open the skill.",
            "The front matter holds the key `globs`, and a skill's front matter holds `name` and `description` alone.",
            "The front matter names the skill `place`, and its folder is `placing`.",
            "The link `references/layers.md` leads to nothing: no file or folder is at `.agents/skills/placing/references/layers.md`.",
            "The path `tools/gone.rs` names nothing: no file or folder is at `.agents/skills/placing/references/tools/gone.rs` or `tools/gone.rs`.",
            "`MAP-099` names no lint: the table of the lints that the tool holds, `tools/xtask/src/lints.rs`, has no such id.",
            "No link of the skill's index, `.agents/skills/placing/SKILL.md`, leads to this reference, so a reader of the skill never learns of it.",
            "The rule cards hold 1,016 tokens together, four characters each, over the 1,000 that an agent always reads of them; this card is the largest, with 600.",
            "The file holds 31 lines, and a rule card holds 30 at most.",
        ]
    );
}

/// GUIDE-005 and GUIDE-007: a date, a to-do mark and a promise in a guide's prose, and a run of a whole tier among its commands, are findings in a hub, a skill and a pattern alike.
///
/// Scenario: the same stand-in. The hub of `cli` holds a date in digits and, on the rule's second line, a date with a month's name, beside a mark in a code span, a version and a count. The skill's index holds a to-do mark in its prose, and its reference two promises, beside a fenced block that holds all three forms. The hub of `formats` forbids two runs of a whole tier in the code spans of a rule, and under `## Commands` prescribes a run of every stage in a fenced block, beside a run of one crate's tests, and a run of the whole workspace's tests in a code span. The pattern prescribes a run of every test in a fenced block.
///
/// Expected behavior:
/// - eight findings, in the order of their places: the pattern's run; the index's mark; the reference's two promises on one line; the hub's two dates, each on its own line; and the two runs under `## Commands`;
/// - the code spans of the two rules, the version, the count, the fenced block of the reference and the run of one crate's tests give none.
#[test]
fn guide_005_and_guide_007_hold_a_hub_a_skill_and_a_pattern_alike() {
    let (heads, lines) = replayed(include_str!("../cases/guides/standing.txt"));

    assert_eq!(
        heads,
        [
            "[GUIDE-007] .agents/patterns/one-value.md:6",
            "[GUIDE-005] .agents/skills/placing/SKILL.md:8",
            "[GUIDE-005] .agents/skills/placing/references/rows.md:5",
            "[GUIDE-005] .agents/skills/placing/references/rows.md:5",
            "[GUIDE-005] crates/faces/cli/AGENTS.md:5",
            "[GUIDE-005] crates/faces/cli/AGENTS.md:6",
            "[GUIDE-007] crates/formats/AGENTS.md:15",
            "[GUIDE-007] crates/formats/AGENTS.md:18",
        ]
    );
    let told: Vec<&str> = lines
        .iter()
        .filter_map(|line| line.split_once(": ").map(|(_, rest)| rest))
        .filter_map(|rest| rest.split(" — fix: ").next())
        .collect();
    assert_eq!(
        told,
        [
            "The guide prescribes `cargo test`, which runs every test of the workspace, since it asks for the workspace or names no crate, and no guide prescribes a run of a whole tier.",
            "The prose holds the to-do mark `TODO`, and a guide says what holds now, not what is left to do.",
            "The prose holds \"coming soon\", a promise, and a guide says what holds now, not what is to come.",
            "The prose holds \"will be added\", a promise, and a guide says what holds now, not what is to come.",
            "The prose holds the calendar date `2026-11-20`, and a guide says what holds now, not when.",
            "The prose holds the calendar date `20 November`, and a guide says what holds now, not when.",
            "The guide prescribes `cargo xtask verify --all # every stage`, which runs every stage over the whole workspace, and no guide prescribes a run of a whole tier.",
            "The guide prescribes `cargo nextest run --workspace`, which runs every test of the workspace, since it asks for the workspace or names no crate, and no guide prescribes a run of a whole tier.",
        ]
    );
}

/// WORD-003 and WORD-002: a word that two hubs own, a statement that cannot be read, and a code name that no source holds are findings.
///
/// Scenario: the same stand-in. The hub of `formats` owns `output` and `layer`; the hub of the tool owns `Layer`, with a capital, and `stage`, whose line names two types in code spans, one that a source of the tool defines and one that none holds; and the hub of the row `faces` states what it owns in a sentence.
///
/// Expected behavior:
/// - `layer` is a finding at each of its two owners, which names the other and its line;
/// - the sentence of `faces` is a finding at its line, since the lint cannot read which words it owns;
/// - the type that no source holds is a finding at its line in the tool's hub, and the type that a source defines is none.
#[test]
fn word_003_and_word_002_hold_what_a_hub_s_language_says() {
    let (heads, lines) = replayed(include_str!("../cases/guides/words.txt"));

    assert_eq!(
        heads,
        [
            "[WORD-003] crates/faces/AGENTS.md:11",
            "[WORD-003] crates/formats/AGENTS.md:8",
            "[WORD-003] tools/xtask/AGENTS.md:7",
            "[WORD-002] tools/xtask/AGENTS.md:8",
        ]
    );
    assert_eq!(
        said(&lines, "[WORD-003] crates/faces/AGENTS.md:11"),
        "This `Owns` statement is in no form that the lint reads, so the words it owns are unknown."
    );
    assert_eq!(
        said(&lines, "[WORD-003] crates/formats/AGENTS.md:8"),
        "The word `layer` is owned here and by `tools/xtask/AGENTS.md`, line 7, and a word has one owner."
    );
    assert_eq!(
        said(&lines, "[WORD-003] tools/xtask/AGENTS.md:7"),
        "The word `layer` is owned here and by `crates/formats/AGENTS.md`, line 8, and a word has one owner."
    );
    assert_eq!(
        said(&lines, "[WORD-002] tools/xtask/AGENTS.md:8"),
        "`Nowhere`, under `## Language`, has a code name's form, and no source of this hub's part, `tools/xtask/` outside its tests, holds it as an identifier."
    );
}

/// A change to a skill alone wakes the stage, and every guide that is no hub is judged, the ones that the change left as they were too.
///
/// Scenario: the fake tree holds a skill in its form, whose one reference holds a to-do mark, and a rule card that holds a promise. In git, the one changed path is the reference.
///
/// Expected behavior:
/// - the reference's mark is a finding, though no hub and no Rust file changed;
/// - the card's promise is a finding too, though the change does not touch the card;
/// - the run exits with findings.
#[test]
fn a_change_to_a_skill_alone_wakes_the_stage_and_every_other_guide_is_judged() {
    let fake = Fake::clean()
        .with_file(
            "/r/.agents/skills/x/SKILL.md",
            "---\nname: x\ndescription: \"What it covers. Use when y.\"\n---\n\nOpen [the reference](references/r.md).\n",
        )
        .with_file("/r/.agents/skills/x/references/r.md", "TODO: say more.\n")
        .with_file("/r/.claude/rules/c.md", "The rest is coming soon.\n")
        .in_git("M\0.agents/skills/x/references/r.md\0", "");

    let run = run("verify --fast", &fake);

    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-005] .agents/skills/x/references/r.md:1",
            "[GUIDE-005] .claude/rules/c.md:1",
        ]
    );
    assert_eq!(run.exit, Exit::Findings);
}
