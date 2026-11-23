The profile: what `profile` returns of a codebase's graph, as the page `docs/spec/profile.md` states it.

## Rules

- **Every profile carries `format_version` 0, the one constant `PROFILE_VERSION` and the number in its schema's name,** so that a reader knows what it reads. Held by `tests/written.rs`.
- **`Profile::read` refuses another version before it reads any other field; then a field that does not hold what the page gives it, a count that is not in its plain spelling among them; then a profile that does not hold together: a list that does not name exactly its first paths, each once and in their order, a largest cycle that does not fit the count, cycles that do not fit the source files, and a list of unread files that counts more than the graph holds,** so that a rendering never shows a profile that it would misread. Held by `tests/read.rs`.
- **A `Listed` names at most `LISTED` files, 100, each once and in the order of their paths, whatever order it is given them in, and is truncated exactly when it counts more,** so that no list is long at a codebase's choice, and none depends on order. Held by `tests/listed.rs`.
- **A revision is one object whose one key names its state, `Revision::FIXED` or `Revision::WORKING`,** as a description is one object whose one key names what it describes, so that a state added later is a key added. Held by `tests/written.rs` and `tests/read.rs`.
