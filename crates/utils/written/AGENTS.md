Bytes written as text for a person, so that no two runs of bytes read alike.
A crate of the row `utils`, which depends on nothing of the workspace: `ports`, `ports-suite`, `tree-git` and `cli` each write bytes as text through it.

## Rules

- **Every place that writes bytes as text for a person writes them through `Written`,** so that two different runs of bytes never read alike, whichever crate writes them. Held by the tests of `src/tests.rs`, for the writing; nothing yet for a writer of bytes that goes another way.

## Commands

```sh
cargo nextest run -p ordy-written  # the writing of text, of a byte that is no UTF-8, of a backslash and of a NUL
```
