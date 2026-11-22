// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask explain <LINT-ID>`: prints a lint's row of the table, so
//! that a finding's id leads to what the lint holds, the hub that states its
//! rule, what its findings are reported as, and how they are mended. What a
//! finding prints between `[` and `]` is what is asked for: a lint's own id,
//! or the code of the outside tool that holds the lint, which gives the
//! same row; or a stage's own word, which gives the hub that states its own
//! finding ([`super::own`]). White space around the word is no part of it.
//!
//! A word that neither table holds is refused, as a command line that
//! cannot be read is: the refusal names the three ids nearest to it, by the
//! fewest single-character edits, the table's order deciding between equals.

use crate::args::refused;
use crate::finding::ToolFailure;
use crate::lints::own::named;
use crate::lints::{Reported, TABLE, reported_as};
use crate::stages::joined;

/// How many of the nearest ids a refusal names.
const NEAREST: usize = 3;

/// Returns the lines that `explain` prints for `id`.
///
/// # Errors
///
/// Returns a refusal that names the nearest ids when neither the table of
/// lints nor that of the own findings holds `id`.
pub fn lines(id: &str) -> Result<Vec<String>, ToolFailure> {
    let id = id.trim();
    if let Some(own) = named(id) {
        return Ok(vec![
            format!("{id}: a stage's own finding, `[{id}]`, which no lint of the table holds."),
            format!("Stated in: {}", own.hub),
        ]);
    }
    let Some(lint) = reported_as(id) else {
        let near: Vec<String> = nearest(id).iter().map(|near| format!("`{near}`")).collect();
        return Err(refused(
            &format!("`{id}` is no lint id of the tool's table, and no stage's own finding."),
            &format!(
                "Ask for an id of the table, as a finding prints it between `[` and `]`. The nearest are {}.",
                joined(&near)
            ),
        ));
    };
    let reported = match lint.reported {
        Reported::Own => format!("its own id, `[{}]`", lint.id),
        Reported::As(codes) => {
            let codes: Vec<String> = codes.iter().map(|code| format!("`[{code}]`")).collect();
            format!("{}, the codes of the tool that holds it", joined(&codes))
        }
    };
    Ok(vec![
        format!("{}: {}", lint.id, lint.holds),
        format!("Stated in: {}", lint.hub),
        format!("Reported as: {reported}."),
        format!("Mended by: {}", lint.mend),
    ])
}

/// The ids of the table nearest to `asked`, the nearest first.
fn nearest(asked: &str) -> Vec<&'static str> {
    let mut ranked: Vec<(usize, usize, &'static str)> = TABLE
        .iter()
        .enumerate()
        .map(|(at, lint)| (edits(asked, lint.id), at, lint.id))
        .collect();
    ranked.sort_unstable();
    ranked
        .into_iter()
        .take(NEAREST)
        .map(|(_, _, id)| id)
        .collect()
}

