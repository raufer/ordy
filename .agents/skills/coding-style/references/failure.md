# Failure

How code says that something went wrong. Open this when you write code that can fail, return a refusal, add an error type, or reach for `unwrap`, an index or `unsafe`.

One principle stands under every rule here: **a failure is a value that its caller sees.** Nothing panics on input, nothing ends the process from inside, and nothing fails in silence.

## No panic that input can reach

**No panic that input can reach,** so that a caller is never left with a crash where it was owed an answer.

In Rust, `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`, an index and a slice of a string are each denied outside tests. Write the case that they would skip:

| In place of | Write |
|---|---|
| `value.unwrap()` | `let Some(value) = value else { … }`, and return what the missing case means |
| `list[0]` | `list.first()`, or `list.get(n)` |
| `&text[a..b]` | `text.get(a..b)`, or a split on a character |
| `unreachable!()` in an arm | a sum that has no such member: [`alternatives-as-a-closed-sum.md`](../../../patterns/alternatives-as-a-closed-sum.md) |
| a result that cannot matter | `let _ =`, under a comment that says why it cannot |

Exemplar: `run` in [`crates/faces/cli/src/describe/run.rs`](../../../../crates/faces/cli/src/describe/run.rs) meets two missing cases with `let … else`. No `name` is the description of the tree, and a name that no leaf has is a refusal. `escaping` in [`crates/formats/src/output/text.rs`](../../../../crates/formats/src/output/text.rs) drops one result, and says why it cannot fail.

Held by `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing` and `string_slice`. A test may panic: its failure is the panic.

## A refusal is data

**A call that is not answered with what was asked returns a refusal, as data,** so that a caller branches on its code and its reason, and every refusal is tested as a value. A refusal is no error that escapes, and no text of another form.

In Rust:

- A leaf returns an `Outcome`: `Outcome::Result`, or `Outcome::Refusal` with its `Refusal`.
- A `Refusal` is made by the constructor of its reason, such as `Refusal::unknown_name`, which takes the values of its details. So its message and its fix are the registry's own text.
- A reason that a leaf needs and the registry lacks is added to `formats` first: a member of `Reason`, its arm in each `match`, its constructor, and its row of the page.
- The exit status is the number of the exit class of the refusal's code. No leaf chooses a number.

Exemplar: `run` in [`crates/faces/cli/src/describe/run.rs`](../../../../crates/faces/cli/src/describe/run.rs), and the registry in [`crates/formats/src/output/reason.rs`](../../../../crates/formats/src/output/reason.rs).

Held by the census, for every refusal that a leaf lists: `refusals`, in [`crates/faces/cli/tests/it/census.rs`](../../../../crates/faces/cli/tests/it/census.rs), finds a stated command line that is not refused with its reason, its reason's code and its reason's keys. Nothing yet holds that a leaf returns no failure of another form.

## A fault is an error type

**In a crate of the product, what goes wrong for a reason that the caller did not ask for is an error type of its concept,** so that a caller can tell each condition from the others and act on it.

In Rust:

- One enum for the concept, each member named for its condition.
- Its `Display` says what happened and then what to do, as a message does: [`messages.md`](messages.md).
- A function that returns a `Result` says under `# Errors` when it fails.

Exemplar: `ReadError`, in [`crates/formats/src/output/read.rs`](../../../../crates/formats/src/output/read.rs), names the five ways a line is not read as an output.

**In the repository's own tool, a reader returns its fault as text, a sentence or a clause that its caller completes,** since a tool that failed is one line on standard error and exit `2`, and no caller acts on which condition it was. Where a caller does act on the condition, the tool has a type too.

Exemplars: the methods of `System`, in [`tools/xtask/src/system.rs`](../../../../tools/xtask/src/system.rs), return the system's reason as a text; `RunError`, in the same file, tells a program that was not found from one that could not start, since a stage treats the two apart.

Held by nothing yet.

## A failed tool is not a finding

**In the repository's own tool, a tool that failed is told apart from a finding,** so that a change is never blamed for a machine that is wrong, and a broken machine is never taken for a clean change.

In Rust: a stage returns an `Outcome`, which holds findings and tool failures side by side. A finding exits `1`, a failed tool alone `2`, and a finding outranks a failed tool. A program that cannot start, or that exits non-zero and reports nothing that reads as a finding, is a `ToolFailure`, with its fix.

Exemplar: `Tool::judge`, in [`tools/xtask/src/stages/tool.rs`](../../../../tools/xtask/src/stages/tool.rs).

Held by `a_missing_tool_alone_exits_two_and_names_the_tool` and `a_finding_and_a_broken_tool_exit_one_and_both_are_reported`, in [`tools/xtask/tests/verify/contract.rs`](../../../../tools/xtask/tests/verify/contract.rs).

## Only `main` ends the process

**Only `main` ends the process, by returning its status,** so that every other function returns to a caller that can test it.

In Rust: `main` returns an `ExitCode`, and nothing calls `std::process::exit`.

Exemplar: [`crates/hosts/importa/src/main.rs`](../../../../crates/hosts/importa/src/main.rs). Held by `exit`.

## No `unsafe`

**No `unsafe`,** so that the compiler holds what it can hold.

In Rust: `unsafe_code` is denied for every crate, and nothing lifts it today. It is denied and not forbidden, since a `forbid` could not be lifted for the one crate that will need an exception. `UNSAFE-001` refuses the word in a Rust file of a crate or a tool, in a doc test too, and any attribute that lowers the refusal: an `allow`, an `expect` or a `warn` of `unsafe_code`. An exception arrives with the crate that needs it, stated where [`crates/map.toml`](../../../../crates/map.toml) states what a crate is held to; for such a crate, `undocumented_unsafe_blocks` and `multiple_unsafe_ops_per_block` ask that each block states why it is sound and holds one operation.

Held by `unsafe_code`, of the workspace's lints, and by `UNSAFE-001`, in the stage `source`: `each_place_of_unsafe_and_each_suppression_in_another_form_is_one_finding`, in [`tools/xtask/tests/verify/source/forms.rs`](../../../../tools/xtask/tests/verify/source/forms.rs).
