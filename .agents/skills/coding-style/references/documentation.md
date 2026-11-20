# Doc comments and comments

What a `///`, a `//!` and a `//` say. Open this before you add a public item, write a doc comment, or write a comment.

## Every public item is documented

**Every public item is documented, and so is every crate,** so that a crate's surface is what its documentation shows.

In Rust:

- Every `pub` item carries a `///`: a function, a type, a field, a variant, a constant.
- Every file opens with its SPDX line, and then a `//!` whose first line says what the file holds.
- A private function carries a `///` too, as most of the tree's do. No lint asks for it.

Exemplar: [`crates/formats/src/output/refusal.rs`](../../../../crates/formats/src/output/refusal.rs).

Held by `missing_docs` and `missing_crate_level_docs`.

## The first line

**A doc comment's first line is one sentence, in the third person and the present tense,** so that a list of items reads as a list of facts.

- **A function** opens with what it does: "Returns", "Runs", "Finds", "Writes". It never opens with "This function" or with an imperative.
- **A type** opens with what it is, or with what it holds: "The answer to a line", "Holds one program to run".
- **A member of a sum** says the case, in a phrase or a sentence.
- **A constant** says what the value is, and where its meaning is stated when that is a page.

The first line says what the name cannot. A comment that repeats the signature in words says nothing: say the unit, the order, the case that returns nothing.

Exemplar: [`tools/xtask/src/system.rs`](../../../../tools/xtask/src/system.rs), from `Invocation` to `System`.

Held by nothing yet.

## The sections

| Section | When | What it says |
|---|---|---|
| `# Errors` | the function returns a `Result` | when it fails, in a sentence that names the error |
| `# Examples` | the item is where a reader starts: a crate's root, its one way in, a constructor | a use that runs, with its expected value asserted |

Clippy's `pedantic` group, which the workspace denies, asks for the first. An example is a test: the stage `doctest` runs it, so its expected value is exact, and it follows the rules of a test.

Exemplars: the `# Errors` of `System::run`, in [`tools/xtask/src/system.rs`](../../../../tools/xtask/src/system.rs); the `# Examples` of [`crates/formats/src/lib.rs`](../../../../crates/formats/src/lib.rs) and of `Finding::new`, in [`tools/xtask/src/finding.rs`](../../../../tools/xtask/src/finding.rs).

## Links

**A link in a doc comment resolves.** Name another item of the crate as an intra-doc link, in square brackets and backticks, so that a rename fails the build of the documentation. Name a file of the repository in backticks, by its path from the root. Write no bare address.

Held by `broken_intra_doc_links`, `private_intra_doc_links`, `bare_urls` and `redundant_explicit_links`, which the stage `rustdoc` reports.

## A comment says why

**A comment says why, and never what,** so that it stays true when the code beside it changes its shape.

Write a `//` where a reader would ask why the code is so: a case that looks forgotten and is not, a result that is dropped, a value that is read once. Say the reason in a full sentence. A manifest's comments follow the same rule.

A comment holds no history, no date, no name of a person, and no word of what the code used to do. It cites only what is in this repository.

Exemplars: the two comments of `OsSystem`, in [`tools/xtask/src/system.rs`](../../../../tools/xtask/src/system.rs), on an entry that cannot be read and on a value that is not Unicode; the comment above `publish = false`, in [`crates/faces/cli/Cargo.toml`](../../../../crates/faces/cli/Cargo.toml).

Held by nothing yet.
