The tree at a fixed revision, read from its objects with no checkout.

## Rules

- **A revision's entries are exactly those of its tree objects,** a file of either file mode, a link whose target is its object's bytes, and a nested tree for another repository's entry, never entered, as [`listed.rs`](listed.rs) says. Held by [`held.rs`](../../tests/it/revision/held.rs) and [`odd.rs`](../../tests/it/revision/odd.rs).
- **An id is read as the history holds it:** no replacement is followed, for the name's revision or beneath it, so that one id gives one tree wherever it is read, as [`fixed.rs`](fixed.rs) and [`objects.rs`](objects.rs) say; the empty tree and the empty file are known by their ids. Held by [`named.rs`](../../tests/it/revision/named.rs) and [`odd.rs`](../../tests/it/revision/odd.rs).
- **A name is its bytes,** and a path that git refuses to check out refuses the revision as an invalid path, never a path. Held by [`odd.rs`](../../tests/it/revision/odd.rs).
- **A file's token and stamp are the id of its object,** which no read computes. Held by `a_file_s_token_and_stamp_are_its_id_and_one_tree_holds_its_files_under_one_id`.
- **Each refusal says what to fetch:** a history cut before the revision, a name that names nothing, the least path whose object the repository does not hold, each looked for whatever a run kept, as [`named.rs`](named.rs) and [`listed.rs`](listed.rs) say. Held by [`refused.rs`](../../tests/it/revision/refused.rs).
