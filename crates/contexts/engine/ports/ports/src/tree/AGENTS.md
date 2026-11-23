A tree of files at a revision, as the engine asks for one.

## Rules

- **Nothing is followed out of a tree:** a link is named with its target, a nested tree is named, and beneath a link, a nested tree or a file the tree holds nothing, whatever a disk gives there. Held by the suite's `assert_refuses`.
- **A path is bytes, joined by `/`, with no part that is empty, `.` or `..`, and names an entry by its exact bytes:** a name that is not UTF-8 is a path, and another spelling of a name, by case or by Unicode normalisation, names nothing. A name that only one system reads as leaving a folder is a path too, and the adapter that reads a disk guards it. Held by the tests of `tests/path.rs`, for the type; by `assert_refuses`, for the other spellings and the other readings of a prepared name; for a name that is not UTF-8, by the in-memory form's own test, and by nothing yet for an adapter.
- **Tokens come one for each path asked, in the order asked; a token is its tree's own, and decides only whether bytes changed,** never the key that anything is kept under. Listing a tree reads no file's bytes. Held by the suite's `assert_holds`, `assert_tokens_as_asked` and `assert_follows_bytes`; nothing yet for the listing.
- **Every answer stands in the order of its paths, byte by byte, each path once.** Held by `paths_are_ordered_byte_by_byte` and `assert_holds`.
- **A move is an adapter's best knowledge, and says how it is known:** the same bytes at another path, or a guess from likeness. A copy is no move, an empty file never moves, and a whole move says that bytes are the same, not that a file is. Held by the tests of `tests/changes.rs` and `assert_tells`.
- **A tree that a history gives is a fixed revision, under the history's own id; a cut history gives what it holds, and refuses any other name as shallow.** Held by `assert_names_one_revision` and `assert_is_cut`.
