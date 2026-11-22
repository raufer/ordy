# Decide apart from apply

A function that decides returns what it decided, as a value, and does nothing else. One place applies the decision: it prints, writes a file, or ends the process. The pattern has two exemplars in the tree: a stage of the tool and `verify`, and a face and its host.

## Without it

A function that judges and prints in one breath can be tested only by catching what it printed. Two of them cannot run at once, since their lines would mix. Nothing can sort their findings together, drop a repeat, render them in another form, or work out one exit status, because by the time anyone could, the lines are out.

## In the tool: a stage decides, and `verify` alone prints and exits

| Step | Where | What comes back |
|---|---|---|
| does the change concern the stage? | `Stage::decide`, in [`tools/xtask/src/stage.rs`](../../tools/xtask/src/stage.rs) | a `Decision`: run, or skip with why |
| what did the stage find? | `Stage::run` | an `Outcome`: the findings and the tools that failed |
| what did the run find? | `judge`, in the same file | a `Report`: one outcome, sorted and without repeats, and a `Note` for each stage |
| print it, and give the exit | `verify`, in [`tools/xtask/src/command.rs`](../../tools/xtask/src/command.rs) | the findings on one stream, the notes and the failed tools on the other, and an `Exit` |
| end the process | `main`, in [`tools/xtask/src/main.rs`](../../tools/xtask/src/main.rs) | the status |

What this buys:

- **The stages run at once,** each on its own thread, since none of them writes.
- **A finding that two stages report is printed once:** `a_finding_that_two_stages_report_is_printed_once_and_counted_once`, in [`tools/xtask/tests/verify/contract.rs`](../../tools/xtask/tests/verify/contract.rs).
- **One finding has three forms,** text, JSON and GitHub's, made from the same fields in [`tools/xtask/src/render.rs`](../../tools/xtask/src/render.rs).
- **The exit is worked out once,** from the whole outcome: a finding outranks a failed tool.
- **A stage that did not run is a value too.** `Decision::Skip` carries its reason, and the reason becomes the stage's note, so that a skipped stage is never taken for one that passed.

The same split holds for the generated files. `cargo xtask gen --check` decides, and names a stale file; `cargo xtask gen` writes them, and `cargo xtask release` writes one of them too, the changelog, by the same writer. `verify` rewrites no file.

## In the product: a face adapts, and the host writes

| Step | Where | What comes back |
|---|---|---|
| run the leaf | a leaf's `run`, such as [`crates/faces/cli/src/describe/run.rs`](../../crates/faces/cli/src/describe/run.rs) | a `Ran`: the outcome, and the next actions |
| answer the command line | `answer`, in [`crates/faces/cli/src/answer/run.rs`](../../crates/faces/cli/src/answer/run.rs) | an `Answered`: the output, and the form that the caller asked for |
| what to write, where, and the status | `Answered::text`, `Answered::stream`, `Answered::exit` | a text, a `Stream`, a number |
| write it, and end the process | `main`, in [`crates/hosts/importa/src/main.rs`](../../crates/hosts/importa/src/main.rs) | the status |

The host decides nothing. It matches on the stream that the answer names, writes the text, and returns the status that the answer gives. The one thing it adds is what only the writer can know: that the write failed.

What this buys:

- **Every answer is tested as a value,** in both forms, with no process started: the goldens of [`crates/faces/cli/tests/it/goldens.rs`](../../crates/faces/cli/tests/it/goldens.rs).
- **The rendering for a person is made from the output alone,** so it can show no fact that the line lacks: `render`, in [`crates/faces/cli/src/human/render.rs`](../../crates/faces/cli/src/human/render.rs).
- **The host's tests are few,** and hold the process alone: [`crates/hosts/importa/tests/it/process.rs`](../../crates/hosts/importa/tests/it/process.rs).

## The rules

- **The value holds the whole decision.** Whoever applies it asks nothing more and chooses nothing: what to write, where, and the status are all in it.
- **One place applies each kind of effect.** One writer of the output, one place that ends the process, and one writer of each generated file, which `gen` calls and, for the changelog, `release` too.
- **What did not happen is said in the value,** with its reason, never left out.
- **The decision is tested as a value, and the applier at the edge.** Most tests call the function that decides. A few run the program.
- **A stream goes no further down than the one place that prints.** In the tool, `main` hands the two streams to `run`, so that a test hands it two buffers, and no stage is given one. A function that needs to say something returns it.

The map asks the same of a context's `domain`, in its own words: the pure core, with no file, no clock, no thread and no environment. No crate stands there yet; [`crates/map.toml`](../../crates/map.toml) states it.

## What holds it

- `print_stdout`, `print_stderr`, `dbg_macro` and `disallowed_methods` refuse a write to a standard stream anywhere but in a `main`, which lifts the last with its reason (OUT-001).
- `exit` refuses an end of the process anywhere at all: `main` returns its status.
- The tests of [`tools/xtask/tests/verify/contract.rs`](../../tools/xtask/tests/verify/contract.rs) hold the tool's exits and its one format; [`crates/faces/AGENTS.md`](../../crates/faces/AGENTS.md) and [`crates/hosts/AGENTS.md`](../../crates/hosts/AGENTS.md) state the two rows' rules.
- Nothing yet refuses a function that decides and also writes a file.
