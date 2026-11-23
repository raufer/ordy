A repository and its working tree.

## Rules

- **The working tree's files are the index's paths that stand on disk, with the untracked paths that no exclude rule ignores,** as `git ls-files --cached --others --exclude-standard` lists them, less what is gone: this crate walks the folders and reads their rules, which the library only matches; a folder's rules that cannot be read refuse the listing, where git warns and goes on. Held by the tests of [`working.rs`](../../tests/it/working.rs) and [`rules.rs`](../../tests/it/rules.rs).
- **Every path that a tree lists is one that it reads:** each stands under the bytes by which its folders list it, a tracked file renamed only by case or by normal form too, and a part reaches the system only after its folder listed those bytes. Held by [`tests/it/names.rs`](../../tests/it/names.rs) and the suite's `assert_refuses`.
- **A tree is one reading,** as `GitTree` and [`disk.rs`](disk.rs) say. Held by [`tests/it/reading.rs`](../../tests/it/reading.rs).
- **Nothing is read through a link, beneath a nested repository or in a repository's own folder;** `Disk::nested` alone decides which folder is nested, as git does. Held by [`tests/it/nested.rs`](../../tests/it/nested.rs), a nested `.git` in another case where the test's disk folds case.
- **What is no repository's top is refused by what to give:** no such folder, not a folder, inside a repository with its top, no working tree, inside no repository, or unreadable, where a `.git` there or above, through a link, the folder that a `.git` file names, or the `HEAD` in either cannot be read; whether another part can be read, as a linked working tree's `commondir` or `objects`, is not looked at. Held by [`tests/it/repository.rs`](../../tests/it/repository.rs) and [`dot_git.rs`](../../tests/it/dot_git.rs).
- **Of a user's configuration one setting is read, the exclude file,** after the repository's own. Held by [`tests/it/user.rs`](../../tests/it/user.rs).
- **What a working tree does not read is said in `working.rs`:** sparse paths, the assume-unchanged bit, filters. Held by the tests named for the first two; nothing yet for a filter.
- **A token is the id that git gives a file's bytes on disk,** and decides only whether a file changed. Held by `the_working_tree_gives_its_tokens_as_asked_and_each_is_the_id_that_git_gives_the_bytes`.
