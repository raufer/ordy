A repository's trees: the tree of files at a revision, read from git's objects with no checkout, the working tree, and what changed between two of them.
An adapter of the engine's `infrastructure`, and the one crate that depends on the git library. It holds the working tree today: a `Repository`, opened by its folder, gives it as a `GitTree`, and `Repositories` gives the working tree at a folder that a caller names, or the one that holds a folder below its top, with the folder's path from that top. Its words are the engine's, in [the context's hub](../../AGENTS.md).

## Rules

- **Nothing of the library's own types leaves the crate,** so that a new version of the library changes this crate alone. Held by MAP-006, for a dependency on the library from another crate; nothing yet for a type of it in a signature.
- **Which untracked files a working tree gives is decided by the repository's own ignore rules alone,** since an answer that changes with who asks cannot be compared, cached or replayed: each folder's `.gitignore` is read, and inside the repository alone its `info/exclude` and the exclude file that its configuration states, and no file of a user's, so a file that only a user's own exclude file names is listed, where git as that user leaves it out. Held by the tests of [`tests/it/user.rs`](tests/it/user.rs), by each way in which git finds a user's files.
- **No program is started, and no variable of the process is read,** so that the engine runs where `git` is not installed: the library reads a repository's index and matches its exclude rules. Held by the same tests, for the variables that name a user and for git's own, and by those of [`trust.rs`](tests/it/own/trust.rs), for a program that a configuration names.
- **The library's pin is the one line of `Cargo.toml`, its defaults off and three features, each said there with what it is for.** A repository whose objects are not named by SHA-1 is refused by the name of its format, and never read wrongly. Held by `a_repository_of_another_object_format_is_refused_by_the_name_of_its_format`.
- **A repository that states `core.precomposeUnicode = true` is refused as unreadable where its own path holds a decomposed letter and the disk keeps the two spellings apart:** the library looks for it under the precomposed path. Held by nothing yet.
- **A nested `.git` spelled in another case makes a nested repository only where the disk folds case,** and [`tests/it/nested.rs`](tests/it/nested.rs) proves it only there: CI's Linux does not run that branch.

## Map

<!-- begin generated map -->
- [`src/tree/`](src/tree/AGENTS.md): a repository and its working tree.
<!-- end generated map -->

## Commands

```sh
cargo nextest run -p ordy-tree-git  # the working trees of repositories that the tests make with the `git` program
```
