// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `GUIDE-004` holds of a skill's front matter, of the sizes of the
//! guides that are no hub, and of the references that an index links.

use super::{findings, sizes};
use crate::stages::guides::roster::{self, Guide, Kind};
use crate::stages::guides::tree::Tree;

/// The index of the skill `x`, from the top.
const INDEX: &str = ".agents/skills/x/SKILL.md";

/// How a front matter is written, as each fix says it.
const FORM: &str = "Open the index with a `---` line, `name: <the folder's name>`, `description: \"<what the skill covers>. Use when <what the reader is about to do>.\"` and a `---` line.";

/// A guide at `path`, of the kind that its place gives it.
fn guide(path: &str, text: &str) -> Guide {
    Guide {
        path: path.to_owned(),
        kind: roster::kind(path).unwrap_or(Kind::Hub),
        text: text.to_owned(),
    }
}

/// An index whose front matter is `front`, the lines between its `---` lines.
fn index(front: &str) -> Guide {
    guide(INDEX, &format!("---\n{front}\n---\n\n# X\n"))
}

/// The lines that `GUIDE-004` prints for `guides`, in a tree that holds them and `others`.
fn printed(guides: &[Guide], others: &[&str]) -> Vec<String> {
    let tree = Tree {
        entries: guides
            .iter()
            .map(|guide| guide.path.clone())
            .chain(others.iter().map(|path| (*path).to_owned()))
            .collect(),
        ..Tree::default()
    };
    let mut lines: Vec<String> = findings(&tree, guides)
        .iter()
        .map(ToString::to_string)
        .collect();
    lines.sort();
    lines
}

/// What each line says, between its place and its fix.
fn said(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .filter_map(|line| line.split_once(": ").map(|(_, rest)| rest))
        .filter_map(|rest| rest.split(" — fix: ").next())
        .collect()
}

/// A skill in its form, with its reference linked, a pattern and a rule card inside their sizes, gives nothing.
///
/// Scenario: the skill `x`: an index whose front matter names it and describes it with a `Use when` cue, and which links its one reference; that reference; a pattern; and a rule card.
///
/// Expected behavior:
/// - nothing is found.
#[test]
fn a_skill_in_its_form_with_its_reference_linked_gives_nothing() {
    let guides = [
        guide(
            INDEX,
            "---\nname: x\ndescription: \"What it covers. Use when you write one.\"\n---\n\n# X\n\nOpen [the form](references/form.md).\n",
        ),
        guide(".agents/skills/x/references/form.md", "# The form\n"),
        guide(".agents/patterns/one-value.md", "# A pattern\n"),
        guide(".claude/rules/landing.md", "# Landing\n"),
    ];

    assert_eq!(printed(&guides, &[]), Vec::<String>::new());
}

/// A folder of the skills that holds anything and no index is a finding at the index it lacks.
///
/// Scenario: the folder of the skill `y` holds a script and no `SKILL.md`.
///
/// Expected behavior:
/// - one finding at the first line of the index that is not there, which names the skill and says how an index opens.
#[test]
fn a_skill_with_no_index_is_a_finding_at_the_index_it_lacks() {
    assert_eq!(
        printed(&[], &[".agents/skills/y", ".agents/skills/y/run.sh"]),
        [format!(
            "[GUIDE-004] .agents/skills/y/SKILL.md:1: The skill `y` has no index: its folder holds no `SKILL.md`, which is the file that a harness lists a skill by. — fix: Write `.agents/skills/y/SKILL.md`, or remove the folder. {FORM}"
        )]
    );
}

