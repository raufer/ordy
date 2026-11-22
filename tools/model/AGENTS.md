The reference model: the plainest reading of the specification, which every fast path is tested against.
A tool, outside the rows: it depends on nothing, and a crate depends on it in its tests alone.

## Rules

- **The pages come first:** [`graph.md`](../../docs/spec/graph.md), [`selector.md`](../../docs/spec/selector.md) and [`rules.md`](../../docs/spec/rules.md) state what the model reads, and each page's last section names the test of each statement, so that the model never answers what no page states.
- **A law is a property of an `Implementation`,** so that the model and every faster implementation are held by one text: a crate's tests implement the trait and run each law through `check`. Each law is seen to fail on an implementation wrong for it on purpose, in `src/laws/tests/wrong.rs`.
- **Only a law that held on a case that met its premise passes,** so that a range of seeds empty or reversed, a run that judged nothing, or a crash never reads as a pass: `Outcome` exits `0`, `1` or `2`, as the tool's contract does. Held by `src/laws/tests/harness.rs`.
- **Every answer is a set or a sorted list,** so that no answer depends on the order in which anything was given. Held by L8, in `src/laws/tests/laws.rs`.

## Commands

```sh
cargo nextest run -p model  # the model's tests, and every law on it and on its wrong implementations
```
