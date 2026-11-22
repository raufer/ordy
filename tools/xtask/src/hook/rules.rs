// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that the changed files are due, restated for a session that
//! starts or has just had its context compacted, within [`ALLOWANCE`].
//!
//! A changed file is due the `## Rules` of each hub on its chain of hubs: the
//! `AGENTS.md` at the root, then the one in each folder down to its own. A
//! rule is restated as the bold clause that opens it, which stands alone;
//! the hub keeps the rest. When the clauses of every hub do not fit, the
//! shortest are kept first, and the text says how many were left out.

use std::collections::BTreeSet;
use std::path::Path;

use crate::system::System;

/// The most characters the restated rules hold: 1,000 tokens of four
/// characters each.
pub const ALLOWANCE: usize = 4_000;

/// The name of a hub.
const HUB: &str = "AGENTS.md";

/// The line that opens the restated rules.
const OPENING: &str = "The rules that the changed files are due, each by the clause that opens it; the hub named above a rule holds the rest.";

/// Holds one hub's rules: its path from the root, and each rule's clause.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hub {
    /// The hub, from the root.
    pub path: String,
    /// The bold clause that opens each rule, in the hub's order.
    pub clauses: Vec<String>,
}

/// Returns the hubs on the chain of hubs of each of `paths`, each once, the root's
/// first and then by path: every `AGENTS.md` that exists from the root down
/// to a changed file's folder, with the clauses of its `## Rules`.
#[must_use]
pub fn due(paths: &[String], root: &Path, system: &dyn System) -> Vec<Hub> {
    let mut folders = BTreeSet::new();
    for path in paths {
        let mut folder = String::new();
        folders.insert(folder.clone());
        let mut parts: Vec<&str> = path.split('/').collect();
        parts.pop();
        for part in parts {
            folder.push_str(part);
            folder.push('/');
            folders.insert(folder.clone());
        }
    }
    folders
        .into_iter()
        .filter_map(|folder| {
            let path = format!("{folder}{HUB}");
            let text = system.read(&root.join(&path)).ok()?;
            let clauses = clauses(&text);
            (!clauses.is_empty()).then_some(Hub { path, clauses })
        })
        .collect()
}

/// Returns the bold clause that opens each rule of a hub's `## Rules`.
#[must_use]
pub fn clauses(hub: &str) -> Vec<String> {
    hub.lines()
        .skip_while(|line| line.trim_end() != "## Rules")
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
        .filter_map(|line| {
            let (clause, _) = line.strip_prefix("- **")?.split_once("**")?;
            let clause = clause.trim().trim_end_matches([':', ',', '.']);
            (!clause.is_empty()).then(|| clause.to_owned())
        })
        .collect()
}

/// Returns the rules of `hubs` as one text of at most `allowance`
/// characters, or `None` when there is no rule to restate. The shortest
/// clauses are kept first; the hubs and their rules keep their order.
#[must_use]
pub fn restate(hubs: &[Hub], allowance: usize) -> Option<String> {
    let mut all: Vec<(usize, usize, usize)> = hubs
        .iter()
        .enumerate()
        .flat_map(|(hub, held)| {
            held.clauses
                .iter()
                .enumerate()
                .map(move |(rule, clause)| (clause.chars().count(), hub, rule))
        })
        .collect();
    all.sort_unstable();
    (1..=all.len()).rev().find_map(|kept| {
        let chosen: BTreeSet<(usize, usize)> = all
            .iter()
            .take(kept)
            .map(|(_, hub, rule)| (*hub, *rule))
            .collect();
        let text = written(hubs, &chosen, all.len() - kept);
        (text.chars().count() <= allowance).then_some(text)
    })
}

