Which tests a change owes: a selection, why each test is in it, and the policy that may only widen it.
A crate of the engine's `domain`. Of what its line names it holds the tests that a change owes by the graph, each with why and its chain, what pulls them, and the touched files that no test reaches; no policy, and nothing of a recording. It depends on `graph` alone, and its tests on the reference model.

## Rules

- **The tests owed are found by one walk, back from the starts on the base's graph, and are those of two whole walks, one on each graph,** so that a change costs one walk and misses no route of either side: before the first start of a route no file's edges differ (2.4 of [`docs/spec/impact.md`](../../../../../docs/spec/impact.md)). Held by `tests/it/drawn.rs`, on changes drawn at random, against the reference model's two walks.
- **A test's chain is the model's witness to the starts, then one hop more to a touched file where an edge that differs goes to one,** so that a chain is the same on every run and ends at what the change touches (2.5, 2.6). Held by `tests/it/drawn.rs` and by `tests/it/ends.rs`, a case for each end.
- **A file that may load any file is asked apart from the starts, after them,** so that a certain chain is never hidden by a file that only may load the change (2.7). Held by `tests/it/ends.rs`.
- **A selection says only what the graphs give: which run is owed, and what a file's bytes are, stay with whoever asks,** so that the crate reads no file and the decision is made in one place. Held by nothing yet.

## Language

Owns:

- **change**: two graphs aligned, the files touched and those that may load any file, `Change`.
- **differing**: a file that the change leaves alone and whose edges differ, a start as a touched one is.
- **reason**: why one test is owed, `Reason`: changed, or reached with how surely, in how many hops and from which start.
- **step**: a hop of a chain with the graph that holds it, `Step`.
- **selection**: the tests that a head owes against its bases, with the causes and the untested files, `Selection`.

Reads from below: graph, base, head, alignment, difference, edge, certain, possible, point, hop word, mechanism, route, witness and test module, as [`graph`](../graph/AGENTS.md) defines them.

Reads from the specification: touches, start, owed, chain, cause, untested and may load any file, as [`docs/spec/impact.md`](../../../../../docs/spec/impact.md) defines them.

Never says: rule, breach, verdict; a run of a suite; a test runner's name.

## Commands

```sh
cargo nextest run -p ordy-impact  # the selection against the model's, and a case for each end
cargo test --doc -p ordy-impact  # the doc example
```

## Pointers

- [`docs/spec/impact.md`](../../../../../docs/spec/impact.md): what a change touches, its starts, its chains and what is not promised
- [`tools/model/AGENTS.md`](../../../../../tools/model/AGENTS.md), the reference model and its laws