/// An index that does not open with front matter, or whose front matter is no mapping, is a finding.
///
/// Scenario: six indexes: one that opens with a heading; one whose front matter is never closed; one whose front matter starts on the second line; one whose front matter a line of `...` closes, as YAML ends a document and no harness ends a front matter; one whose front matter is no YAML; and one whose front matter is a list.
///
/// Expected behavior:
/// - the first four do not open with their front matter;
/// - the last two hold front matter that does not read as a mapping;
/// - each finding stands at line 1, with the form as its fix.
#[test]
fn an_index_with_no_front_matter_or_one_that_is_no_mapping_is_a_finding() {
    let missing = "The index does not open with its front matter: its first line is no `---` that a later `---` line closes.";
    let unread = "The front matter does not read as YAML that maps keys to values.";
    for (text, wanted) in [
        ("# X\n\nname: x\n", missing),
        (
            "---\nname: x\ndescription: \"Use when y.\"\n\n# X\n",
            missing,
        ),
        (
            "\n---\nname: x\ndescription: \"Use when y.\"\n---\n",
            missing,
        ),
        (
            "---\nname: x\ndescription: \"Use when y.\"\n...\n\n# X\n",
            missing,
        ),
        ("---\nname: [x\n---\n\n# X\n", unread),
        ("---\n- name\n- description\n---\n\n# X\n", unread),
    ] {
        assert_eq!(
            printed(&[guide(INDEX, text)], &[]),
            [format!("[GUIDE-004] {INDEX}:1: {wanted} — fix: {FORM}")],
            "{text}"
        );
    }
}

/// The name is a text equal to the skill's folder.
///
/// Scenario: five front matters, each with a description in its form: no `name`; a `name` that YAML reads as a number; a `name` that is a list; a `name` of another skill; and a `name` as long as the folder's that is another word.
///
/// Expected behavior:
/// - the first holds no `name`;
/// - the second and the third hold a `name` that is no text: the fix of the number says to write the name in quotes, and the fix of the list is the form;
/// - the fourth and the fifth name another skill than their folder, and the fix gives the line to write.
#[test]
fn the_name_is_a_text_equal_to_the_skill_s_folder() {
    let description = "description: \"Use when y.\"";
    let one = |front: String| printed(&[index(&front)], &[]);

    assert_eq!(
        said(&one(description.to_owned())),
        ["The front matter holds no `name`."]
    );
    assert_eq!(
        one(format!("name: 12\n{description}")),
        [format!(
            "[GUIDE-004] {INDEX}:1: The front matter's `name` is no text. — fix: Write the name in quotes, `name: \"x\"`, so that YAML reads a text."
        )]
    );
    assert_eq!(
        one(format!("name: [x]\n{description}")),
        [format!(
            "[GUIDE-004] {INDEX}:1: The front matter's `name` is no text. — fix: {FORM}"
        )]
    );
    assert_eq!(
        one(format!("name: other\n{description}")),
        [format!(
            "[GUIDE-004] {INDEX}:1: The front matter names the skill `other`, and its folder is `x`. — fix: Write `name: x`, or rename the folder."
        )]
    );
    assert_eq!(
        said(&one(format!("name: y\n{description}"))),
        ["The front matter names the skill `y`, and its folder is `x`."]
    );
}

/// The description is a text of at most 500 characters that holds `Use when`.
///
/// Scenario: seven front matters, each with its name: no `description`; one that is a list; one of 500 characters with its cue; one of 501; one of 500 characters of two bytes each; one with no cue; and one whose cue is in small letters.
///
/// Expected behavior:
/// - the first holds no `description`, and the second one that is no text;
/// - 500 characters give nothing, whatever their bytes, and 501 are a finding that names both numbers;
/// - a description with no `Use when`, in that very case, is a finding with the sentence to write.
#[test]
fn the_description_is_a_text_of_at_most_500_characters_with_its_cue() {
    let one = |description: &str| printed(&[index(&format!("name: x\n{description}"))], &[]);
    let cue = "Use when y.";
    let long = |letter: &str, length: usize| {
        format!(
            "description: \"{}{cue}\"",
            letter.repeat(length - cue.chars().count())
        )
    };

    assert_eq!(
        said(&printed(&[index("name: x")], &[])),
        ["The front matter holds no `description`."]
    );
    assert_eq!(
        said(&one("description: [a, b]")),
        ["The front matter's `description` is no text."]
    );
    assert_eq!(one(&long("a", 500)), Vec::<String>::new());
    assert_eq!(one(&long("é", 500)), Vec::<String>::new());
    assert_eq!(
        one(&long("a", 501)),
        [format!(
            "[GUIDE-004] {INDEX}:1: The description holds 501 characters, and a skill's description holds 500 at most. — fix: Shorten it to what the skill covers and when to open it: the index says the rest."
        )]
    );
    let no_cue = format!(
        "[GUIDE-004] {INDEX}:1: The description holds no `Use when`, the cue that says when to open the skill. — fix: End the description with a sentence that opens `Use when` and says what the reader is about to do."
    );
    assert_eq!(one("description: \"What it covers.\""), [no_cue.as_str()]);
    assert_eq!(
        one("description: \"What it covers. use when y.\""),
        [no_cue.as_str()]
    );
}