/// Writes the chosen rules under their hubs, and how many were left out.
fn written(hubs: &[Hub], chosen: &BTreeSet<(usize, usize)>, left_out: usize) -> String {
    let mut lines = vec![OPENING.to_owned()];
    for (at, hub) in hubs.iter().enumerate() {
        let rules: Vec<String> = hub
            .clauses
            .iter()
            .enumerate()
            .filter(|(rule, _)| chosen.contains(&(at, *rule)))
            .map(|(_, clause)| format!("- {clause}"))
            .collect();
        if !rules.is_empty() {
            lines.push(format!("`{}`", hub.path));
            lines.extend(rules);
        }
    }
    if left_out > 0 {
        lines.push(format!(
            "{left_out} longer rule(s) of these hubs do not fit here: read each hub's `## Rules`."
        ));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::{ALLOWANCE, Hub, clauses, restate};

    /// The line that opens the restated rules, written out.
    const OPENING: &str = "The rules that the changed files are due, each by the clause that opens it; the hub named above a rule holds the rest.";

    /// A hub at `path`, with `clauses` as the rules it holds.
    fn hub(path: &str, clauses: &[&str]) -> Hub {
        Hub {
            path: path.to_owned(),
            clauses: clauses.iter().map(|clause| (*clause).to_owned()).collect(),
        }
    }

    /// A rule is restated as the bold clause that opens it.
    ///
    /// Scenario: a hub with a header, three rules under `## Rules` (one
    /// whose clause ends with a colon, one with a comma inside the bold
    /// text), a line that is no rule, and a `## Map` with a bold list item.
    ///
    /// Expected behavior:
    /// - the three clauses are returned, in order, without the punctuation
    ///   that ends them;
    /// - the line that is no rule and the item under `## Map` are left out;
    /// - a text with no `## Rules` gives no clause.
    #[test]
    fn a_rule_is_restated_as_the_bold_clause_that_opens_it() {
        let text = "The header.\n\n## Rules\n\n- **Every file states its licence:** an SPDX line.\n- **A stage only decides, and `verify` alone prints,** so that it is tested.\nA note.\n- **No panic.** Held.\n\n## Map\n\n- **bold**: no rule.\n";

        assert_eq!(
            clauses(text),
            [
                "Every file states its licence",
                "A stage only decides, and `verify` alone prints",
                "No panic",
            ]
        );
        assert_eq!(clauses("No rules here.\n"), Vec::<String>::new());
    }

    /// The rules that fit are written under their hubs, in the hubs' order.
    ///
    /// Scenario: two hubs with three rules between them, and an allowance
    /// that holds all of them; then no hub at all.
    ///
    /// Expected behavior:
    /// - the text opens with the one opening line, then each hub's path in
    ///   backticks above its rules;
    /// - nothing is said of rules left out;
    /// - no hub gives no text.
    #[test]
    fn the_rules_that_fit_are_written_under_their_hubs() {
        let hubs = [
            hub("AGENTS.md", &["One", "Two"]),
            hub("crates/AGENTS.md", &["Three"]),
        ];

        assert_eq!(
            restate(&hubs, 4_000),
            Some(format!(
                "{OPENING}\n`AGENTS.md`\n- One\n- Two\n`crates/AGENTS.md`\n- Three"
            ))
        );
        assert_eq!(restate(&[], 4_000), None);
    }

    /// When the rules do not all fit, the shortest are kept first.
    ///
    /// Scenario: one hub with a rule of 2 characters, one of 200 and one of
    /// 6, under an allowance that holds the opening line, the hub's name,
    /// the two shorter rules and the closing line, and not the longest rule.
    ///
    /// Expected behavior:
    /// - the two shorter rules are kept, in the hub's order;
    /// - the last line says that one longer rule does not fit;
    /// - the text is within the allowance, exactly at it;
    /// - with one character less, the rule of six characters goes too.
    #[test]
    fn the_shortest_rules_are_kept_first_within_the_allowance() {
        let long = "x".repeat(200);
        let hubs = [hub("AGENTS.md", &["ab", &long, "abcdef"])];
        let expected = format!(
            "{OPENING}\n`AGENTS.md`\n- ab\n- abcdef\n1 longer rule(s) of these hubs do not fit here: read each hub's `## Rules`."
        );
        let allowance = expected.chars().count();

        assert_eq!(restate(&hubs, allowance), Some(expected));
        assert_eq!(
            restate(&hubs, allowance - 1).map(|text| text.contains("- abcdef")),
            Some(false)
        );
    }

    /// The allowance is 1,000 tokens of four characters.
    ///
    /// Scenario: the allowance itself, and 60 rules of 100 characters each
    /// in one hub, restated under it.
    ///
    /// Expected behavior:
    /// - the allowance is 4,000 characters;
    /// - 36 rules are kept: the opening line of 118 characters, the hub's
    ///   line of 12, 36 rules of 103 each with their line feeds, and the
    ///   closing line of 77 make 3,915, and one more rule would make 4,018;
    /// - the last line says that 24 rules do not fit.
    #[test]
    fn the_allowance_is_a_thousand_tokens_of_four_characters() {
        let rule = "x".repeat(100);
        let rules: Vec<&str> = (0..60).map(|_| rule.as_str()).collect();

        let text = restate(&[hub("AGENTS.md", &rules)], ALLOWANCE).expect("some rules fit");

        assert_eq!(ALLOWANCE, 4_000);
        assert_eq!(OPENING.chars().count(), 118);
        assert_eq!(
            text.lines().filter(|line| line.starts_with("- x")).count(),
            36
        );
        assert_eq!(text.chars().count(), 3_915);
        assert_eq!(
            text.lines().last(),
            Some("24 longer rule(s) of these hubs do not fit here: read each hub's `## Rules`.")
        );
    }

    /// An allowance that holds no rule gives no text.
    ///
    /// Scenario: one hub with one rule, under an allowance of ten characters.
    ///
    /// Expected behavior:
    /// - nothing is restated, since the text would pass the allowance.
    #[test]
    fn an_allowance_that_holds_no_rule_gives_no_text() {
        assert_eq!(restate(&[hub("AGENTS.md", &["One"])], 10), None);
    }
}
