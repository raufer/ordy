// SPDX-License-Identifier: MIT OR Apache-2.0
//! `GUIDE-002`: each hub inside the allowance of its class, in lines and in
//! tokens; a hub that the change grew at least 2% under it; the allowances
//! along every chain inside 7,800 tokens; and the hubs of a chain inside
//! 32 KiB of real bytes.
//!
//! A token is four characters, rounded up. A chain of hubs is what an agent reads
//! on its way to a file: the root, each hub above, and the hub itself; its
//! allowance is the sum of theirs, for each place on it that holds a hub or
//! owes one.

use std::collections::BTreeSet;

use crate::finding::Finding;
use crate::stages::guides::Scope;
use crate::stages::guides::class::{CHAIN_BYTES, CHAIN_TOKENS};
use crate::stages::guides::tree::{Tree, hub_path};

/// The lint's id.
pub const LINT: &str = "GUIDE-002";

/// How far under its allowance a hub that the change grew ends, in percent.
pub const HEADROOM: usize = 2;

/// What a hub over its allowance does instead of dropping a rule.
const FIX: &str = "Bring the hub inside its allowance without dropping a rule: move each rule to the hub that owns it, or make it a line that points at the rule's one home";

/// Returns how many tokens `text` holds: four characters each, rounded up.
#[must_use]
pub fn tokens(text: &str) -> usize {
    text.chars().count().div_ceil(4)
}

/// Names whether the change grew a hub.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Growth {
    /// It holds more characters than at the base, or the base holds none.
    Grown,
    /// It holds no more than at the base, or the base is unknown.
    Kept,
}

/// Returns the most tokens a hub of `allowance` may hold: all of them, or
/// [`HEADROOM`] percent fewer when the change grew it.
#[must_use]
pub const fn ceiling(allowance: usize, growth: Growth) -> usize {
    match growth {
        Growth::Grown => allowance * (100 - HEADROOM) / 100,
        Growth::Kept => allowance,
    }
}

/// Returns `GUIDE-002`'s findings over the hubs with a class that `scope`
/// judges; `grown` names the folders of the hubs that the change grew.
#[must_use]
pub fn findings(tree: &Tree, scope: &Scope, grown: &BTreeSet<String>) -> Vec<Finding> {
    let mut found = Vec::new();
    for (folder, text) in tree.hubs.iter().filter(|(folder, _)| scope.covers(folder)) {
        let Some(class) = tree.class(folder) else {
            continue;
        };
        let path = hub_path(folder);
        let lines = text.lines().count();
        if lines > class.lines() {
            found.push(Finding::new(
                LINT,
                &path,
                u32::try_from(class.lines() + 1).unwrap_or(u32::MAX),
                &format!(
                    "The hub holds {lines} lines, and {} holds {} at most",
                    class.name(),
                    class.lines()
                ),
                FIX,
            ));
        }
        let held = tokens(text);
        let growth = if grown.contains(folder) {
            Growth::Grown
        } else {
            Growth::Kept
        };
        let cap = ceiling(class.tokens(), growth);
        if held > cap {
            let message = match growth {
                Growth::Grown => format!(
                    "The change grew the hub to {} tokens, four characters each, and a hub that a change grows ends {HEADROOM}% under its allowance of {}: {} at most",
                    thousands(held),
                    thousands(class.tokens()),
                    thousands(cap)
                ),
                Growth::Kept => format!(
                    "The hub holds {} tokens, four characters each, and {} holds {} at most",
                    thousands(held),
                    class.name(),
                    thousands(class.tokens())
                ),
            };
            found.push(Finding::new(LINT, &path, 1, &message, FIX));
        }
        found.extend(chain(tree, folder));
    }
    found
}

