A repository and its working tree.

## Rules

- **The working tree's files are the paths of the index that stand on disk, with the untracked paths that neither the repository's exclude rules nor the user's own exclude file ignore,** as `git ls-files --cached --others --exclude-standard` lists them, less what is gone from disk. Held by the tests of [`tests/it/working.rs`](../../tests/it/working.rs) that compare with git's own answer.
- **What is no repository's top is refused in its own way:** no such folder, not a folder, the top of no repository, a folder inside one too, or unreadable. Held by `the_working_tree_at_a_folder_is_given_and_what_is_no_readable_folder_is_refused`.
- **Of a user's configuration one setting is read, which file is the user's exclude file,** as `user.rs` says, and the repository's own setting comes first. Held by [`tests/it/user.rs`](../../tests/it/user.rs).
- **A part of a path reaches the system only after the folder above it listed a name of exactly those bytes,** so that a spelling that the disk folds, and a name that the system reads otherwise than as one name, name nothing. Held by `the_working_tree_refuses_what_is_no_file_of_it_whatever_the_disk_gives_there`, where the test's disk folds; nothing yet on a system that reads `\` as a separator.
- **Nothing is read through a link or beneath a nested repository,** a submodule or any folder that holds a `.git`: each is named, and the tree holds nothing beneath it. Held by the same test, and by `a_tracked_file_under_a_folder_that_became_a_link_is_not_read_through_the_link`.
- **What else a working tree does not read is said in `working.rs`:** a path that a sparse checkout left off the disk, the assume-unchanged bit, and filters. Held by the two tests named for the first two; nothing yet for a filter.
- **A tree is one reading of the disk's names:** which names a folder lists is remembered from the tree's first look at it, so that reading a tree's files one by one lists no folder twice, and the next tree looks again. Held by `a_tree_is_one_reading_of_the_disk_s_names_and_the_next_tree_looks_again`.
- **A token is the id that git gives a file's bytes as they stand on disk,** and decides only whether a file changed. Held by `the_working_tree_gives_its_tokens_as_asked_and_each_is_the_id_that_git_gives_the_bytes`.
