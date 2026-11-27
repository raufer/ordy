---
name: writing-the-specification
description: "How a word and a behaviour enter the public specification before the code: the order of a change (the page, its cases, the code), the form of a page of docs/spec, what a page promises and what it says it does not, and how each statement names what holds it. Use when you plan a change to what a caller can observe, add or change a statement, a word, an example or a page under docs/spec, or find that the code and a page disagree."
---

# Writing the specification

How a word and a behaviour enter the public specification before the code. This file is an index: what to do before you change what a caller can observe, which reference to open, and each rule in one line with what holds it.

The specification is the pages of `docs/spec/`. Of its pages, [`docs/spec/output.md`](../../../docs/spec/output.md) is the exemplar: open it, and match it. [`docs/AGENTS.md`](../../../docs/AGENTS.md) states the rules of a page in one line each; this skill is their long form.

## Before you change what a caller can observe

1. **Ask whether a caller can observe it.** What a command prints, the status it exits with, a field, a word of the line, a bound: a page states each. How the code does it, no page states.
2. **Find the page of the area, and the statement.** A behaviour that no page states gains its statement first. A behaviour that a page states changes there first.
3. **Write the statement** in the page's form: one numbered sentence, or one row of a table, in the present tense: [`a-page.md`](references/a-page.md).
4. **Give each word its home.** A word that the statement brings is defined in the page, and listed in the `## Language` of the hub that owns it, in the same change: [`a-change.md`](references/a-change.md#a-word).
5. **Write its cases.** For each statement, a test that writes out the exact value the page gives; for an answer of the program, its golden. See them fail.
6. **Write the code,** until the cases pass.
7. **Name what holds it.** Add the statement to the page's last section, with the file of its test. Open the test first, and confirm that it would fail if the statement were false.
8. **Run `cargo xtask verify`.**

The eight steps are one change: a page never lands ahead of the test that holds it, and code never lands ahead of its statement.

## Which reference to open

| You are about to | Open |
|---|---|
| add or change a statement, a row of a table or an example; say what is not promised; start a page | [`a-page.md`](references/a-page.md) |
| change a behaviour; add a word; remove a promise; change a format's version | [`a-change.md`](references/a-change.md) |
| find that the code and a page disagree | [`a-change.md`](references/a-change.md#a-behaviour-and-its-page-change-together) |

## The rules, each in one line

[`a-page.md`](references/a-page.md):

| Rule | Held by |
|---|---|
| A page states what a caller can observe, and nothing of how it is made | nothing yet |
| A statement is one numbered sentence, or one row of a table | nothing yet |
| A word of the product is defined where the page first uses it | nothing yet |
| An example line of a page is a golden | `the_two_example_lines_of_the_page_are_the_goldens_of_their_cases`, for the examples that the test names |
| What a page does not promise is said under its own heading | nothing yet |
| A page's last section names what holds each statement | nothing yet |
| A page cites only what is in this repository | nothing yet |

[`a-change.md`](references/a-change.md):

| Rule | Held by |
|---|---|
| The order of every change is the page, its cases, then the code, in one change | nothing yet |
| A word enters the page first, and its hub's `## Language` in the same change | the fifth check of [`REVIEW.md`](../../../REVIEW.md), for the hub; nothing yet for the page |
| A behaviour and its page change together | the sixth check of [`REVIEW.md`](../../../REVIEW.md), where a page states the behaviour; nothing yet for a behaviour that no page states |
| A statement stops promising in the change that stops holding it, keeping its number as one line unless it is its section's last | nothing yet |
| A change that a reader of the older format would misread raises the format's version | `OUT-003`, which `cargo xtask gen` gives for each kind that a schema spells, held by `a_property_removed_is_a_break_named_by_its_place` and its neighbours; nothing for another meaning |
| The committed files of a format are what the code states | `each_committed_file_is_what_the_code_states_and_carries_the_version_in_its_name` |

## Pointers

- [`docs/spec/output.md`](../../../docs/spec/output.md), the exemplar
- [`docs/AGENTS.md`](../../../docs/AGENTS.md), the rules of a page and its three words: specification, page, statement
- [`crates/formats/AGENTS.md`](../../../crates/formats/AGENTS.md), the crate that holds the page on the output
- [`writing-tests`](../writing-tests/SKILL.md), how a statement's cases are written, and how a named test is opened
- [`the-command-line-for-agents.md`](../../patterns/the-command-line-for-agents.md), why the page on the output has the shape it has
- [`REVIEW.md`](../../../REVIEW.md), what a review reports of a published format
