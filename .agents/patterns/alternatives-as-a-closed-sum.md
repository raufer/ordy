# Alternatives as a closed sum, matched in full

When a value is one of a known set of alternatives, it is a sum whose members are those alternatives, and every place that tells them apart names each one. A member added later then fails to compile wherever it is not handled. The exemplar is the published language: the codes, the exit classes and the reasons of [`crates/formats/src/output/`](../../crates/formats/src/output/mod.rs).

## Without it

- **A flag and two optional fields** can say four things, and two of them mean nothing: a result with an error, a refusal with neither.
- **A text compared in ten places** gains an eleventh alternative that nine of them have never heard of.
- **A wildcard arm** takes every member added later, in silence, with whatever the wildcard did.

## The parts

**One sum, each member with its meaning.** `Code` has six members, `ExitClass` seven and `Reason` four, in [`code.rs`](../../crates/formats/src/output/code.rs) and [`reason.rs`](../../crates/formats/src/output/reason.rs). Each member's doc comment says what it means.

**One list of every member, in the stated order.** Each of the three has an `ALL`, an array whose length is in its type. The tests and the generator go through it, so nothing lists the members a second time.

**Every property is a `match` in full.** A code's name, its meaning and its exit class; a reason's name, its code, its message, its fix and the keys of its details: each is a function that matches every member by name. There is no table beside the sum that could fall behind it.

**What each alternative carries lives in its member.** `Outcome` is `Result`, with the arguments and the result, or `Refusal`, with the arguments, if a leaf read any, and the refusal. The line's `ok` is written from which one it is, so a result with an error cannot be made: see `Output`, in [`line.rs`](../../crates/formats/src/output/line.rs).

**The spelling stays at the edge.** `name` gives the text that the line carries, and `named` reads it back, as an `Option`. Inside the code the value is the member, never its text.

## Matching

- **Name each member,** alone or joined with `|`. Never `_`, and never a binding that catches the rest.
- **Two sums matched together are matched as a pair, in full.** `Scope::refuses`, in [`tools/xtask/src/stage.rs`](../../tools/xtask/src/stage.rs), lists every pair of a scope and a kind; `Answered::stream`, in [`crates/faces/cli/src/answer/run.rs`](../../crates/faces/cli/src/answer/run.rs), every pair of a form and an outcome.
- **A sum from outside is matched in full too.** `object`, in [`crates/faces/cli/src/describe/leaf.rs`](../../crates/faces/cli/src/describe/leaf.rs), names all six kinds of a JSON value to say what the five that are no object become.
- **A choice between two is a sum of two, never a `bool` parameter.** `Form`, `Stream`, `Kind` and `Mode` each have two members, and a call that passes one says what it chose.

## Adding a member

For a reason, which is the sum that grows:

1. Its row enters the page first: [`docs/spec/output.md`](../../docs/spec/output.md), section 5.
2. Add the member to `Reason`, and to `ALL`, whose length rises by one.
3. Build. The compiler names each `match` that lacks the member: give it its code, its message, its fix and its keys.
4. Add its constructor to `Refusal`, in [`refusal.rs`](../../crates/formats/src/output/refusal.rs).
5. Run `cargo xtask gen`, which writes the registry as data.
6. Run the crate's tests. Those that write out every member fail until the member is in them: add it there by hand, from the page.
7. The leaf that gives the reason lists it, and states a command line that provokes it: [`crates/faces/cli/AGENTS.md`](../../crates/faces/cli/AGENTS.md).

[`crates/formats/AGENTS.md`](../../crates/formats/AGENTS.md) states the rules of the registry.

## Closed, and open at the edge

A sum is closed when nobody outside can add to it. Here the codes and the exit classes are closed for every reader, since another exit class would change what every script that reads the status sees. The reasons are closed in the code and may grow between versions, so a reader keeps a reason that it does not know, as text: `Refusal::reason` gives the name that the line carried, and `Refusal::known` the member, when this version has one. A reader that meets an unknown reason still has its code.

So the edge decides what an unknown alternative becomes, once, and says it in a type. Past the edge every `match` is full.

## What holds it

- The compiler refuses a `match` that lacks a member.
- `wildcard_enum_match_arm` and `match_wildcard_for_single_variants` refuse the wildcard that would hide one.
- `fn_params_excessive_bools`, whose threshold in [`clippy.toml`](../../clippy.toml) is none, refuses a `bool` parameter.
- The tests of [`crates/formats/src/output/tests/registry.rs`](../../crates/formats/src/output/tests/registry.rs) write out every member of the three sums against the page, and `each_constructor_gives_its_reason_s_code_texts_and_declared_keys` makes each reason's refusal by a `match` that the compiler holds whole.
