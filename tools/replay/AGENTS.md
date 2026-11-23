The comparers that hold the engine's answers against recorded ones: the verdicts of import-linter against a file of records.
A tool, outside the rows: it depends on `formats`, and in its tests on `model`; nothing depends on it.

## Rules

- **The engine's side is read as [`docs/spec/record.md`](../../docs/spec/record.md) states a record, by `formats::Record::read`, and the oracle's as import-linter's verdicts are written,** so that the sides meet in the published format alone. Held by `src/records/tests.rs` and `src/import_linter/tests.rs`.
- **The comparison is section 8 of the record page: over the oracle's commits, and a superset is the engine saying more, never less,** so that no explanation hides an engine that answers less. The outcome is a closed sum: equal and an explained superset exit `0`, unexplained `1`. Held by `src/compare/tests/`.
- **Nothing that compared nothing, or met a failed side, is a pass:** no verdict of the oracle's compared at a commit both sides answer, an oracle that failed at any commit, an acyclic pair given twice, inputs swapped, an oracle's file that does not hold the commits and the lines that its header counts, and a file that cannot be read or is not of its format each exit `2`. Held by `src/compare/tests/sides.rs`, `src/command/tests/failures.rs` and `src/command/tests/report.rs`.
- **A rule's breaches are held at the oracle's own grain, as 8.9 to 8.18 of the page state:** a finding under each pair and each finding under a pair, each name read as its module by `records::module`; the same direct imports; each chain valid; the shortest proof of a pair as long on both sides; an acyclic pair exactly, in one order. Which chain a side lists is never compared, since import-linter's choice varies from run to run. Held by `src/compare/tests/grain.rs`, `src/command/tests/grain.rs` and `src/command/tests/proofs.rs`.
- **What a file or a side said is printed on one line, each control character as its escape, and `--help` or `-h` prints the usage and exits `0`,** so that a report is read line by line. Held by `src/command/tests/report.rs`.
- **The explanations' reader fails closed: a field that it does not know is refused,** since an explanation widens what passes; the records' reader ignores one. Held by `src/explained/tests.rs`.
- **Every answer is in an ordered map or set,** so that the report is the same whatever order the files gave. Held by `iter_over_hash_type`, which refuses a hash container iterated.
- **`contract` is import-linter's word, read as a rule in `src/import_linter/`,** so that the comparer speaks the specification's words; elsewhere it stands only in made-up oracle lines. No lint holds it.

## Commands

```sh
cargo nextest run -p replay  # the readers, the comparer held like a guard, and the command end to end
cargo run -p replay -- verdicts verdicts.jsonl records.jsonl --explained explained.jsonl  # compares two files, each difference covered by the explanations
cargo run -p replay -- --help  # prints the usage
```
