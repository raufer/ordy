// SPDX-License-Identifier: MIT OR Apache-2.0
//! `KNOWN-001`: the list only shrinks. An entry that the base does not hold,
//! or a size raised above the base's, is a finding, unless a commit of the
//! branch carries a `Known-Finding` trailer that names that entry and says
//! why.
//!
//! A trailer names an entry when its value opens with the entry's name,
//! byte for byte: the lint, a space, and the key in TOML's quotes
//! ([`Entry::name`]). The closing quote ends the key, and a space that
//! follows a space is written as its escape, so a name holds no run of
//! spaces, a finding prints it whole, and it never names two entries. What
//! follows the name is the reason, and a trailer with none admits nothing.

use crate::finding::Finding;
use crate::known::branch::{self, KNOWN_FINDING, Named, Spelling, Trailer};
use crate::known::list::{Entry, List, PATH};

/// The id of an entry that the list gains without a trailer that names it.
pub const LINT: &str = "KNOWN-001";

/// Returns a finding for each entry of `head` that the base's list lacks, or
/// whose size it raises, and that no trailer of `trailers` names.
#[must_use]
pub fn findings(head: &List, base: &List, trailers: &[Trailer]) -> Vec<Finding> {
    head.entries
        .iter()
        .filter_map(|entry| {
            let before = base
                .entries
                .iter()
                .find(|was| was.lint == entry.lint && was.key == entry.key);
            let grown = match (before, entry.size) {
                (None, _) => format!("The change adds the entry `{}` to `{PATH}`", entry.name()),
                (Some(was), Some(size)) if was.size.is_some_and(|was| size > was) => format!(
                    "The change raises the size that the entry `{}` admits from {} to {size}",
                    entry.name(),
                    was.size.unwrap_or_default()
                ),
                (Some(_), _) => return None,
            };
            let name = entry.name();
            let unanswered = match branch::named(trailers, KNOWN_FINDING, &name, Spelling::Exact) {
                Named::WithReason => return None,
                Named::WithoutReason => {
                    format!("the `{KNOWN_FINDING}` trailer that names it gives no reason")
                }
                Named::No => format!(
                    "no commit of the branch carries a `{KNOWN_FINDING}` trailer that names it"
                ),
            };
            Some(finding(entry, &format!("{grown}, and {unanswered}.")))
        })
        .collect()
}

