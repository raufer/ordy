What every adapter of a port must do.
A crate of the engine's `ports` that only tests depend on: for each trait of `ports`, what a test says that the tree it prepared holds, and the checks that every adapter of the trait passes, the in-memory form among them.

## Rules

- **A check is a function named `assert_…` that panics where an adapter fails it, and its doc lists what it checks,** so that a test that calls it lists those outcomes as its own, as [`form.md`](../../../../../.agents/skills/writing-tests/references/form.md) asks. Held by nothing yet.
- **Each check is proved to bite:** a tree that lies in one way fails the check that holds that way, and a tree that does not lie passes every check, so that an adapter that passes is known to be held. Held by the eleven planted faults, the guard that both cases of bytes are met, and their control, in [`src/tree/tests.rs`](src/tree/tests.rs).
- **Every adapter is given the same two trees,** `Prepared::base` and `Prepared::head`, which differ by one change of each kind, with the one answer to what changed between them, so that every adapter is held to the same. Held by nothing yet.
- **Only tests depend on this crate.** Held by MAP-012.

## Commands

```sh
cargo nextest run -p importa-ports-suite  # the suite's own proof: each planted fault, and the control
```

## Pointers

- [`src/tree/checks.rs`](src/tree/checks.rs), each check and what it checks
- [`../ports/AGENTS.md`](../ports/AGENTS.md), the traits and their words
