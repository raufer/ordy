Numbers and runs of bytes written one after another, and read back with no read past their end.
A crate of the row `utils`, which depends on nothing of the workspace: `run` writes and reads the record that it keeps of a graph through it, `tree-git` the memory of a tree's folders, and `cache-disk` its pack.

## Rules

- **Every number is little-endian, every run follows its length, and a flag is one byte, `1` or `0`,** so that what one crate writes another reads alike. Held by the tests of `src/tests.rs`.
- **A read past the end gives none and moves nothing, and a count is none where more things would follow than bytes are left,** so that damaged bytes ask for nothing that they cannot hold. Held by `a_read_past_the_end_gives_none_and_moves_nothing` and `a_count_past_the_bytes_left_gives_none`.
- **What the bytes mean, their order, their major and their seal, is the caller's,** so that the crate holds no policy. No lint holds it.

## Commands

```sh
cargo nextest run -p ordy-encoded  # the numbers, the runs, the flags and the reads past the end
```