/// How many single-character edits, each an insertion, a removal or a
/// replacement, turn `from` into `to`.
fn edits(from: &str, to: &str) -> usize {
    let to: Vec<char> = to.chars().collect();
    let mut row: Vec<usize> = (0..=to.len()).collect();
    for (at, a) in from.chars().enumerate() {
        let mut diagonal = at;
        let mut left = at + 1;
        let mut next = vec![left];
        for (b, above) in to.iter().zip(row.iter().skip(1)) {
            let replaced = diagonal + usize::from(a != *b);
            left = replaced.min(left + 1).min(above + 1);
            next.push(left);
            diagonal = *above;
        }
        row = next;
    }
    row.last().copied().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::{edits, lines, nearest};

    /// `explain` prints a lint's row in four lines: what it holds, the hub that states it, what its findings are reported as, and how they are mended.
    ///
    /// Scenario: the row of `GUIDE-009`, a lint of the tool's own, is asked for.
    ///
    /// Expected behavior:
    /// - the first line is the id and the one sentence of what the lint holds;
    /// - the second names the hub that states its rule, from the repository's top;
    /// - the third says that its findings carry its own id;
    /// - the fourth says how its findings are mended.
    #[test]
    fn explain_prints_what_a_lint_holds_where_it_is_stated_and_how_it_is_mended() {
        assert_eq!(
            lines("GUIDE-009"),
            Ok(vec![
                "GUIDE-009: No `CLAUDE.md` sits in a folder that holds a hub.".to_owned(),
                "Stated in: tools/xtask/src/stages/guides/AGENTS.md".to_owned(),
                "Reported as: its own id, `[GUIDE-009]`.".to_owned(),
                "Mended by: Move each of its lines to the hub, and remove the file.".to_owned(),
            ])
        );
    }

    /// A stage's own word is answered with the hub that states its own finding.
    ///
    /// Scenario: the words `map` and `gen` are asked for, which the stage `map` and the generators report under, and `map` again with white space around it.
    ///
    /// Expected behavior:
    /// - `map` gives two lines: that it is a stage's own finding, which no lint of the table holds, and the map lint's hub;
    /// - `gen` names the tool's own hub;
    /// - the word with white space around it gives what `map` gives.
    #[test]
    fn a_stage_s_own_word_is_answered_with_the_hub_that_states_it() {
        assert_eq!(
            lines("map"),
            Ok(vec![
                "map: a stage's own finding, `[map]`, which no lint of the table holds.".to_owned(),
                "Stated in: tools/xtask/src/map/AGENTS.md".to_owned(),
            ])
        );
        assert_eq!(
            lines("gen").map(|printed| printed.get(1).cloned()),
            Ok(Some("Stated in: tools/xtask/AGENTS.md".to_owned()))
        );
        assert_eq!(lines(" map\n"), lines("map"));
    }

    /// A lint that an outside tool holds is explained with the codes that its findings carry.
    ///
    /// Scenario: the row of `OUT-001` is asked for, which Clippy holds.
    ///
    /// Expected behavior:
    /// - the third line names Clippy's five codes, each as a finding prints it, and says that they are the codes of the tool that holds the lint;
    /// - the second line names the root hub.
    #[test]
    fn a_lint_that_an_outside_tool_holds_is_explained_with_that_tool_s_codes() {
        let printed = lines("OUT-001").expect("the table holds `OUT-001`");

        assert_eq!(
            printed.get(2).map(String::as_str),
            Some(
                "Reported as: `[clippy::print_stdout]`, `[clippy::print_stderr]`, `[clippy::dbg_macro]`, `[clippy::exit]` and `[clippy::disallowed_methods]`, the codes of the tool that holds it."
            )
        );
        assert_eq!(
            printed.get(1).map(String::as_str),
            Some("Stated in: AGENTS.md")
        );
    }

    /// A code that an outside tool reports a lint under gives that lint's row, since the code is what the finding prints.
    ///
    /// Scenario: two of Clippy's codes that carry `OUT-001` are asked for, the first and the last of the row's five; then a code of Clippy that carries no lint of the table.
    ///
    /// Expected behavior:
    /// - each of the two gives the four lines of `OUT-001`, whose first is the id and what the lint holds;
    /// - the third is refused as no lint id of the table.
    #[test]
    fn a_code_that_an_outside_tool_reports_a_lint_under_gives_that_lint_s_row() {
        let row = lines("OUT-001").expect("the table holds `OUT-001`");

        assert_eq!(
            row.first().map(String::as_str),
            Some("OUT-001: Nothing prints but the one output, and only a `main` ends the process.")
        );
        assert_eq!(lines("clippy::print_stdout"), Ok(row.clone()));
        assert_eq!(lines("clippy::disallowed_methods"), Ok(row));
        assert_eq!(
            lines("clippy::unwrap_used").map_err(|refused| refused.message),
            Err("`clippy::unwrap_used` is no lint id of the tool's table, and no stage's own finding.".to_owned())
        );
    }

    /// An id or a code given with white space around it is looked up without it.
    ///
    /// Scenario: a code of Clippy that carries `OUT-001` is asked for with a space after it, and a lint id with a space before it and a line end after it; then a word of white space alone.
    ///
    /// Expected behavior:
    /// - the code gives the row of `OUT-001`, and the id its own row, as each gives without the white space;
    /// - the white space alone is refused as no lint id.
    #[test]
    fn an_id_given_with_white_space_around_it_is_looked_up_without_it() {
        assert_eq!(lines("clippy::exit "), lines("OUT-001"));
        assert_eq!(lines(" GUIDE-009\n"), lines("GUIDE-009"));
        assert!(lines("OUT-001").is_ok() && lines("GUIDE-009").is_ok());
        assert_eq!(
            lines("  ").map_err(|refused| refused.message),
            Err("`` is no lint id of the tool's table, and no stage's own finding.".to_owned())
        );
    }

    /// An id that the table does not hold is refused, and the refusal names the three nearest ids.
    ///
    /// Scenario: four ids that the table does not hold are asked for: `MAP-099`, two edits from each id of the map; `GUIDE-006`, one edit from seven ids of the guides; `map-001`, an id in small letters; and `nothing`, which is near no id.
    ///
    /// Expected behavior:
    /// - each is a refusal of `xtask` whose message says that the word is no lint id of the table;
    /// - `MAP-099` is answered with `MAP-001`, `MAP-002` and `MAP-003`, and `GUIDE-006` with `GUIDE-001`, `GUIDE-002` and `GUIDE-003`: the table's order decides between ids as near;
    /// - `map-001` is answered with `MAP-001` first;
    /// - `nothing` is refused in the same words, and is given three ids too.
    #[test]
    fn an_id_that_the_table_does_not_hold_is_refused_with_the_three_nearest() {
        let refusal = |id: &str| {
            let refused = lines(id).expect_err("the table holds no such id");
            (refused.tool, refused.message, refused.fix)
        };

        assert_eq!(
            refusal("MAP-099"),
            (
                "xtask".to_owned(),
                "`MAP-099` is no lint id of the tool's table, and no stage's own finding.".to_owned(),
                "Ask for an id of the table, as a finding prints it between `[` and `]`. The nearest are `MAP-001`, `MAP-002` and `MAP-003`.".to_owned()
            )
        );
        assert_eq!(
            refusal("GUIDE-006").2,
            "Ask for an id of the table, as a finding prints it between `[` and `]`. The nearest are `GUIDE-001`, `GUIDE-002` and `GUIDE-003`."
        );
        assert_eq!(nearest("map-001").first(), Some(&"MAP-001"));
        assert_eq!(
            refusal("nothing").1,
            "`nothing` is no lint id of the tool's table, and no stage's own finding."
        );
        assert_eq!(nearest("nothing").len(), 3);
    }

    /// The distance between two words is the fewest insertions, removals and replacements of one character.
    ///
    /// Scenario: seven pairs of words: the same word; a word and the empty one, both ways; one character replaced; one inserted; one removed; and two words with nothing in common.
    ///
    /// Expected behavior:
    /// - the same word is 0 edits away;
    /// - a word of seven characters is 7 from the empty word, both ways;
    /// - one replacement, one insertion and one removal are 1 each;
    /// - `abc` and `xyz` are 3 apart.
    #[test]
    fn the_distance_between_two_words_is_the_fewest_single_character_edits() {
        assert_eq!(edits("MAP-001", "MAP-001"), 0);
        assert_eq!(edits("MAP-001", ""), 7);
        assert_eq!(edits("", "MAP-001"), 7);
        assert_eq!(edits("MAP-001", "MAP-002"), 1);
        assert_eq!(edits("MAP-01", "MAP-001"), 1);
        assert_eq!(edits("MAP-0011", "MAP-001"), 1);
        assert_eq!(edits("abc", "xyz"), 3);
    }
}
