The map lint: holds every crate to `crates/map.toml`, by what its manifest declares and never by its source.
A folder of `xtask`: the stage `map`. The rule of the dependencies' policy stands here too, since both hold what a crate may depend on; its stage, `deny`, is `../stages/dependencies/`.

## Rules

- **The map lint judges a crate by its folder and the dependencies its manifest declares, never by its source,** so that what may depend on what is a fact of the manifests. `mod.rs` states what it reads and each id: `MAP-001`, `MAP-002`, `MAP-003`, `MAP-004`, `MAP-005`, `MAP-007` and `MAP-012`. Held by `../../tests/verify/map.rs`.
- **A map with a fault is a `[map]` finding, and no crate is judged by it,** so that a mistyped key never passes as no key. Held by the tests of `read.rs`, and by `../../tests/verify/map/stage.rs` for the crates left unjudged.
- **The map's sections keep its first comment's order: rows, contexts, layers, crates, tools,** so that each has one place. Held by `read/order.rs`.
- **Every crate and tool that the map names says what it holds, in a `says` that holds a word,** so that a behaviour's crate is found from the map alone: a section with no `says`, and a crate that a list names with no section, are each a `[map]` finding. A row that is one crate is said by its row, and its section states none. Held by the tests of `read.rs`.
- **The dependencies meet `deny.toml`, and no other file is the policy,** so that a licence, a source or a second way to a supplier's crate never enters in silence: the stage `deny` runs cargo-deny's licences, sources and bans offline, where a supplier's crate is one line of `[bans] deny`, and enters through the crates that the line names as its wrappers (`MAP-006`). It gives cargo-deny `deny.toml` by its path, and a `deny.toml` that is missing, is not TOML or is a folder is one `[deny]` finding. Held by `../../tests/verify/dependencies.rs` and `../../tests/verify/dependencies/policy.rs`, whose `the_stage_gives_cargo_deny_the_policy_by_its_path` holds the path.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/^(map|dependencies)::/)'  # the recorded cases of the map and of the dependencies
```

## Pointers

- [`mod.rs`](mod.rs), what the lint reads, and each id
- [`../stages/dependencies/deny.rs`](../stages/dependencies/deny.rs), the stage `deny`
