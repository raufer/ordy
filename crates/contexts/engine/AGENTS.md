The core context: it answers questions about one graph.
Its layers stand from `application` down to `domain`, and what each may depend on is stated in [`crates/map.toml`](../../map.toml).

## Map

<!-- begin generated map -->
- [`infrastructure/`](infrastructure/AGENTS.md): the driven side: what implements a trait of ports, one adapter for each supplier's crate or thing outside the process, and its only way in.
- [`domain/`](domain/AGENTS.md): the pure core: no file, no clock, no thread, no environment.
<!-- end generated map -->

## Language

Owns: no word.
