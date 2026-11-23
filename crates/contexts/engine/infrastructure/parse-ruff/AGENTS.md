The parser's one way in: a file's syntax read into facts.
An adapter of the engine's `infrastructure`, the one crate that depends on Ruff's parser: `extract` reads one file's bytes under the grammar of Python 3.15 and returns what the file says, in the types of the crate `facts`.

## Rules

- **Bytes in, facts out: `extract` is a function of the bytes and of `EXTRACTOR` alone,** which takes no path, no setting and no other file, and keeps nothing from one call to the next, so that a store keys what it returns by the content id. Every change to what it returns for some bytes raises `EXTRACTOR`: what is read, the parser's pin, the grammar, a bound. Held by `facts_are_pure_the_same_bytes_give_the_same_facts_in_any_order`, for the first; nothing yet for the second.
- **The crate answers in the facts' types alone, and nothing of the parser's own types leaves it,** so that one word names each thing and a new version of the parser changes this crate's code alone: a caller meets `extract`, `EXTRACTOR` and `DEPTH`. The message of a place that the grammar refuses is the parser's own text, which a new version may change, and nothing matches on it. Held by MAP-006, for a dependency on the parser from another crate; nothing yet for a type of the parser in a signature.
- **No input makes the extractor panic, outrun its stack or read without bound.** Bytes that are not UTF-8 are not read. A file of more bytes than the parser counts, 4,294,967,295, is refused on its first line in the parser's words. A statement that nests deeper than `DEPTH`, 384 units, ends the reading with a cap at its line: `src/syntax/depth.rs` counts depth from the tokens, before the parser descends, in units of what each thing costs the stack, so that 96 brackets one inside the other, 191 indented blocks or 384 operators of one expression are read. Held by the tests of `tests/it/limits.rs`, at the bound and one past it in each way of nesting, the first on a stack of 1 MiB; by the seeded fuzz of `tests/it/fuzz.rs`; and by `the_parser_reads_a_text_of_4294967295_bytes_and_none_that_is_longer` for the size, which no test reads at its full length.
- **One grammar: every file is read under Python 3.15's,** the latest that the parser reads, as part of what `EXTRACTOR` names and no setting of a run, so that a file's facts do not depend on the version that a project targets. A place that an earlier grammar alone admits is refused like any other. Held by `a_place_that_an_earlier_grammar_alone_admits_is_refused_in_the_parser_s_words`.
- **A place is the place that Python gives:** a line is counted as Python counts lines, `\n`, `\r\n` and a bare `\r` each ending one; a column is counted in characters from 1, after a byte order mark; and a place at the end of the file is on its last line. Held by the tests of line ends in `src/syntax/tests.rs` and by `an_import_s_place_is_where_its_statement_starts_in_characters`.
- **What stands where is read from the text of the one file, and nothing is resolved,** so that the facts need no second file, no root and no run: the bodies and the guards around a statement; the three spellings of `TYPE_CHECKING` that `src/walk/within.rs` states; the uses that run while a module loads, as `src/walk/uses.rs` states them; and the statements of the two name lists that `src/walk/names.rs` states. No relative import is resolved, no hop word is given and no edge is made. Held by the tests of `tests/it/`, a file for each.
- **What the parser cannot see is stated where the file is read, and a test holds it:** a statement that Python refuses for where it stands, such as `lazy import` inside a function, reads as valid, and its import's facts say where it stands. Held by `the_parser_admits_a_lazy_import_inside_a_function` and `a_lazy_import_is_read_with_its_lazy_and_its_first_use`.
- **The parser's pin is the two lines of `Cargo.toml`, `ruff_python_parser` and `ruff_python_ast`, at one `0.0.N`,** which Cargo reads as that version alone, so that the two move together and only in a change that moves both.
- **A golden is the facts of one source, written by its test alone:** `tests/it/goldens/` holds three sources and the facts of each, which a change to what is read turns red, and which are written again only after the change is read against the source. Held by `the_facts_of_each_real_looking_source_are_its_golden`.
- **The benchmark measures and judges nothing:** `benches/parse/` prints what it timed, the extractor beside the bare parse, and no test runs it. Its first lines say what each measure is.

## Language

Owns: no word.

Reads from [`../../domain/facts/AGENTS.md`](../../domain/facts/AGENTS.md): facts, extractor, content id, parse status, cap, definition, import, origin, bound name, body, guard, clause, lazy import, used while loading, name list and place, each in its owner's sense.

Translates at: `src/syntax/parse.rs`, where the parser's errors become a parse status; `src/syntax/depth.rs`, where its tokens become a depth; and `src/walk/`, where its syntax tree becomes definitions, imports and name lists.

## Commands

```sh
cargo nextest run -p importa-parse-ruff  # the extractor: its unit tests and its integration binary
cargo test --doc -p importa-parse-ruff  # the example in the documentation
GOLDENS=overwrite cargo nextest run -p importa-parse-ruff -E 'test(the_facts_of_each_real_looking_source_are_its_golden)'  # writes the goldens again, after the change was read
cargo bench -p importa-parse-ruff --bench parse -- benches/sample  # the benchmark of a tree
cargo bench -p importa-parse-ruff --bench parse -- --named benches/sample/grammar.py  # one run for the files named
```

## Pointers

- [`docs/spec/graph.md`](../../../../../docs/spec/graph.md), section 2.6: what is read from where an import stands, and from its `lazy`
- [`src/syntax/depth.rs`](src/syntax/depth.rs), how depth is counted
- [`tests/it/goldens/plugin.py`](tests/it/goldens/plugin.py), a source and, beside it, its facts
- [`benches/sample/grammar.py`](benches/sample/grammar.py), the public sample: a module in the grammar of Python 3.15
- [`benches/parse/main.rs`](benches/parse/main.rs), what the benchmark takes and prints
