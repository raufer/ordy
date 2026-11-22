The comparers that hold the engine's answers against recorded ones: the verdicts of import-linter against a file of records.
A tool, outside the rows: it depends on `formats` alone, reads records through its reader, and nothing depends on it.

## Rules

- **The engine's side is read as [`docs/spec/record.md`](../../docs/spec/record.md) states a record, by `formats::Record::read`, and the oracle's as import-linter's verdicts are written,** so that the two sides meet in the published format and in nothing private. Held by `src/records/tests.rs` and `src/import_linter/tests.rs`.
- **The outcome is a closed sum of three, each with its exit: equal and an explained superset exit `0`, unexplained `1`; a comparison that gives none exits `2`,** so that a script branches on the status alone. Held by `src/compare/tests.rs` and `src/command/tests.rs`.
- **Nothing that compared nothing, or compared a side that failed, is a pass:** two sides that share no commit, an empty side, inputs given the wrong way round, a file that cannot be read or is not of its format, and a side that failed at a commit that both answer for each exit `2`. Held by `src/compare/tests.rs` and `src/command/tests.rs`.
- **Each difference is red unless an explanation covers it, and an explanation that covers nothing is red too,** so that a list of explanations cannot hide a change of answers. A breach is compared by its rule and its fingerprint alone, never by its chain. Held by `src/compare/tests.rs`.
- **Every answer is in an ordered map or set,** so that the report is the same whatever order the files gave. Held by `iter_over_hash_type`, which refuses a hash container iterated.
- **`contract` is import-linter's word, said in `src/import_linter/` alone,** where a contract is read as a rule, so that the comparer speaks the specification's words. No lint holds it.

## Commands

```sh
cargo nextest run -p replay  # the readers, the comparer held like a guard, and the command end to end
cargo run -p replay -- verdicts verdicts.jsonl records.jsonl --explained explained.jsonl  # compares two files, each difference covered by the explanations
```
