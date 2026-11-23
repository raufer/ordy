The parser's one way in: a file's syntax read into facts.
An adapter of the engine's `infrastructure`, the one crate that depends on Ruff's parser: `extract` reads one file's bytes under the grammar of Python 3.15 and returns what the file says, in the types of the crate `facts`.

## Rules

- **Bytes in, facts out: `extract` is a function of the bytes and of `EXTRACTOR` alone,** which takes no path, no setting and no other file, and keeps nothing from one call to the next, so that a store keys what it returns by the content id. Every change to what it returns for some bytes raises `EXTRACTOR`: what is read, the parser's pin, a version of one of Unicode's tables that the parser reads names with, the grammar, a bound. Held by `facts_are_pure_the_same_bytes_give_the_same_facts_in_any_order`, for the first; by `the_lock_file_holds_each_of_unicode_s_tables_at_the_extractor_s_version`, for the tables; nothing yet for the rest.
- **The crate answers in the facts' types alone, and nothing of the parser's own types leaves it,** so that one word names each thing and a new version of the parser changes this crate's code alone: a caller meets `extract`, `EXTRACTOR` and `DEPTH`. The message of a place that the grammar refuses is the parser's own text, which a new version may change, and nothing matches on it. Held by MAP-006, for a dependency on the parser from another crate; nothing yet for a type of the parser in a signature.
- **No input makes the extractor panic, outrun its stack or read without bound.** A file that declares an encoding other than UTF-8, as `src/encoding.rs` reads the declaration, is not read, and neither are bytes that are not UTF-8. A file of more bytes than the parser counts, 4,294,967,295, is refused on its first line in the parser's words. A statement at the top of the file that could nest deeper than `DEPTH`, 4,096 units, ends the reading with a cap at its line, and nothing after it is read. `src/syntax/depth.rs` counts depth before the parser descends, as an upper bound of what the parser does: exact while the text is well formed, by the weights of `src/syntax/weight.rs`, each what the parser's recursion costs for that construct, measured, and nothing for what the parser reads in a loop; and from the first place that is not well formed, with nothing taken as closed to the end of the file. The parser and the walk run on a thread of their own, whose stack holds a statement at the bound in every way of nesting, and the walk goes through an expression by a list of steps. Held by the tests of `tests/it/bounds/limits.rs`, at the bound and one past it in each way of nesting, and whole for each form that the parser reads in a loop; by `a_reading_at_the_bound_spends_its_depth_on_a_stack_of_its_own`, from a thread of 256 KiB; by the tests of `tests/it/bounds/shapes.rs`, each text that is not well formed at its deepest and at 10,000 repetitions, from a thread of 1 MiB; by the seeded fuzz of `tests/it/fuzz.rs`; and by `the_parser_reads_a_text_of_4294967295_bytes_and_none_that_is_longer` for the size, which no test reads at its full length.
- **No step of a reading costs more than the file's size times its logarithm:** a place is found in an index of line starts, a use is given once to the imports that wait for it, and a comprehension's own names are looked up in a map. Held by the tests of `tests/it/bounds/cost.rs`, each on a file that a step taken for each pair of its parts would not finish in a test's time.
- **One grammar: every file is read under Python 3.15's,** the latest that the parser reads, as part of what `EXTRACTOR` names and no setting of a run, so that a file's facts do not depend on the version that a project targets. A place that an earlier grammar alone admits is refused like any other. Held by `a_place_that_an_earlier_grammar_alone_admits_is_refused_in_the_parser_s_words`.
- **A place is the place that Python gives:** a line is counted as Python counts lines, `\n`, `\r\n` and a bare `\r` each ending one; a column is counted in Unicode code points from 1, after a byte order mark, where Python's `ast` counts bytes from 0; and a place at the end of the file is on its last line. Held by the tests of line ends in `src/syntax/tests.rs` and by `an_import_s_place_is_where_its_statement_starts_in_characters`.
- **What stands where is read from the text of the one file, and nothing is resolved,** so that the facts need no second file, no root and no run: the bodies and the guards around a statement; `TYPE_CHECKING` in the two spellings that `src/walk/within.rs` states, the name and the module's attribute as an import written earlier in the file gives them, with no alias followed; the uses that run while a module loads, as `src/walk/uses.rs` states them, read wide where the text does not decide; a definition at the top level or in a class's body, and none in a function's; and the statements of the two name lists that `src/walk/names.rs` states, where whatever else binds a list's name is a change that the text does not spell. No relative import is resolved, no hop word is given and no edge is made. Held by the tests of `tests/it/`, a file for each.
- **Every kind of statement, of expression and of token that the parser gives is matched by name,** in `src/walk/statements.rs`, `src/walk/uses.rs`, `src/walk/shape.rs` and `src/syntax/weight.rs`, so that a kind that another version of the parser adds stops the build where its reading is chosen. Held by the workspace's lint that refuses a wildcard arm over a sum.
- **What the parser cannot see is stated where the file is read, and a test holds it:** a statement that Python refuses for where it stands, such as `lazy import` inside a function, reads as valid, and its import's facts say where it stands. Held by `the_parser_admits_a_lazy_import_inside_a_function` and `a_lazy_import_is_read_with_its_lazy_and_its_first_use`.
- **The parser's pin is the two lines of `Cargo.toml`, `ruff_python_parser` and `ruff_python_ast`, at one `0.0.N`,** which Cargo reads as that version alone, so that the two move together and only in a change that moves both.
- **A golden is the facts of one source, written by its test alone:** `tests/it/goldens/` holds three sources and the facts of each, which a change to what is read turns red. A run with `GOLDENS=overwrite` writes them again and fails, so that no run that wrote a golden passes; each is then read against its source. Held by `the_facts_of_each_real_looking_source_are_its_golden`.
- **The benchmark measures and judges nothing:** `benches/parse/` prints what it timed, the extractor beside the bare parse, and no test runs it. Its first lines say what each measure is.