/// The findings of the chain that ends at the hub in `folder`: its
/// allowances add up to more than a chain holds, or its hubs hold more bytes
/// than a reader adds up.
fn chain(tree: &Tree, folder: &str) -> Vec<Finding> {
    let mut found = Vec::new();
    let path = hub_path(folder);
    let links = tree.chain(folder);
    let parts: Vec<(String, usize)> = links
        .iter()
        .filter_map(|link| {
            tree.class(link)
                .map(|class| (hub_path(link), class.tokens()))
        })
        .collect();
    let allowed: usize = parts.iter().map(|(_, tokens)| tokens).sum();
    if allowed > CHAIN_TOKENS {
        let shown: Vec<String> = parts
            .iter()
            .map(|(hub, tokens)| format!("`{hub}` {}", thousands(*tokens)))
            .collect();
        found.push(Finding::new(
            LINT,
            &path,
            1,
            &format!(
                "The allowances of the hubs read on the way to this hub add up to {} tokens ({}), over the {} that a chain holds",
                thousands(allowed),
                shown.join(", "),
                thousands(CHAIN_TOKENS)
            ),
            &format!(
                "Move this hub's rules into the hub of the folder above, and remove this hub, so that the chain's allowances add up to {} at most",
                thousands(CHAIN_TOKENS)
            ),
        ));
    }
    let bytes: usize = links
        .iter()
        .filter_map(|link| tree.hubs.get(link))
        .map(String::len)
        .sum();
    if bytes > CHAIN_BYTES {
        found.push(Finding::new(
            LINT,
            &path,
            1,
            &format!(
                "The hubs read on the way to this hub hold {} bytes together, over the {} at which a reader stops adding hubs",
                thousands(bytes),
                thousands(CHAIN_BYTES)
            ),
            "Write the hubs of this chain in fewer bytes: a character past ASCII, such as `—`, costs two bytes or more",
        ));
    }
    found
}

