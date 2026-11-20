# Messages

What the code says to a person or an agent: a finding of the tool, a refusal of the program, a note, an error's text. Open this before you write any of them.

## What happened, then what to do

**A message says what happened, and its fix what to do, each in full sentences,** so that it needs nothing beside it: no search, no second run, no reading of the source.

- **The message states a fact:** what is the case, where, and what it led to. It names the thing itself: the crate, the list, the key, the number.
- **The fix is an instruction that can be carried out as it is written.** It names the command to run, the line to remove, the value to set. Where two ways are right, it gives both.
- **A fix never repeats its message,** and a message never holds its fix.
- **Each is one or more full sentences:** a capital, a full stop, no fragment, and no label such as "Error:" before it.

One finding of the tool, as [`tools/xtask/tests/verify/gen.rs`](../../../../tools/xtask/tests/verify/gen.rs) holds it:

```text
[gen] crates/formats/schemas/output.v1.json:1: The file is not what the generator `formats` writes from the sources as they stand. — fix: Run `cargo xtask gen`, and commit what it writes.
```

One refusal of the program, from [`crates/formats/src/output/reason.rs`](../../../../crates/formats/src/output/reason.rs): the message "No leaf of the tree has the path that was asked about.", and the fix "Ask about a path of the tree: the next actions describe the nearest leaf and list every leaf."

## Identifiers in backticks

**An identifier stands in backticks, and what varies is named exactly,** so that a reader can copy it.

A path, a command, a key, a crate's word, a variable and a value that was given are identifiers. A quantity is a number. A path is written from the repository's root, with `/` between its parts.

## The words a message never says

**A message never says "please", "sorry", "illegal", "bad", "soon", "new" or "currently".** It states a fact and an instruction: it does not ask, apologise, judge or date itself.

A message uses the words of the hub that owns it. A finding of the tool speaks of a lint, a finding and a stage, as [`tools/xtask/AGENTS.md`](../../../../tools/xtask/AGENTS.md) lists them; a refusal speaks of a command, a leaf and an option, as [`crates/faces/AGENTS.md`](../../../../crates/faces/AGENTS.md) and [`crates/formats/AGENTS.md`](../../../../crates/formats/AGENTS.md) do. A word that a hub lists under Never says is not in a message of its part.

## A finding of the tool

**A finding is one line of one shape, `[LINT-ID] path:line: what — fix: how`,** so that people, agents and tools read one form.

In Rust:

- A finding is made by `Finding::new`, which takes the lint's id, the path, the line, the message and the fix, and makes each text a full sentence. No stage formats a line by hand.
- A lint of an outside tool carries that tool's own code as its id.
- A tool that failed is a `ToolFailure`, with the same two parts, and prints on standard error.
- A note is a line on standard error that begins `note: `. It moves no exit code. A stage that did not run says so in its note, with why.

Exemplar: [`tools/xtask/src/finding.rs`](../../../../tools/xtask/src/finding.rs), and the messages of [`tools/xtask/src/stages/reuse.rs`](../../../../tools/xtask/src/stages/reuse.rs).

Held by `a_finding_prints_in_the_one_format` and `a_sentence_gains_a_capital_and_a_full_stop_and_loses_line_breaks`, in `tools/xtask/src/finding.rs`, for the shape. Nothing yet holds the wording of a finding.

## A refusal of the program

**A refusal's message and its fix are the registry's text, and every value that varies is in its details,** so that a program branches on the code, the reason and the keys, and never reads a message for a value.

In Rust: the message and the fix of a reason are constants, `Reason::message` and `Reason::fix`. What was given, such as a name or an option, is a key of `Reason::details`, which the constructor fills. So no message is built with `format!`.

Exemplar: [`crates/formats/src/output/reason.rs`](../../../../crates/formats/src/output/reason.rs).

Held by `every_text_of_the_registry_is_a_full_sentence_and_no_fix_repeats_its_message`, in [`crates/formats/src/output/tests/registry.rs`](../../../../crates/formats/src/output/tests/registry.rs), which also refuses the seven words above; and by `each_constructor_gives_its_reason_s_code_texts_and_declared_keys`, in the same file.

## An error's text

**An error type's text says what happened and then what to do, as a message does.**

Exemplar: the `Display` of `ReadError`, in [`crates/formats/src/output/read.rs`](../../../../crates/formats/src/output/read.rs). For a version that the reader does not know it names the version that the line states and the one that it reads, and then says which reader to use.

Held by `a_reader_refuses_a_format_version_that_it_does_not_know` and `a_reader_reads_a_line_that_nests_64_levels_and_refuses_one_that_nests_65`, in [`crates/formats/src/output/tests/read.rs`](../../../../crates/formats/src/output/tests/read.rs), for those two texts.
