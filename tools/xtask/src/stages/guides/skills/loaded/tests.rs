// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `GUIDE-002` holds of the always-loaded set: the rule cards together
//! and the skills' descriptions together, at both ends of each allowance.

use super::findings;
use crate::stages::guides::roster::{Guide, Kind};

/// A rule card named `name` of `characters` characters.
fn card(name: &str, characters: usize) -> Guide {
    Guide {
        path: format!(".claude/rules/{name}.md"),
        kind: Kind::Card,
        text: "a".repeat(characters),
    }
}

/// The index of the skill `name`, whose description holds `characters` characters.
fn skill(name: &str, characters: usize) -> Guide {
    Guide {
        path: format!(".agents/skills/{name}/SKILL.md"),
        kind: Kind::Index,
        text: format!(
            "---\nname: {name}\ndescription: \"{}\"\n---\n\n{}\n",
            "d".repeat(characters),
            "b".repeat(20_000)
        ),
    }
}

/// The lines that the always-loaded set prints for `guides`.
fn printed(guides: &[Guide]) -> Vec<String> {
    findings(guides).iter().map(ToString::to_string).collect()
}

/// The rule cards hold 1,000 tokens together, and a character more is a finding at the largest card.
///
/// Scenario: three cards of 1,500, 1,500 and 1,000 characters, which are 1,000 tokens together; then the third card with one character more.
///
/// Expected behavior:
/// - at 1,000 tokens nothing is found;
/// - a character more is one finding, at the first of the two largest cards, which names the 1,001 tokens, the 1,000 allowed and that card's 375.
#[test]
fn the_rule_cards_hold_1_000_tokens_together() {
    let cards = |last: usize| [card("a", 1_500), card("b", 1_500), card("c", last)];

    assert_eq!(printed(&cards(1_000)), Vec::<String>::new());
    assert_eq!(
        printed(&cards(1_001)),
        [
            "[GUIDE-002] .claude/rules/a.md:1: The rule cards hold 1,001 tokens together, four characters each, over the 1,000 that an agent always reads of them; this card is the largest, with 375. — fix: Move what a card says at length to the skill or the hub that owns it, and keep the line that points there."
        ]
    );
}

/// The skills' descriptions hold 3,000 tokens together, whatever their indexes hold beside them.
///
/// Scenario: twenty-four skills whose descriptions hold 500 characters each, 3,000 tokens together, each index with 20,000 characters more; then a twenty-fifth skill whose description holds one character.
///
/// Expected behavior:
/// - at 3,000 tokens nothing is found, so the rest of an index does not count;
/// - a character more is one finding, at the first of the indexes with the longest description, which names the 3,001 tokens, the 3,000 allowed and that description's 125.
#[test]
fn the_skills_descriptions_hold_3_000_tokens_together() {
    let mut skills: Vec<Guide> = (0..24).map(|at| skill(&format!("s{at:02}"), 500)).collect();

    assert_eq!(printed(&skills), Vec::<String>::new());
    skills.push(skill("t", 1));
    assert_eq!(
        printed(&skills),
        [
            "[GUIDE-002] .agents/skills/s00/SKILL.md:1: The skills' descriptions hold 3,001 tokens together, four characters each, over the 3,000 that an agent always reads of them; this skill's is the longest, with 125. — fix: Shorten a description to what the skill covers and when to open it: the index says the rest."
        ]
    );
}

/// Both sums count characters, and never bytes: text outside ASCII counts as it reads.
///
/// Scenario: two rule cards of 2,000 characters each, every character an `é` of two bytes, 1,000 tokens together; and twenty-four skills whose descriptions hold 500 such characters each, 3,000 tokens together. Then one card more of one such character, and one skill more whose description is one such character.
///
/// Expected behavior:
/// - at 1,000 and 3,000 tokens nothing is found, though the bytes are twice as many;
/// - a character more in each is one finding for the cards, of 1,001 tokens with the largest card's 500, and one for the descriptions, of 3,001 tokens with the longest description's 125.
#[test]
fn both_sums_count_characters_and_never_bytes() {
    let card = |name: &str, characters: usize| Guide {
        path: format!(".claude/rules/{name}.md"),
        kind: Kind::Card,
        text: "é".repeat(characters),
    };
    let skill = |name: &str, characters: usize| Guide {
        path: format!(".agents/skills/{name}/SKILL.md"),
        kind: Kind::Index,
        text: format!(
            "---\nname: {name}\ndescription: \"{}\"\n---\n",
            "é".repeat(characters)
        ),
    };
    let mut guides = vec![card("a", 2_000), card("b", 2_000)];
    guides.extend((0..24).map(|at| skill(&format!("s{at:02}"), 500)));

    assert_eq!(printed(&guides), Vec::<String>::new());
    guides.push(card("c", 1));
    guides.push(skill("t", 1));
    let told: Vec<String> = printed(&guides)
        .iter()
        .filter_map(|line| line.split(" — fix: ").next().map(str::to_owned))
        .collect();
    assert_eq!(
        told,
        [
            "[GUIDE-002] .claude/rules/a.md:1: The rule cards hold 1,001 tokens together, four characters each, over the 1,000 that an agent always reads of them; this card is the largest, with 500.",
            "[GUIDE-002] .agents/skills/s00/SKILL.md:1: The skills' descriptions hold 3,001 tokens together, four characters each, over the 3,000 that an agent always reads of them; this skill's is the longest, with 125.",
        ]
    );
}

/// A description that a block of YAML holds is summed without the line end after it.
///
/// Scenario: twenty-four skills whose descriptions are blocks of YAML of 500 characters each, written under `|`, which the parser hands over with a line end after each.
///
/// Expected behavior:
/// - nothing is found: the descriptions hold 3,000 tokens together, and the twenty-four line ends, which would make six tokens more, count for nothing.
#[test]
fn a_description_in_a_block_of_yaml_is_summed_without_its_line_end() {
    let guides: Vec<Guide> = (0..24)
        .map(|at| Guide {
            path: format!(".agents/skills/s{at:02}/SKILL.md"),
            kind: Kind::Index,
            text: format!(
                "---\nname: s{at:02}\ndescription: |\n  {}\n---\n",
                "d".repeat(500)
            ),
        })
        .collect();

    assert_eq!(printed(&guides), Vec::<String>::new());
}

/// A guide that is neither a card nor an index counts for nothing, and neither does a description that cannot be read.
///
/// Scenario: a reference and a pattern of 50,000 characters each; an index with no front matter; and an index whose description is a list.
///
/// Expected behavior:
/// - nothing is found.
#[test]
fn another_guide_and_a_description_that_cannot_be_read_count_for_nothing() {
    let big = "a".repeat(50_000);
    let guides = [
        Guide {
            path: ".agents/skills/x/references/r.md".to_owned(),
            kind: Kind::Reference,
            text: big.clone(),
        },
        Guide {
            path: ".agents/patterns/p.md".to_owned(),
            kind: Kind::Pattern,
            text: big.clone(),
        },
        Guide {
            path: ".agents/skills/x/SKILL.md".to_owned(),
            kind: Kind::Index,
            text: big,
        },
        Guide {
            path: ".agents/skills/y/SKILL.md".to_owned(),
            kind: Kind::Index,
            text: "---\nname: y\ndescription: [a, b]\n---\n".to_owned(),
        },
    ];

    assert_eq!(printed(&guides), Vec::<String>::new());
}
