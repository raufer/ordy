# The outside world as one value

Code that decides something is given everything it needs from outside, programs, files, variables and the clock, as one value. The real value is made once, in `main`, and every test passes a fake. The exemplar is the repository's own tool: [`tools/xtask/src/system.rs`](../../tools/xtask/src/system.rs), and the fake machine of [`tools/xtask/tests/verify/fake.rs`](../../tools/xtask/tests/verify/fake.rs).

## Without it

A function that starts a program, reads a file or asks the time in place can be tested only on a machine that has that program, that file and that hour. Its tests are slow, they differ from one machine to the next, and a failure does not repeat. A fake installed in a global slot mends the speed and nothing else: a test no longer shows what its subject reaches, and two tests that run at once share the slot.

## The three parts

**The trait says what the subject may ask, in the subject's own words.** `System` gives a stage what it may ask for, by kind: a program, run to its end; files and folders, to read, write, list, remove and lock, and a path asked whether it is a link and where it leads; what the tool itself was started with, a variable of its environment and its standard input; and the clock. It is what a stage needs, never a copy of the system's interface: `run` takes an `Invocation` and returns an `Output` or a `RunError`, and neither names a process handle.

**The real value is thin.** `OsSystem` holds no state and decides nothing. It translates: a program that was not found from one that could not start; a listing, sorted; a file that is already gone, removed. It is the one place of the tool that names the standard library's files, its programs, its environment and its clock.

**The fake answers from a table, and records what it was asked.** `Fake` answers each program by the first key that its command line contains, reads files from a list, and stands its clock still. `Fake::clean()` is the machine on which every tool is as pinned and finds nothing, and a test changes one answer at a time: `answering`, `with_file`, `in_git`, `with_var`. It keeps every command line it was given, so that a test asserts what was started and with which variables: `ran`, `lines`, `found`. A part's tests may keep a small fake of their own beside the shared one, where they need a machine that the shared one is not: the one of [`tools/xtask/tests/verify/python/disk.rs`](../../tools/xtask/tests/verify/python/disk.rs) holds files as a disk does.

## How the value arrives

It is a parameter, from the top to the bottom:

1. `main`, in [`tools/xtask/src/main.rs`](../../tools/xtask/src/main.rs), makes the one `OsSystem`, and hands it to `run` with the two streams to write to.
2. `run`, in [`tools/xtask/src/command.rs`](../../tools/xtask/src/command.rs), passes it to whatever reads the repository, and to `verify`.
3. Each stage is given it in `Stage::run`, as `&dyn System`, beside the `Context`.

Nothing keeps it in a static, and nothing makes a second one. A test calls the same `run` with a `Fake` and two buffers, so it runs the code that ships, from the command line's words to the exit.

## The rules

- **One value, never several.** A stage is given the machine, and not a clock, a file reader and a program starter apart. One value is one thing to pass and one thing to fake.
- **A need that the trait lacks is a method added to it,** with the fake's answer in the same change. It is never a call to the system in place.
- **The one place that touches the system says so.** `now` in `OsSystem` lifts the lint with `#[expect]` and its reason, and so does each fake that holds a clock of its own.
- **A program is described before it is started.** An `Invocation` is data: the program, its arguments, its folder, the variables it gains and the ones it starts without. So what a stage would start is asserted without starting it.
- **The subject is never faked.** The fake stands for the machine. The stage, the reader of the tool's output and the renderer are the real ones.

## The same pattern, where the world is only data

A face needs no trait, because what it takes from outside is a few values. `answer`, in [`crates/faces/cli/src/answer/run.rs`](../../crates/faces/cli/src/answer/run.rs), takes the tree, the words of the command line and the value of one variable. The host reads them from the process and passes them down, and a test of the face gives its own. [`decide-apart-from-apply.md`](decide-apart-from-apply.md) has the other half: what comes back is a value too.

In a context, the map gives this pattern a layer of its own: `ports` holds the traits that `application` calls and `infrastructure` implements, with an in-memory form of each, as [`crates/map.toml`](../../crates/map.toml) says. No port exists in the tree.

## What it buys

- No test of the tool starts a program, touches a file or reads the time, with two exceptions: the tests of the hooks' script, which start `sh`, as [the hooks' hub](../../tools/xtask/src/hook/AGENTS.md) says, and the tests that hold a committed file or folder to the code, which read it from the tree when they run. The whole of `cargo xtask verify` is run end to end in tests.
- A tool's real output, recorded once, is replayed as a case: [`cases-and-goldens.md`](../skills/writing-tests/references/cases-and-goldens.md).
- A stage that would start a test with a variable set is caught by asking the fake what each program found: `the_stages_that_run_tests_start_their_programs_without_the_variable`, in [`tools/xtask/tests/verify/rewrite.rs`](../../tools/xtask/tests/verify/rewrite.rs).

## What holds it

- `disallowed_methods`, whose list is in [`clippy.toml`](../../clippy.toml): the clock, sleep and the two standard streams are refused wherever they are called, and lifted in the one place.
- The fake of `tools/xtask/tests/verify/`: a stage that reached past `System` would touch the real machine in a test.
- Nothing yet refuses a call to the file system, to a program or to the environment in place. In `tools/xtask/src` each is named in `system.rs` alone, and `main.rs` reads the arguments.
