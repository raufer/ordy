The parser's one way in: a file's syntax read into facts.
An adapter of the engine's `infrastructure`, the one crate that depends on Ruff's parser: it reads a file's bytes under the grammar of a version of Python, and says whether that grammar admits the file, and where it does not.

## Rules

- **Nothing of the parser's own types leaves the crate,** so that a new version of the parser changes this crate's code alone: a caller meets `Syntax`, `SyntaxError`, `Kind` and `Python`. A `SyntaxError`'s `message` is the parser's own text, which a new version may change, and nothing matches on it. Held by MAP-006, for a dependency on the parser from another crate; nothing yet for a type of the parser in a signature.
- **A place's line is counted as Python counts lines,** `\n`, `\r\n` and a bare `\r` each ending one, and a place at the end of the file is on its last line, so that a line given here is the line Python gives. Held by the tests of line ends in `src/syntax/tests.rs`.
- **The parser's pin is the two lines of `Cargo.toml`, `ruff_python_parser` and `ruff_python_ast`, at one `0.0.N`,** which Cargo reads as that version alone, so that the two move together and only in a change that moves both.
- **What the parser cannot see is stated where the file is read, and a test holds it:** a statement that Python refuses for where it stands, such as `lazy import` inside a function, reads as valid. Held by `the_parser_admits_a_lazy_import_inside_a_function`, in `src/syntax/tests.rs`.
- **The benchmark measures and judges nothing:** `benches/parse/` prints what it timed, and no test runs it. Its first lines say what each measure is.

## Language

Owns:

- **syntax error**: a place of a file that the grammar of no version of Python admits.
- **unsupported syntax**: a place that the version a file is read under does not admit, and the grammar of another version does.

Translates at: `src/syntax/read.rs`, where the parser's own errors become a `SyntaxError` of either kind.

## Commands

```sh
cargo nextest run -p importa-parse-ruff  # reading a file's syntax
cargo test --doc -p importa-parse-ruff  # the example in the documentation
cargo bench -p importa-parse-ruff --bench parse -- benches/sample  # the benchmark of a tree
cargo bench -p importa-parse-ruff --bench parse -- --named benches/sample/grammar.py  # one run for the files named
```

## Pointers

- [`benches/sample/grammar.py`](benches/sample/grammar.py), the public sample: a module in the grammar of Python 3.15
- [`benches/parse/main.rs`](benches/parse/main.rs), what the benchmark takes and prints
