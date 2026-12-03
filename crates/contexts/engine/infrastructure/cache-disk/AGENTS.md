The cache on disk: what is kept by its key, and the frozen graph's file mapped into memory.
An adapter of the engine's `infrastructure`. It holds what a run kept of a tree's facts today: `DiskCaches` gives the cache of a tree's place from one pack for each tree, in the folder that `folder` finds from the variables that a host reads; the frozen graph's file arrives beside it. Its words are the engine's, in [the context's hub](../../AGENTS.md).

## Rules

- **What cannot be read is read as nothing kept, and a write that fails refuses nothing,** so that a cache changes a run's cost and never its answer: a pack of another major, cut short, with a byte changed or out of order is no pack. Held by [`src/cache/tests.rs`](src/cache/tests.rs) and by [`tests/it/suite.rs`](tests/it/suite.rs), with a pack damaged three ways and a folder closed to writing.
- **A pack is found by its repository, then by its tree, and a tree with no pack starts from its repository's newest, by content id alone;** no pack is read for another repository. Held by `the_caches_on_disk_keep_each_place_apart`.
- **A stamp is trusted only where its file was changed before the run that kept it began,** so that a file written again within one tick of the clock is read anew. Held by `a_stamp_changed_as_late_as_its_run_began_is_not_trusted`.
- **A file is written whole, beside its place and renamed over it,** so that a reader finds the old whole or the new whole, and two runs at once each write a whole pack. Held by nothing yet.
- **It reads no variable of the process and no clock:** a host gives it the folder and the time at which the run began. Held by the tests, which give both.

## Commands

```sh
cargo nextest run -p ordy-cache-disk  # the pack's codec, the suite of the cache, the folder and the prune
cargo test --doc -p ordy-cache-disk  # the example of the folder
```

## Pointers

- [`../../ports/ports/AGENTS.md`](../../ports/ports/AGENTS.md), the trait that it implements
