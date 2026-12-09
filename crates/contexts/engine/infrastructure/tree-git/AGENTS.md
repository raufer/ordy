A repository's trees: the tree of files at a revision, read from git's objects with no checkout, the working tree, and what changed between two of them.
An adapter of the engine's `infrastructure`. Its words are the engine's, in [the context's hub](../../AGENTS.md).

## Rules

- **Nothing of the library's own types leaves the crate,** so that a new version of the library changes this crate alone. Held by MAP-006, for a dependency on the library from another crate; nothing yet for a type of it in a signature.
- **Which untracked files a working tree gives is decided by the repository's own ignore rules alone,** since an answer that changes with who asks cannot be compared, cached or replayed: each folder's `.gitignore` is read, and inside the repository alone its `info/exclude` and the exclude file that its configuration states, and no file of a user's. Held by [`tests/it/user.rs`](tests/it/user.rs), for each way git finds a user's files.
- **A tree given the memory of its folders lists what one given none lists,** reading no unchanged folder, as `GitTree` says. Held by [`tests/it/memory/`](tests/it/memory/mod.rs).
- **No program is started, and no variable of the process is read,** so that the engine runs where `git` is not installed: the library reads a repository's index and matches its exclude rules. Held by the same tests, for the variables that name a user and git's own, and by [`trust.rs`](tests/it/own/trust.rs), for a program that a configuration names.
- **The library's pin is the one line of `Cargo.toml`, its defaults off and five features, each said there with what it is for.** A repository whose objects are not named by SHA-1 is refused by its format's name, never read wrongly. Held by `a_repository_of_another_object_format_is_refused_by_the_name_of_its_format`.
- **A repository that states `core.precomposeUnicode = true` is refused as unreadable where its path holds a decomposed letter and the disk keeps the two spellings apart:** the library looks for it under the precomposed path. Held by nothing yet.
- **A move is git's, as [`src/changed/`](src/changed/mod.rs) says.** Held by [`tests/it/moved/`](tests/it/moved/mod.rs).
- **A nested `.git` spelled in another case makes a nested repository only where the disk folds case,** and [`tests/it/nested.rs`](tests/it/nested.rs) proves it only there: CI's Linux does not run that branch.

## Map

<!-- begin generated map -->
- [`src/revision/`](src/revision/AGENTS.md): the tree at a fixed revision, read from its objects with no checkout.
- [`src/tree/`](src/tree/AGENTS.md): a repository and its working tree.
<!-- end generated map -->

## Commands

```sh
cargo nextest run -p ordy-tree-git  # every test, on repositories that `git` makes
```