fn finding(entry: &Entry, grown: &str) -> Finding {
    Finding::new(
        LINT,
        PATH,
        entry.line,
        grown,
        &format!(
            "Fix the finding and drop the entry, or add the trailer `{KNOWN_FINDING}: {} <reason>` to a commit of the branch.",
            entry.name()
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::findings;
    use crate::known::branch::Trailer;
    use crate::known::list::{Covers, List, Producer, read};

    /// A stage that stands in for those whose findings the list may hold.
    const ROSTER: [Producer; 1] = [Producer {
        stage: "stand-in",
        lints: &["STRUCT-001", "STRUCT-009", "TEST-017"],
        sized: &["STRUCT-001"],
        covers: Covers::Workspace,
    }];

    fn list(text: &str) -> List {
        read(text, &ROSTER)
    }

    fn trailer(value: &str) -> Trailer {
        Trailer {
            key: "Known-Finding".to_owned(),
            value: value.to_owned(),
        }
    }

    const BASE: &str = "[STRUCT-001]\n\"a.rs\" = { size = 600, reason = \"kept\" }\n";

    const HEAD: &str = "[STRUCT-001]\n\"a.rs\" = { size = 640, reason = \"kept\" }\n\"b.rs\" = { size = 510, reason = \"kept\" }\n\n[TEST-017]\n\"c.rs: fn f() {\" = \"kept\"\n";

    /// An added entry and a raised size are each `KNOWN-001` without a
    /// trailer.
    ///
    /// Scenario: the change's list raises one size above the base's and adds
    /// two entries; no commit carries a trailer.
    ///
    /// Expected behavior:
    /// - one finding at each of the three rows, in the list's order;
    /// - the raised size is told with both sizes, and each added entry by its
    ///   name.
    #[test]
    fn an_added_entry_and_a_raised_size_are_findings_without_a_trailer() {
        let found: Vec<String> = findings(&list(HEAD), &list(BASE), &[])
            .iter()
            .map(|found| format!("{}: {}", found.line, found.message))
            .collect();

        assert_eq!(
            found,
            [
                "2: The change raises the size that the entry `STRUCT-001 \"a.rs\"` admits from 600 to 640, and no commit of the branch carries a `Known-Finding` trailer that names it.",
                "3: The change adds the entry `STRUCT-001 \"b.rs\"` to `known.toml`, and no commit of the branch carries a `Known-Finding` trailer that names it.",
                "6: The change adds the entry `TEST-017 \"c.rs: fn f() {\"` to `known.toml`, and no commit of the branch carries a `Known-Finding` trailer that names it.",
            ]
        );
    }

    /// A trailer admits the entry it names, and no other.
    ///
    /// Scenario: four trailers: one names an added entry in full, one names
    /// a prefix of another entry's key, one names a listed key under another
    /// lint, and one names the raised entry in full under the key of the
    /// other trailer, `Test-Change`.
    ///
    /// Expected behavior:
    /// - the entry named in full is admitted;
    /// - the raised size and the entry whose key was named in part are still
    ///   findings, at rows 2 and 6.
    #[test]
    fn a_trailer_admits_the_entry_it_names_and_no_other() {
        let trailers = [
            trailer("STRUCT-001 \"b.rs\" the parser's table, split in its own change"),
            trailer("TEST-017 \"c.rs: fn f\" a prefix of the key"),
            trailer("TEST-017 \"a.rs\" another lint"),
            Trailer {
                key: "Test-Change".to_owned(),
                value: "STRUCT-001 \"a.rs\" the other trailer".to_owned(),
            },
        ];
        let lines: Vec<u32> = findings(&list(HEAD), &list(BASE), &trailers)
            .iter()
            .map(|found| found.line)
            .collect();

        assert_eq!(lines, [2, 6]);
    }

    /// A trailer that names a longer key does not admit an entry whose key
    /// only opens it.
    ///
    /// Scenario: the change adds an entry whose key is `c.rs: fn f`; a
    /// trailer names the key `c.rs: fn f() {`, which that key opens.
    ///
    /// Expected behavior:
    /// - the entry is still a finding: its name ends at its closing quote.
    #[test]
    fn a_trailer_that_names_a_longer_key_does_not_admit_an_entry_whose_key_opens_it() {
        let head = "[TEST-017]\n\"c.rs: fn f\" = \"kept\"\n";
        let trailers = [trailer("TEST-017 \"c.rs: fn f() {\" a longer key")];

        let lines: Vec<u32> = findings(&list(head), &list(""), &trailers)
            .iter()
            .map(|found| found.line)
            .collect();

        assert_eq!(lines, [2]);
    }

    /// A trailer that names the entry and gives no reason admits nothing,
    /// and the finding says so.
    ///
    /// Scenario: the change adds one entry; a trailer's value is the
    /// entry's name and nothing after it.
    ///
    /// Expected behavior:
    /// - the entry is a finding, which says that the trailer gives no reason.
    #[test]
    fn a_trailer_that_gives_no_reason_admits_nothing_and_the_finding_says_so() {
        let head = "[TEST-017]\n\"c.rs: fn f() {\" = \"kept\"\n";
        let trailers = [trailer("TEST-017 \"c.rs: fn f() {\"")];

        let found: Vec<String> = findings(&list(head), &list(""), &trailers)
            .iter()
            .map(|found| found.message.clone())
            .collect();

        assert_eq!(
            found,
            [
                "The change adds the entry `TEST-017 \"c.rs: fn f() {\"` to `known.toml`, and the `Known-Finding` trailer that names it gives no reason."
            ]
        );
    }

    /// The trailer that the fix prints admits its entry, when it is given a
    /// reason, though the key holds two spaces in a row; left as the fix
    /// prints it, it gives no reason.
    ///
    /// Scenario: the change adds an entry whose key holds two spaces in a
    /// row; the trailer is taken from the finding's own fix, to the letter,
    /// first as it is, then with a reason in the place the fix leaves for
    /// one.
    ///
    /// Expected behavior:
    /// - with no trailer, one finding;
    /// - with the fix's trailer as it is, the finding stays, and says that
    ///   the trailer gives no reason;
    /// - with a reason in its place, none: the fix spells the second space
    ///   as its escape, so the key is printed whole.
    #[test]
    fn the_trailer_that_the_fix_prints_admits_its_entry_whatever_the_key_s_spaces() {
        let head = "[TEST-017]\n\"c.rs: let  x = 1;\" = \"kept\"\n";
        let unanswered = findings(&list(head), &list(""), &[]);
        let printed = unanswered
            .first()
            .and_then(|found| found.fix.split('`').nth(1))
            .and_then(|trailer| trailer.strip_prefix("Known-Finding: "))
            .unwrap_or_default();
        let reasoned = printed.replace("<reason>", "kept until its own change");

        assert_eq!(unanswered.len(), 1);
        assert_eq!(
            reasoned,
            "TEST-017 \"c.rs: let \\u0020x = 1;\" kept until its own change"
        );
        assert!(
            findings(&list(head), &list(""), &[trailer(printed)])
                .iter()
                .all(|found| found.message.ends_with("gives no reason."))
        );
        assert_eq!(
            findings(&list(head), &list(""), &[trailer(printed)]).len(),
            1
        );
        assert_eq!(findings(&list(head), &list(""), &[trailer(&reasoned)]), []);
    }

    /// One trailer names one entry, though two keys differ by a run of spaces
    /// alone.
    ///
    /// Scenario: the change adds two entries, whose keys are the same but
    /// for one space where the other holds two; a trailer names each in
    /// turn, as the fix of each prints it.
    ///
    /// Expected behavior:
    /// - the trailer of the first leaves the second a finding, and the
    ///   trailer of the second leaves the first.
    #[test]
    fn one_trailer_names_one_entry_though_two_keys_differ_by_a_run_of_spaces() {
        let head =
            "[TEST-017]\n\"c.rs: let x = 1;\" = \"kept\"\n\"c.rs: let x  = 1;\" = \"kept\"\n";
        let left = |value: &str| -> Vec<u32> {
            findings(&list(head), &list(""), &[trailer(value)])
                .iter()
                .map(|found| found.line)
                .collect()
        };

        assert_eq!(left("TEST-017 \"c.rs: let x = 1;\" kept"), [3]);
        assert_eq!(left("TEST-017 \"c.rs: let x \\u0020= 1;\" kept"), [2]);
    }

    /// A trailer names an entry as the entry's name is spelt, and in no other
    /// way.
    ///
    /// Scenario: the same two entries; a trailer spells the key with its two
    /// spaces as they are, which is neither entry's name; then a trailer
    /// holds two spaces between the lint and the key.
    ///
    /// Expected behavior:
    /// - both entries stay findings under each trailer: a name is compared
    ///   byte for byte, so a run of spaces is not taken for one.
    #[test]
    fn a_trailer_names_an_entry_as_its_name_is_spelt_and_in_no_other_way() {
        let head =
            "[TEST-017]\n\"c.rs: let x = 1;\" = \"kept\"\n\"c.rs: let x  = 1;\" = \"kept\"\n";
        let left = |value: &str| -> Vec<u32> {
            findings(&list(head), &list(""), &[trailer(value)])
                .iter()
                .map(|found| found.line)
                .collect()
        };

        assert_eq!(left("TEST-017 \"c.rs: let x  = 1;\" kept"), [2, 3]);
        assert_eq!(left("TEST-017  \"c.rs: let x = 1;\" kept"), [2, 3]);
    }

    /// The trailer that the fix prints admits its entry, whatever white
    /// space the key holds.
    ///
    /// Scenario: the change adds three entries, whose keys hold a no-break
    /// space, an ideographic space and a tab; each finding's message and fix
    /// are printed as a finding prints them, with white space folded; the
    /// trailer is taken from each fix, to the letter, with a reason.
    ///
    /// Expected behavior:
    /// - each fix spells the character as its escape, so the trailer holds
    ///   no white space but single plain spaces;
    /// - the three trailers admit the three entries.
    #[test]
    fn the_trailer_that_the_fix_prints_admits_its_entry_whatever_white_space_the_key_holds() {
        let head = "[TEST-017]\n\"c.rs: a\u{a0}b\" = \"kept\"\n\"c.rs: a\u{3000}b\" = \"kept\"\n\"c.rs: a\tb\" = \"kept\"\n";
        let unanswered = findings(&list(head), &list(""), &[]);
        let printed: Vec<Trailer> = unanswered
            .iter()
            .filter_map(|found| found.fix.split('`').nth(1))
            .filter_map(|trailer| trailer.strip_prefix("Known-Finding: "))
            .map(|value| trailer(&value.replace("<reason>", "kept until its own change")))
            .collect();
        let values: Vec<&str> = printed
            .iter()
            .map(|trailer| trailer.value.as_str())
            .collect();

        assert_eq!(
            values,
            [
                "TEST-017 \"c.rs: a\\u00A0b\" kept until its own change",
                "TEST-017 \"c.rs: a\\u3000b\" kept until its own change",
                "TEST-017 \"c.rs: a\\tb\" kept until its own change",
            ]
        );
        assert_eq!(findings(&list(head), &list(""), &printed), []);
    }

    /// An entry of one lint is not the base's entry of another lint with the
    /// same key.
    ///
    /// Scenario: the base holds a key under `STRUCT-009`; the change adds
    /// the same key under `TEST-017`.
    ///
    /// Expected behavior:
    /// - the entry under `TEST-017` is added, and is a finding at its row.
    #[test]
    fn an_entry_of_one_lint_is_not_the_base_s_entry_of_another_with_the_same_key() {
        let base = "[STRUCT-009]\n\"c.rs: fn f() {\" = \"kept\"\n";
        let head = "[STRUCT-009]\n\"c.rs: fn f() {\" = \"kept\"\n\n[TEST-017]\n\"c.rs: fn f() {\" = \"kept\"\n";

        let lines: Vec<u32> = findings(&list(head), &list(base), &[])
            .iter()
            .map(|found| found.line)
            .collect();

        assert_eq!(lines, [5]);
    }

    /// An entry that the base holds at the same size, or at a higher one, is
    /// no finding.
    ///
    /// Scenario: the change's list is the base's, and then the base's with a
    /// size lowered.
    ///
    /// Expected behavior:
    /// - no finding in either.
    #[test]
    fn an_entry_the_base_holds_at_the_same_size_or_lower_is_no_finding() {
        let lower = "[STRUCT-001]\n\"a.rs\" = { size = 590, reason = \"kept\" }\n";

        assert_eq!(findings(&list(lower), &list(BASE), &[]), []);
        assert_eq!(findings(&list(BASE), &list(BASE), &[]), []);
    }

    /// The fix prints the trailer that would name the entry.
    ///
    /// Scenario: one entry is added, whose key holds a brace and spaces.
    ///
    /// Expected behavior:
    /// - the fix holds the trailer's key, the lint, and the key in TOML's
    ///   quotes, ready to be given a reason.
    #[test]
    fn the_fix_prints_the_trailer_that_would_name_the_entry() {
        let found = findings(
            &list(HEAD),
            &list(HEAD.replace("c.rs", "d.rs").as_str()),
            &[],
        );

        assert_eq!(
            found.first().map(|found| found.fix.as_str()),
            Some(
                "Fix the finding and drop the entry, or add the trailer `Known-Finding: TEST-017 \"c.rs: fn f() {\" <reason>` to a commit of the branch."
            )
        );
    }
}