## Language

Owns: no word.

Reads from [`../../domain/facts/AGENTS.md`](../../domain/facts/AGENTS.md): facts, extractor, content id, parse status, cap, definition, import, origin, bound name, body, guard, enclosure, clause, lazy import, used while loading, name list and place, each in its owner's sense.

Translates at: `src/encoding.rs`, where a declared encoding becomes a parse status; `src/syntax/parse.rs`, where the parser's errors become one; `src/syntax/depth.rs`, where its tokens become a depth; and `src/walk/`, where its syntax tree becomes enclosures, definitions, imports and name lists.

## Commands

```sh
cargo nextest run -p ordy-parse-ruff  # the extractor: its unit tests and its integration binary
cargo test --doc -p ordy-parse-ruff  # the example in the documentation
GOLDENS=overwrite cargo nextest run -p ordy-parse-ruff -E 'test(the_facts_of_each_real_looking_source_are_its_golden)'  # writes the goldens again and fails: read each against its source
cargo bench -p ordy-parse-ruff --bench parse -- benches/sample  # the benchmark of a tree
cargo bench -p ordy-parse-ruff --bench parse -- --named benches/sample/grammar.py  # one run for the files named
```

## Pointers

- [`docs/spec/graph.md`](../../../../../docs/spec/graph.md), section 2.6: what is read from where an import stands, and from its `lazy`
- [`src/syntax/depth.rs`](src/syntax/depth.rs), how depth is counted, and [`src/syntax/weight.rs`](src/syntax/weight.rs), what each token weighs
- [`tests/it/goldens/plugin.py`](tests/it/goldens/plugin.py), a source and, beside it, its facts
- [`benches/sample/grammar.py`](benches/sample/grammar.py), the public sample: a module in the grammar of Python 3.15
- [`benches/parse/main.rs`](benches/parse/main.rs), what the benchmark takes and prints
