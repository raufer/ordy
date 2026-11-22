The lints on a hub's words, read from its `## Language`: `WORD-002` and `WORD-003`.
A folder of the stage `guides`: `language.rs` reads what a `## Language` owns, for both lints.

## Rules

- **A `## Language` says what its part owns in one form:** a line `Owns:` and, after it, a list whose items each open with the owned word in bold and a colon; or the line `Owns: no word.`. Any other `Owns` statement, an `Owns:` that no list follows, an item with no bold word, a section with no statement, and a list of that form under any other paragraph are each a finding of `WORD-003`, since a section that is not read could own any word. An item nested under an owned word's item owns nothing, and says more of that word.
- **A word has one owner,** so that one concept has one word and one home: a word that two hubs own, or one hub twice, is a finding at each. A second hub owns a word only when it means something else by it that a reader could mistake, which is the clash that the lint reports, and one of the two then takes another word; a word read from below, a foreign tool's own word and a word in its plain sense are not owned. Words are compared in small letters, and a plural is another word. Held by `WORD-003`, in `owner.rs`.
- **A code name under `## Language` is the code's:** a code span there that is one identifier with a capital letter or a `_` is held, as a whole identifier, by a source that its statement names: under `Owns`, a Rust or Python file of the hub's own part, under its folder; under `Reads from` and `Translates at`, one anywhere in the tree; always outside the tests, on a line that is no comment. A name under `Never says` or `Synonyms to avoid` is one that the part keeps out, and is not judged; neither is a plain word in small letters, a command, a key of one word or a folder's name, and a name with `::` is `GUIDE-001`'s. Not held apart: a name that only a string holds, or only a test written inside a source. Held by `WORD-002`, in `names.rs`.

## Commands

```sh
cargo nextest run -p xtask -E 'test(/words/)'  # this folder's tests
```
