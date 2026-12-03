How far one text is spelled from another.
A crate of the row `utils`, which depends on nothing of the workspace: `cli` and `graph` each find the known word nearest to what was written by it.

## Rules

- **A distance counts the insertions, the removals and the replacements of one character, the fewest of them,** so that a word one letter off is the nearest whichever letter it is. Held by the test of `src/tests.rs`.
- **What is near enough to offer, and how many are offered, is the caller's,** so that the crate holds no policy. No lint holds it.

## Commands

```sh
cargo nextest run -p ordy-spelling  # the distance between texts
```