/// A description is counted without the line end that a block of YAML adds after it.
///
/// Scenario: two front matters whose description is a block of YAML, written under `|` on a line of its own: one of 500 characters with its cue, and one of 501.
///
/// Expected behavior:
/// - the 500 characters give nothing, though the parser of YAML hands them over with a line end after them;
/// - the 501 are a finding that names 501, and no more.
#[test]
fn a_description_is_counted_without_the_line_end_that_a_block_of_yaml_adds() {
    let block = |length: usize| {
        let cue = "Use when y.";
        let text = format!("{}{cue}", "a".repeat(length - cue.chars().count()));
        printed(&[index(&format!("name: x\ndescription: |\n  {text}"))], &[])
    };

    assert_eq!(block(500), Vec::<String>::new());
    assert_eq!(
        said(&block(501)),
        ["The description holds 501 characters, and a skill's description holds 500 at most."]
    );
}

/// Raw HTML is a finding in an index, a reference, a pattern and a rule card: a block of it, a tag inside a line, and a comment.
///
/// Scenario: the skill `x`, whose index holds a block of raw HTML and links its reference; the reference, with a tag inside a line of prose; a pattern that holds a comment and, in a code span and in a fenced block, a tag that is only shown; and a rule card that holds a marker of a hub's generated map.
///
/// Expected behavior:
/// - four findings, one in each guide, each at the line of its HTML, with the fix to write the line as Markdown, and a code name with angle brackets in a code span;
/// - the tag in a code span and the tag in a fenced block give none.
#[test]
fn raw_html_is_a_finding_in_each_guide_that_is_no_hub() {
    let reference = ".agents/skills/x/references/a.md";
    let pattern = ".agents/patterns/one-value.md";
    let card = ".claude/rules/landing.md";
    let guides = [
        guide(
            INDEX,
            "---\nname: x\ndescription: \"Use when y.\"\n---\n\n# X\n\n<p>Read [a](references/a.md).</p>\n\nRead [a](references/a.md).\n",
        ),
        guide(reference, "# A\n\nA line with a <b>bold</b> word.\n"),
        guide(
            pattern,
            "# P\n\n<!-- a note -->\n\nThe tag `<br>` is shown.\n\n```text\n<p>shown</p>\n```\n",
        ),
        guide(card, "# C\n\n<!-- begin generated map -->\n"),
    ];

    let told = "The guide holds raw HTML, and a guide is Markdown, so that an agent and the lints read every line of it as it is written. — fix: Write the line as Markdown, or remove it; a code name that holds angle brackets, such as `Option<String>`, is written in a code span.";
    assert_eq!(
        printed(&guides, &[]),
        [
            format!("[GUIDE-004] {pattern}:3: {told}"),
            format!("[GUIDE-004] {INDEX}:8: {told}"),
            format!("[GUIDE-004] {reference}:3: {told}"),
            format!("[GUIDE-004] {card}:3: {told}"),
        ]
    );
}

/// The front matter holds no key beside its two, and each other key is a finding.
///
/// Scenario: a front matter in its form with two more keys, `globs` and `license`.
///
/// Expected behavior:
/// - each of the two keys is one finding, which names it and the two keys that a front matter holds.
#[test]
fn the_front_matter_holds_no_key_beside_its_two() {
    let lines = printed(
        &[index(
            "name: x\ndescription: \"Use when y.\"\nglobs: \"*.rs\"\nlicense: MIT",
        )],
        &[],
    );

    assert_eq!(
        lines,
        [
            format!(
                "[GUIDE-004] {INDEX}:1: The front matter holds the key `globs`, and a skill's front matter holds `name` and `description` alone. — fix: Remove the key: what it says belongs to the index's text."
            ),
            format!(
                "[GUIDE-004] {INDEX}:1: The front matter holds the key `license`, and a skill's front matter holds `name` and `description` alone. — fix: Remove the key: what it says belongs to the index's text."
            ),
        ]
    );
}

