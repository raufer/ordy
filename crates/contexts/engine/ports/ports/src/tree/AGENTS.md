A tree of files at a revision, as the engine asks for one.

## Rules

- **Nothing is followed out of a tree:** a link is named with its target and never read through, a nested tree is named and never entered, and a path that is empty or holds a part that is empty, `.` or `..` is refused, so that no answer holds bytes from outside. Held by `bytes_that_name_no_place_inside_a_tree_are_refused_as_outside_it`, and by the suite's `assert_refuses`.
- **A path is bytes, and a name that is not UTF-8 is named by its bytes: never refused, never dropped,** so that a tree that holds one is read whole. It has no text, and a caller that needs text decides. Held by `a_path_that_is_not_utf_8_is_named_by_its_bytes_and_has_no_text`.
- **A token is its tree's own:** equal tokens mean equal bytes among the trees that one adapter gave of one place, tokens of two adapters are never compared, and listing a tree reads no file's bytes. A token decides only whether bytes changed: what is known of a file is kept under the content id of its bytes, never under a token. Held by the suite's `assert_holds` and `assert_follows_bytes`; nothing yet for the listing.
- **Every answer stands in the order of its paths, byte by byte, each path once,** so that two runs give the same bytes. Held by `paths_are_ordered_byte_by_byte` and `assert_holds`.
- **A move is an adapter's best knowledge, and says how it is known:** the same bytes at another path, or a guess from the likeness of other bytes. With no move, the changes are those of the plain comparison, `Changes::between`. Held by `the_same_bytes_at_another_path_are_a_move_that_carried_them_whole` and `assert_tells`.
