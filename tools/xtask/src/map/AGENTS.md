The map lint: holds every crate of the workspace to `crates/map.toml`, from what the manifests declare and never from a crate's source.
A folder of `xtask`: the stage `map`. The rule of the dependencies' policy stands here too, since both hold what a crate may depend on; its stage, `deny`, is `../stages/dependencies/`.

## Rules

- **The map lint judges a crate by its folder and the dependencies its manifest declares, never by its source,** so that what may depend on what is a fact of the manifests. `mod.rs` states what it reads and each id, `MAP-001` to `MAP-005`, `MAP-007` and `MAP-012`. Held by `../../tests/verify/map.rs`.
- **A map with a fault is a `[map]` finding, and no crate is judged by it,** so that a mistyped key never passes as no key. Held by the tests of `read.rs`, and by `../../tests/verify/map_stage.rs` for the crates left unjudged.
- **The dependencies meet `deny.toml`,** so that a licence, a source or a second way to a supplier's crate never enters in silence: the stage `deny` runs cargo-deny's licences, sources and bans offline, where a supplier's crate is one line of `[bans] deny`, wrapped by its one crate (`MAP-006`). Held by `../../tests/verify/dependencies.rs`.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/^(map|map_places|map_stage|dependencies)::/)'  # the recorded cases of the map and of the dependencies
```

## Pointers

- [`mod.rs`](mod.rs), what the lint reads, and each id
- [`../stages/dependencies/deny.rs`](../stages/dependencies/deny.rs), the stage `deny`
