Reads the syntax of Rust and Python texts with ast-grep, for every part that judges source.
A folder of `xtask`: the copies, the run of ast-grep, its matches, and each rule's text.

## Rules

- **Every part that reads source reads it here, and none starts ast-grep itself,** so that what one reader was taught holds for all. Nothing but review holds this.
- **ast-grep reads a copy of each text and never a file of the tree, under a configuration the tool writes, with the copies after `--` and in batches,** so that no comment, configuration, name or number of files that a change brings changes what is read. Held by `../../tests/verify/syntax/run.rs`, and by `../../tests/verify/known/reader.rs` and `known/copies.rs` for the batches.
- **Every text given owes an answer, and one with none is a failed tool for that text,** so that a file passed over never reads as nothing found; a text of white space alone owes none. Held by `../../tests/verify/syntax/run.rs`.
- **A rule's text has one home, `rust.rs` with the `rust/forms.rs` that it names, or `python.rs`,** so that two parts never read one fact two ways; a part names the rules it sends, and says beside its judgment what a match means and what the reader does not see.
- **What a match says is read from the text as the tree spells it,** at the place ast-grep gives in the copy, since a copy spells ast-grep's own word otherwise, at the same length. Held by `../../tests/verify/known/copies.rs`.

- **A run of ast-grep has no time limit:** nothing in the tool can end a program it has started, and ast-grep takes minutes over one file of hundreds of thousands of lines.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/^syntax::/)'  # the reader on the fake machine
```
