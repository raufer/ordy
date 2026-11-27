# A page

How a page of the specification is written. Open this before you add or change a statement, a row of a table or an example, before you say what is not promised, and before you start a page.

The exemplar is [`docs/spec/output.md`](../../../../docs/spec/output.md), the first page. Each rule below names the part of it to read.

## What a page states

**A page states what a caller can observe, in public words, and nothing of how it is made,** so that a reader of the repository needs nothing outside it, and the code stays free to change.

- **What a caller can observe:** what is printed, field by field, with each field's type, when it is present and what it means; the status the process exits with; which refusal wins when two could be given; each bound.
- **Not how it is made:** no type of the code, no function, no crate as the place of a behaviour. The exemplar says so of itself: the Rust crates that make the line are under what is not promised.
- **In the present tense, as a fact:** "Every call of `ordy` prints exactly one JSON object". A permission is written with "may": "A later release may add a field". A statement gives its reason in a clause where a reader needs it to apply the statement.
- **For one version:** the page's first paragraph says which version of the format it states.
- **Marked where it holds for this version's tree alone:** "In this version the commands of the tree give `0`, `2` and `3`." So a reader knows which statements a later command may widen.

Held by nothing yet.

## A statement

**A statement is one numbered sentence of a section, or one row of a table,** so that it is cited, held and removed alone.

- **A section has a number, and its statements theirs.** The second statement of section 8 is cited `8.2`.
- **A number names a section or a statement for good.** Pages and code cite it, so it never moves; a statement that stops being held keeps its number as [`a-change.md`](a-change.md#removing-a-promise) says. A section that a later change adds takes the number one past the page's highest, never one that a section has held, and stands just before the page's last two sections, so that what is not promised and what holds each statement still close the page. A page's section numbers therefore need not rise down the file: do not reorder them.
- **A table is for members that have the same parts:** the fields, the exit classes, the codes, the reasons. Each row is a statement.
- **One fact to a statement.** A sentence that states two is two statements, each with its own number.
- **A statement is one that a test can hold.** If you cannot name an input that would show it false, it states nothing: say what a caller would see.
- **A duty of the reader stands in bold,** as the two of section 3 do.

Held by nothing yet.

## A word

**A word of the product is defined where the page first uses it,** so that a word has one definition, and the page is where a reader finds it.

The word stands in bold in the sentence that defines it, as **refusal** does in statement 1.2 of the exemplar. From there on the page uses that word and no other for the thing. The hub that owns the word lists it in its `## Language` with the same meaning: [`a-change.md`](a-change.md#a-word) says how a word enters.

Held by nothing yet.

## An example

**An example line of a page is a golden,** so that an example cannot go stale.

- **Never type an example.** Add its case to the goldens, let the one test write the file, read the file against the page, and copy the line from it: [`cases-and-goldens.md`](../../writing-tests/references/cases-and-goldens.md#a-golden) of `writing-tests`.
- **Name the case in the test that ties the two.** `the_two_example_lines_of_the_page_are_the_goldens_of_their_cases`, in [`crates/faces/cli/tests/it/goldens.rs`](../../../../crates/faces/cli/tests/it/goldens.rs), reads the page itself and holds that it carries the golden line of each case it names, whole. It names two, `tree` and `unknown-name`. An example whose case it does not name is held by nothing: add the case's name there in the same change.

Held by that test, for the examples that it names.

## What is not promised

**What a page does not promise is said under its own heading,** so that a reader knows what a release may change, and silence is never taken for a promise.

Section 9 of the exemplar lists eight things, among them the rendering for a person, the wording of any message, the order of the fields, and that an object holds only the fields the page lists. When a statement touches something that a caller could take for a promise and that is none, the body says so where it stands, as statement 7.5 does of the rendering, and the heading gains its line.

Held by nothing yet.

## What holds each statement

**A page's last section names what holds each statement: the file of its test, or plainly that no test does,** so that a page never promises what nothing checks.

- **One row for each statement, or for each group that one file holds,** the file named by its path from the root.
- **Where no test holds a statement, the row says so,** in the exemplar's own words: "the code alone", or "no test: it is the rule for whoever changes the format".
- **Open the test before you write its row,** and ask whether it would fail if the statement were false: [`proving-a-check.md`](../../writing-tests/references/proving-a-check.md#a-named-test-is-opened) of `writing-tests`.
- **When you move or rename a test that a row names,** the row moves with it in the same change.

Held by nothing yet: no stage reads the section.

## Only the repository

**A page cites only what is in this repository,** so that every citation resolves, and the page can be read with nothing beside it.

A file is cited by its path from the root, as the exemplar cites the committed schema and the registry. A public standard is named by its name, as the exemplar names JSON and JSON Schema. A page cites no document, no discussion and no issue from outside, and defines what it needs in its own words.

Held by nothing yet.

## Starting a page

A page states one area, and its file is `docs/spec/<area>.md`. Its title is the area as a noun, "The output". Its first paragraph says what the page states, which version, and which section names what holds each statement. Its last two sections are what is not promised, and what holds each statement.

A page starts with the first statement that the code and a test hold, never as an outline of what is to come. The change that adds it adds its line to [`docs/AGENTS.md`](../../../../docs/AGENTS.md), where the pages are listed.
