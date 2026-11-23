A repository's trees: the tree of files at a revision, read from git's objects with no checkout, the working tree, and what changed between two of them.
An adapter of the engine's `infrastructure`, and the one crate that depends on the git library. It holds the working tree today: a `Repository`, opened by its folder for a `User`, gives it as a `GitTree`, and `Repositories` gives the working tree at a folder that a caller names. Its words are the engine's, in [the context's hub](../../AGENTS.md).

## Rules

- **Nothing of the library's own types leaves the crate,** so that a new version of the library changes this crate alone. Held by MAP-006, for a dependency on the library from another crate; nothing yet for a type of it in a signature.
- **No program is started:** the library reads a repository's index and its exclude rules, so that the engine runs where `git` is not installed. The `git` program is the tests' oracle alone, run as a user whose home the test made. Held by nothing yet.
- **The library's pin is the one line of `Cargo.toml`, its defaults off and four features, each said there with what it is for.** A repository whose objects are not named by SHA-1 is refused by the name of its format, and never read wrongly. Held by `a_repository_of_another_object_format_is_refused_by_the_name_of_its_format`.

## Map

<!-- begin generated map -->
- [`src/tree/`](src/tree/AGENTS.md): a repository and its working tree.
<!-- end generated map -->

## Commands

```sh
cargo nextest run -p ordy-tree-git  # the working trees of repositories that the tests make with the `git` program
```
