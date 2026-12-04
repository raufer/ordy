The cache on disk: what is kept by its key, and the frozen graph's file.
An adapter of the engine's `infrastructure`. It holds what a run kept of a tree: `DiskCaches` gives the cache of a tree's place from one pack for each tree, in the folder that `folder` finds from the variables that a host reads, and keeps beside it the tree's graph and its folders' memory, `<tree>.folders`. Its words are the engine's, in [the context's hub](../../AGENTS.md).

## Rules

- **What cannot be read is read as nothing kept, and a write that fails refuses nothing,** so that a cache changes a run's cost and never its answer: a pack of another major, cut short, with a byte changed or out of order is no pack. Held by [`src/cache/tests.rs`](src/cache/tests.rs) and by [`tests/it/suite.rs`](tests/it/suite.rs).
- **A pack is found by its repository, then by its tree, and a tree with no pack starts from its repository's newest, by content id alone;** no pack is read for another repository. Held by `the_caches_on_disk_keep_each_place_apart`.
- **A stamp is trusted only once settled, as the port says.** Held by `the_caches_on_disk_trust_a_stamp_only_once_settled`.
- **The cache's folder, and each in it on the way to a repository's, is the user's own, opened once and checked by its handle, or it is not used,** as `DiskCaches` says, so that no pack another user planted is read. Held by `a_folder_that_is_not_the_user_s_own_is_not_used` and `a_run_writes_into_the_folder_that_was_checked_and_never_into_one_put_in_its_place`.
- **A file of the cache is opened without waiting and through no link, held to be a regular file by its handle and read bounded by its length and a cap,** so that a pipe, a device or a link in its place is read as nothing. Held by `a_pipe_or_a_device_where_a_file_of_the_cache_should_be_is_read_as_nothing` and `a_refresh_never_touches_what_a_link_in_a_file_s_place_leads_to`.
- **The tag is written only into the folder that a run made, and only a tagged folder is pruned, of the names that the cache writes, through no link.** Held by `the_prune_leaves_a_folder_that_the_cache_did_not_make` and `the_prune_removes_only_what_the_cache_writes_and_follows_no_link`.
- **A file is written whole, beside its place and renamed over it,** so that a reader, or a second run, finds a whole pack. Held by nothing yet.
- **It reads no variable of the process and no clock:** a host gives it the folder and the time at which the run began. Held by the tests, which give both.

## Commands

```sh
cargo nextest run -p ordy-cache-disk  # the pack's codec, the cache's suite, `<tree>.folders`, the folder, the prune
cargo test --doc -p ordy-cache-disk  # the example of the folder
```

## Pointers

- [`../../ports/ports/AGENTS.md`](../../ports/ports/AGENTS.md), the trait that it implements