/// Returns `number` with a comma between each three digits.
#[must_use]
pub fn thousands(number: usize) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Growth, ceiling, findings, thousands, tokens};
    use crate::stages::guides::Scope;
    use crate::stages::guides::class::owed;
    use crate::stages::guides::tree::Tree;
    use std::collections::BTreeSet;

    /// The lines that the findings of `tree` print, every hub judged, with `grown` the hubs that the change grew.
    fn printed(tree: &Tree, grown: &[&str]) -> Vec<String> {
        let grown: BTreeSet<String> = grown.iter().map(|folder| (*folder).to_owned()).collect();
        findings(tree, &Scope::All, &grown)
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    /// A tree whose one crate is the program, with `text` as the hub of the row `hosts`, a hub of 60 lines and 700 tokens.
    fn hosts(text: &str) -> Tree {
        let mut tree = Tree {
            crates: vec!["crates/hosts/ordy".to_owned()],
            ..Tree::default()
        };
        tree.hubs.insert("crates/hosts".to_owned(), text.to_owned());
        tree
    }

    /// A token is four characters, rounded up, and never four bytes.
    ///
    /// Scenario: an empty text, texts of four and of five characters, and a text of four characters that is eight bytes long.
    ///
    /// Expected behavior:
    /// - no character is no token, four are one, and five are two;
    /// - four characters past ASCII are one token.
    #[test]
    fn a_token_is_four_characters_rounded_up_and_not_four_bytes() {
        assert_eq!(tokens(""), 0);
        assert_eq!(tokens("abcd"), 1);
        assert_eq!(tokens("abcde"), 2);
        assert_eq!(tokens("— — "), 1);
    }

    /// A hub holds its class's lines at most, and the finding sits on the first line past them.
    ///
    /// Scenario: the hub of the row `hosts`, a hub, holds 60 lines, then 61.
    ///
    /// Expected behavior:
    /// - 60 lines give nothing;
    /// - 61 give one finding at line 61, which names the class and its 60 lines.
    #[test]
    fn a_hub_holds_its_class_s_lines_at_most() {
        assert_eq!(
            printed(&hosts(&"a\n".repeat(60)), &[]),
            Vec::<String>::new()
        );
        assert_eq!(
            printed(&hosts(&"a\n".repeat(61)), &[]),
            [
                "[GUIDE-002] crates/hosts/AGENTS.md:61: The hub holds 61 lines, and a hub holds 60 at most. — fix: Bring the hub inside its allowance without dropping a rule: move each rule to the hub that owns it, or make it a line that points at the rule's one home."
            ]
        );
    }

    /// A hub holds its class's tokens at most.
    ///
    /// Scenario: the hub of the row `hosts`, a hub, holds 2,800 characters on one line, which are 700 tokens, then 2,801, which are 701.
    ///
    /// Expected behavior:
    /// - 700 tokens give nothing;
    /// - 701 give one finding at line 1, which names the class and its 700 tokens.
    #[test]
    fn a_hub_holds_its_class_s_tokens_at_most() {
        assert_eq!(
            printed(&hosts(&"a".repeat(2_800)), &[]),
            Vec::<String>::new()
        );
        assert_eq!(
            printed(&hosts(&"a".repeat(2_801)), &[]),
            [
                "[GUIDE-002] crates/hosts/AGENTS.md:1: The hub holds 701 tokens, four characters each, and a hub holds 700 at most. — fix: Bring the hub inside its allowance without dropping a rule: move each rule to the hub that owns it, or make it a line that points at the rule's one home."
            ]
        );
    }

    /// A hub that the change grew ends two percent under its allowance, and one that it did not grow may fill it.
    ///
    /// Scenario: the hub of the row `hosts` holds 686 tokens, then 687; each is judged as grown by the change and as kept.
    ///
    /// Expected behavior:
    /// - the ceiling of a grown hub is 2,548 of 2,600 tokens, 686 of 700 and 245 of 250, and that of a kept one its allowance;
    /// - 686 tokens give nothing, grown or kept;
    /// - 687 give one finding when the change grew the hub, which names the 2%, the allowance of 700 and the 686, and nothing when it did not.
    #[test]
    fn a_grown_hub_ends_two_percent_under_its_allowance() {
        assert_eq!(ceiling(2_600, Growth::Grown), 2_548);
        assert_eq!(ceiling(700, Growth::Grown), 686);
        assert_eq!(ceiling(250, Growth::Grown), 245);
        assert_eq!(ceiling(1_200, Growth::Kept), 1_200);
        let at = hosts(&"a".repeat(686 * 4));
        let over = hosts(&"a".repeat(686 * 4 + 1));

        assert_eq!(printed(&at, &["crates/hosts"]), Vec::<String>::new());
        assert_eq!(printed(&over, &[]), Vec::<String>::new());
        assert_eq!(
            printed(&over, &["crates/hosts"]),
            [
                "[GUIDE-002] crates/hosts/AGENTS.md:1: The change grew the hub to 687 tokens, four characters each, and a hub that a change grows ends 2% under its allowance of 700: 686 at most. — fix: Bring the hub inside its allowance without dropping a rule: move each rule to the hub that owns it, or make it a line that points at the rule's one home."
            ]
        );
    }

    /// A chain whose allowances add up to 7,800 tokens exactly is inside what a chain holds, and the next hub down is over it.
    ///
    /// Scenario: the root, `python`, a member with words of its own, two folders under it that only group, and a crate in the second, whose allowances are 1,200, 2,600, 250 twice and 700; four folders inside the crate, each in the one before, each hold a hub of 700. Then a fifth folder inside the fourth holds one.
    ///
    /// Expected behavior:
    /// - the chain to the fourth folder adds up to 7,800 tokens, and gives nothing;
    /// - the fifth hub makes 8,500: one finding at that hub, and none at any hub above it.
    #[test]
    fn a_chain_of_7_800_tokens_exactly_is_inside_and_the_next_hub_down_is_over() {
        let crates = vec!["python/a/b/c".to_owned()];
        let mut tree = Tree {
            owed: owed(&crates, &BTreeSet::new()),
            crates,
            ..Tree::default()
        };
        let folders = [
            "",
            "python",
            "python/a",
            "python/a/b",
            "python/a/b/c",
            "python/a/b/c/d",
            "python/a/b/c/d/e",
            "python/a/b/c/d/e/f",
            "python/a/b/c/d/e/f/g",
        ];
        for folder in folders {
            tree.hubs.insert(folder.to_owned(), String::new());
        }
        assert_eq!(printed(&tree, &[]), Vec::<String>::new());

        tree.hubs
            .insert("python/a/b/c/d/e/f/g/h".to_owned(), String::new());
        let heads: Vec<String> = printed(&tree, &[])
            .iter()
            .filter_map(|line| line.split(" tokens (").next().map(str::to_owned))
            .collect();
        assert_eq!(
            heads,
            [
                "[GUIDE-002] python/a/b/c/d/e/f/g/h/AGENTS.md:1: The allowances of the hubs read on the way to this hub add up to 8,500"
            ]
        );
    }

    /// The allowances along a chain add up to 7,800 tokens at most.
    ///
    /// Scenario: a crate with words of its own in the engine's domain, whose chain is the root, `crates`, `contexts`, the context, the layer and the crate, each of which owes a hub; then, in a crate of the same layer with no words, a hub in a folder, one in a folder inside it, and one in a folder inside that; then a hub in a folder inside the crate with words.
    ///
    /// Expected behavior:
    /// - the crate's chain adds up to 7,700 tokens, and gives nothing;
    /// - in the crate with no words the first folder makes 6,500 and the second 7,200, and neither gives anything;
    /// - the third makes 7,900: one finding at that hub, which names each hub of the chain with its allowance;
    /// - the folder inside the crate with words adds a hub's 700 to its 7,700, which makes 8,400: a second finding, at that hub, which names each hub of its chain.
    #[test]
    fn the_allowances_along_a_chain_add_up_to_7_800_tokens_at_most() {
        let facts = "crates/contexts/engine/domain/facts";
        let plain = "crates/contexts/engine/domain/plain";
        let crates = vec![facts.to_owned(), plain.to_owned()];
        let mut tree = Tree {
            owed: owed(&crates, &BTreeSet::new()),
            crates,
            ..Tree::default()
        };
        for folder in [
            "",
            "crates",
            "crates/contexts",
            "crates/contexts/engine",
            "crates/contexts/engine/domain",
            facts,
        ] {
            tree.hubs.insert(folder.to_owned(), String::new());
        }
        assert_eq!(printed(&tree, &[]), Vec::<String>::new());

        tree.hubs.insert(format!("{plain}/src/read"), String::new());
        assert_eq!(printed(&tree, &[]), Vec::<String>::new());
        tree.hubs
            .insert(format!("{plain}/src/read/deep"), String::new());
        assert_eq!(printed(&tree, &[]), Vec::<String>::new());

        tree.hubs
            .insert(format!("{plain}/src/read/deep/down"), String::new());
        let third = "[GUIDE-002] crates/contexts/engine/domain/plain/src/read/deep/down/AGENTS.md:1: The allowances of the hubs read on the way to this hub add up to 7,900 tokens (`AGENTS.md` 1,200, `crates/AGENTS.md` 800, `crates/contexts/AGENTS.md` 250, `crates/contexts/engine/AGENTS.md` 2,600, `crates/contexts/engine/domain/AGENTS.md` 250, `crates/contexts/engine/domain/plain/AGENTS.md` 700, `crates/contexts/engine/domain/plain/src/read/AGENTS.md` 700, `crates/contexts/engine/domain/plain/src/read/deep/AGENTS.md` 700, `crates/contexts/engine/domain/plain/src/read/deep/down/AGENTS.md` 700), over the 7,800 that a chain holds. — fix: Move this hub's rules into the hub of the folder above, and remove this hub, so that the chain's allowances add up to 7,800 at most.";
        assert_eq!(printed(&tree, &[]), [third]);

        tree.hubs.insert(format!("{facts}/src/read"), String::new());
        assert_eq!(
            printed(&tree, &[]),
            [
                "[GUIDE-002] crates/contexts/engine/domain/facts/src/read/AGENTS.md:1: The allowances of the hubs read on the way to this hub add up to 8,400 tokens (`AGENTS.md` 1,200, `crates/AGENTS.md` 800, `crates/contexts/AGENTS.md` 250, `crates/contexts/engine/AGENTS.md` 2,600, `crates/contexts/engine/domain/AGENTS.md` 250, `crates/contexts/engine/domain/facts/AGENTS.md` 2,600, `crates/contexts/engine/domain/facts/src/read/AGENTS.md` 700), over the 7,800 that a chain holds. — fix: Move this hub's rules into the hub of the folder above, and remove this hub, so that the chain's allowances add up to 7,800 at most.",
                third
            ]
        );
    }

    /// A chain whose allowances add up to 7,850 tokens, fifty past what a chain holds, is over.
    ///
    /// Scenario: the root, `python`, a member with words of its own, five folders under it that only group, each in the one before, and a crate in the fifth, whose allowances are 1,200, 2,600, 250 five times and 700; two folders inside the crate, each in the one before, each hold a hub of 700. Then a third folder inside the second holds one. Each class's allowance is a multiple of 50, so no chain's sum stands nearer above 7,800.
    ///
    /// Expected behavior:
    /// - the chain to the second folder adds up to 7,150 tokens, and gives nothing;
    /// - the third hub makes 7,850: one finding at that hub, which names the 7,850.
    #[test]
    fn a_chain_of_7_850_tokens_fifty_past_what_a_chain_holds_is_over() {
        let crates = vec!["python/a/b/c/d/e/f".to_owned()];
        let mut tree = Tree {
            owed: owed(&crates, &BTreeSet::new()),
            crates,
            ..Tree::default()
        };
        let folders = [
            "",
            "python",
            "python/a",
            "python/a/b",
            "python/a/b/c",
            "python/a/b/c/d",
            "python/a/b/c/d/e",
            "python/a/b/c/d/e/f",
            "python/a/b/c/d/e/f/g",
            "python/a/b/c/d/e/f/g/h",
        ];
        for folder in folders {
            tree.hubs.insert(folder.to_owned(), String::new());
        }
        assert_eq!(printed(&tree, &[]), Vec::<String>::new());

        tree.hubs
            .insert("python/a/b/c/d/e/f/g/h/i".to_owned(), String::new());
        let heads: Vec<String> = printed(&tree, &[])
            .iter()
            .filter_map(|line| line.split(" tokens (").next().map(str::to_owned))
            .collect();
        assert_eq!(
            heads,
            [
                "[GUIDE-002] python/a/b/c/d/e/f/g/h/i/AGENTS.md:1: The allowances of the hubs read on the way to this hub add up to 7,850"
            ]
        );
    }

    /// A hub with no class is not held to an allowance, and a hub outside the scope is not judged.
    ///
    /// Scenario: a hub of 300 lines in `docs/spec`, which has no class; then the hub of the row `hosts` over its lines, judged by a scope that covers `tools` alone.
    ///
    /// Expected behavior:
    /// - neither gives a finding of this lint.
    #[test]
    fn a_hub_with_no_class_or_outside_the_scope_is_not_judged() {
        let mut tree = Tree::default();
        tree.hubs.insert("docs/spec".to_owned(), "a\n".repeat(300));
        assert_eq!(printed(&tree, &[]), Vec::<String>::new());

        let over = hosts(&"a\n".repeat(61));
        let scope = Scope::Owners(BTreeSet::from(["tools".to_owned()]));
        assert_eq!(findings(&over, &scope, &BTreeSet::new()), Vec::new());
    }

    /// The hubs of a chain hold 32 KiB of real bytes at most, whatever their tokens.
    ///
    /// Scenario: three hubs on one chain, the root, `crates` and the row `faces`, each inside its tokens and written in a character of three bytes: 1,000, 400 and 9,522 characters, which are 32,766 bytes. The row's hub then ends with two letters of one byte each, which makes 32,768 bytes exactly; then with three, which makes 32,769.
    ///
    /// Expected behavior:
    /// - 32,768 bytes exactly give nothing: a token counts characters, and the bytes are not over 32,768;
    /// - 32,769 give one finding at the last hub of the chain, which names the bytes and the 32,768;
    /// - the chains that end at the root and at `crates`, which hold fewer bytes, give none.
    #[test]
    fn the_hubs_of_a_chain_hold_32_kib_of_real_bytes_at_most() {
        let chain = |letters: &str| {
            let mut tree = Tree::default();
            for (folder, characters) in [("", 1_000), ("crates", 400), ("crates/faces", 9_522)] {
                tree.hubs.insert(folder.to_owned(), "—".repeat(characters));
            }
            if let Some(row) = tree.hubs.get_mut("crates/faces") {
                row.push_str(letters);
            }
            printed(&tree, &[])
        };

        assert_eq!(chain("ab"), Vec::<String>::new());
        assert_eq!(
            chain("abc"),
            [
                "[GUIDE-002] crates/faces/AGENTS.md:1: The hubs read on the way to this hub hold 32,769 bytes together, over the 32,768 at which a reader stops adding hubs. — fix: Write the hubs of this chain in fewer bytes: a character past ASCII, such as `—`, costs two bytes or more."
            ]
        );
    }

    /// Numbers are written with a comma between each three digits.
    ///
    /// Scenario: numbers of one, three, four, five and seven digits.
    ///
    /// Expected behavior:
    /// - up to three digits carry no comma, and each three digits from the right carry one before them.
    #[test]
    fn numbers_are_written_with_commas() {
        assert_eq!(thousands(7), "7");
        assert_eq!(thousands(600), "600");
        assert_eq!(thousands(7_800), "7,800");
        assert_eq!(thousands(32_768), "32,768");
        assert_eq!(thousands(1_234_567), "1,234,567");
    }
}