/// The front matter is read as YAML reads it, in each way of writing a text.
///
/// Scenario: four front matters in their form: a description in single quotes; one with no quotes; one folded over two lines after `>-`; and one whose keys stand in the other order, with a comment between them. A fifth writes its cue only in a comment. A sixth is the index of a skill whose folder is named `on`, a word that an older YAML reads as a boolean.
///
/// Expected behavior:
/// - each of the four gives nothing;
/// - the fifth holds no `Use when`, since a comment is no part of the description;
/// - the sixth gives nothing: its name is the text `on`.
#[test]
fn the_front_matter_is_read_as_yaml_reads_it() {
    for front in [
        "name: x\ndescription: 'What it covers. Use when y.'",
        "name: x\ndescription: What it covers. Use when y.",
        "name: x\ndescription: >-\n  What it covers.\n  Use when y.",
        "description: \"Use when y.\"\n# the skill's name\nname: \"x\"",
    ] {
        assert_eq!(
            printed(&[index(front)], &[]),
            Vec::<String>::new(),
            "{front}"
        );
    }
    assert_eq!(
        said(&printed(
            &[index(
                "name: x\ndescription: \"What it covers.\" # Use when y."
            )],
            &[]
        )),
        ["The description holds no `Use when`, the cue that says when to open the skill."]
    );
    let on = guide(
        ".agents/skills/on/SKILL.md",
        "---\nname: on\ndescription: \"Use when y.\"\n---\n",
    );
    assert_eq!(printed(&[on], &[]), Vec::<String>::new());
}

/// Each kind of guide holds its lines and its tokens, at both ends of each allowance.
///
/// Scenario: for an index, a reference, a pattern and a rule card: a file of exactly the lines that its kind holds, and one of a line more; and, for the first three, a file of exactly the tokens that its kind holds, and one of a character more. The index has its front matter and the reference is linked from it, so that nothing else is found.
///
/// Expected behavior:
/// - a file at its allowance gives nothing;
/// - a file a line past it is a finding at the first line past it, which names the lines held and allowed;
/// - a file a character past its tokens is a finding at line 1, which names the tokens held and allowed;
/// - a rule card holds 30 lines and has no tokens of its own, a hub has no sizes here.
#[test]
fn each_kind_of_guide_holds_its_lines_and_its_tokens_at_both_ends() {
    let front = "---\nname: x\ndescription: \"Use when y.\"\n---\n[r](references/r.md)\n";
    let reference = ".agents/skills/x/references/r.md";
    let lines_of = |path: &str, head: &str, lines: usize| {
        let filler = "\n".repeat(lines - head.lines().count());
        guide(path, &format!("{head}{filler}"))
    };
    let tokens_of = |path: &str, head: &str, tokens: usize, more: usize| {
        let filler = "a".repeat(tokens * 4 + more - head.chars().count());
        guide(path, &format!("{head}{filler}"))
    };
    let with = |subject: Guide| {
        let mut guides = vec![subject];
        if !guides.iter().any(|guide| guide.path == INDEX) {
            guides.push(guide(INDEX, front));
        }
        if !guides.iter().any(|guide| guide.path == reference) {
            guides.push(guide(reference, "r\n"));
        }
        printed(&guides, &[])
    };
    let pattern = ".agents/patterns/p.md";
    let card = ".claude/rules/c.md";

    for (path, head, lines, name) in [
        (INDEX, front, 300, "a skill's index"),
        (reference, "", 500, "a reference"),
        (pattern, "", 500, "a pattern"),
        (card, "", 30, "a rule card"),
    ] {
        assert_eq!(
            with(lines_of(path, head, lines)),
            Vec::<String>::new(),
            "{path}"
        );
        assert_eq!(
            said(&with(lines_of(path, head, lines + 1))),
            [format!(
                "The file holds {} lines, and {name} holds {lines} at most.",
                lines + 1
            )],
            "{path}"
        );
    }
    for (path, head, tokens, shown, name) in [
        (INDEX, front, 5_000, ("5,001", "5,000"), "a skill's index"),
        (reference, "", 8_000, ("8,001", "8,000"), "a reference"),
        (pattern, "", 8_000, ("8,001", "8,000"), "a pattern"),
    ] {
        assert_eq!(
            with(tokens_of(path, head, tokens, 0)),
            Vec::<String>::new(),
            "{path}"
        );
        assert_eq!(
            with(tokens_of(path, head, tokens, 1)),
            [format!(
                "[GUIDE-004] {path}:1: The file holds {} tokens, four characters each, and {name} holds {} at most. — fix: {}",
                shown.0,
                shown.1,
                if path == INDEX {
                    "Move a part of it to a reference of its own, and link that from the index."
                } else {
                    "Split it by subject, each part a file of its own that its index links."
                }
            )],
            "{path}"
        );
    }
    assert_eq!(with(tokens_of(card, "", 9_000, 0)), Vec::<String>::new());
    assert_eq!(sizes(Kind::Card), Some((30, None, "a rule card")));
    assert_eq!(sizes(Kind::Hub), None);
}

/// A reference is linked from its index when a link that the index renders leads to it.
///
/// Scenario: the skill `x` holds four references: one that its index links by a path beside it, one linked with `./` and an anchor, one linked from the top, and one that it does not link; a fifth file, directly in the skill's folder, is named by a link definition that no link uses; and the index of the skill `z` links the fourth reference of `x`.
///
/// Expected behavior:
/// - the three linked references give nothing;
/// - the fourth, which only another skill's index links, and the fifth, which only an unused definition names, are each a finding at the reference, which names the index of `x`.
#[test]
fn a_reference_is_linked_from_its_index_when_a_rendered_link_leads_to_it() {
    let front = "---\nname: x\ndescription: \"Use when y.\"\n---\n";
    let guides = [
        guide(
            INDEX,
            &format!(
                "{front}[a](references/a.md), [b](./references/b.md#part), [c](/.agents/skills/x/references/c.md).\n\n[unused]: notes.md\n"
            ),
        ),
        guide(".agents/skills/x/references/a.md", "a\n"),
        guide(".agents/skills/x/references/b.md", "b\n"),
        guide(".agents/skills/x/references/c.md", "c\n"),
        guide(".agents/skills/x/references/d.md", "d\n"),
        guide(".agents/skills/x/notes.md", "notes\n"),
        guide(
            ".agents/skills/z/SKILL.md",
            "---\nname: z\ndescription: \"Use when y.\"\n---\n[d](../x/references/d.md)\n",
        ),
    ];

    let unlinked = |path: &str| {
        format!(
            "[GUIDE-004] {path}:1: No link of the skill's index, `{INDEX}`, leads to this reference, so a reader of the skill never learns of it. — fix: Link it from the index, where the index says when to open it, or remove the file."
        )
    };
    assert_eq!(
        printed(&guides, &[]),
        [
            unlinked(".agents/skills/x/notes.md"),
            unlinked(".agents/skills/x/references/d.md"),
        ]
    );
}

/// Front matter whose text in quotes goes on at the margin, or after a tab, does not read.
///
/// Scenario: three indexes whose description stands in double quotes over two lines: the second line opens at the margin, where the keys stand; it opens with a tab; and it opens two spaces in.
///
/// Expected behavior:
/// - the first two hold front matter that does not read as a mapping: one finding each, at line 1, with the form as its fix;
/// - the third gives nothing.
#[test]
fn front_matter_whose_quoted_text_goes_on_at_the_margin_or_after_a_tab_does_not_read() {
    let index = |second: &str| {
        format!("---\nname: x\ndescription: \"It covers y.\n{second}Use when z.\"\n---\n\n# X\n")
    };
    let unread = "The front matter does not read as YAML that maps keys to values.";
    for second in ["", "\t"] {
        assert_eq!(
            printed(&[guide(INDEX, &index(second))], &[]),
            [format!("[GUIDE-004] {INDEX}:1: {unread} — fix: {FORM}")],
            "{second:?}"
        );
    }
    assert_eq!(printed(&[guide(INDEX, &index("  "))], &[]), [""; 0]);
}
