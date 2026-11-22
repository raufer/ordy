What one file says, from its bytes alone, and nothing of where the file stands or of any other file.
A crate of the engine's `domain`, which depends on nothing of the workspace, in its tests either: what one Python file says as written, and the codec that keeps it as bytes. Reading a file into its facts is `parse-ruff`'s.

## Rules

- **Facts are pure: the same bytes and the same extractor give the same facts, on any machine and in any order of reading,** so that a store keys them by the content id alone. They hold no path, no other file's word and no setting of a run, such as the Python version that a project targets or the lazy mode that it declares, and nothing is kept from one call to the next. Held by the tests whose names open with `facts_are_pure_`, in `src/file/tests.rs` and `src/codec/tests/`.
- **What needs a second file, a root or a run is read later from the facts, and never stored here:** an import's target, whether a module is the project's own, what a bare name resolves to, a conftest's scope, the parent packages loaded on the way to a module, and at what time an import loads. Nothing holds it but this crate's types, which have no field for any of them.
- **An import holds the place of its statement, the bodies and guards it stands in from the outside in, in one list, whether it is written `lazy`, and where its bound name is first used while its module loads,** so that whatever reads it needs nothing beside the facts. The module encloses every statement, and is in no list. Held by the types of `src/file/`.
- **The content id is the SHA-256 of the file's bytes,** a standard that gives the same digest on every platform and whose collisions no one can make, so that one id means one content. Held by `facts_are_pure_the_content_id_is_the_sha_256_of_the_bytes_alone`, on the standard's own examples.
- **The codec writes its version, 1.0, then the facts, in postcard's wire format: each field in the order of its type, an alternative as its index, every number a varint and no float,** so that the bytes are the same on every platform. Held by `src/codec/tests/golden.rs`, whose bytes are written out by hand from that format.
- **A reader refuses a major other than its own before it reads anything else, reads every minor of its own, and ignores what a later minor appends; a minor appends values after the facts of the one before, and any other change is a new major,** so that no reader misreads facts of another version. Held by `src/codec/tests/versions.rs`; by the goldens, which a change to what minor 0 writes turns red; and by `src/codec/tests/alternatives.rs`, which stops building where an alternative is added.
- **No bytes make the reader panic, and every facts reads back as written,** so that a store can read whatever it holds. Held by the seeded fuzz of `src/codec/tests/fuzz.rs`, whose draws come from `fastrand` and whose census of what it drew, in `src/codec/tests/census.rs`, is held whole, so that a generator that stops drawing a shape is red.
- **Nothing of postcard's or `sha2`'s own types leaves the crate:** a caller meets `Facts`, `Version`, `DecodeError` and `EncodeError`, whose texts carry the codec's own words where it gives them. Held by nothing yet, for a signature; by `src/codec/tests/versions.rs`, for the texts.
- **Every public type derives serde's traits, for the export that agents read; the bytes of the cache are `encode`'s alone,** so that another encoding of the same traits is never taken for the facts' bytes. Held by the goldens, which read `encode`.

## Language

Owns:

- **facts**: what one file says as written, from its bytes and its extractor alone: a header, its definitions, its imports, and the statements that set its list of lazy modules and its list of public names, as `Facts` holds them.
- **header**: the first part of the facts: the extractor, the content id, the parse status and the caps hit.
- **extractor**: what reads a file's bytes into facts, named by the version that it states, `Extractor`, which every change to what it reads raises.
- **content id**: the SHA-256 of a file's bytes, `ContentId`, which keys its facts.
- **parse status**: whether the grammar admits the file: valid, not UTF-8 from an offset, or refused at places, `ParseStatus`.
- **cap**: a bound that the extractor stopped at, `Cap`: what stands past it is not in the facts.
- **definition**: a name that a `class` statement, a `def` statement or an assignment binds, as written, `Definition`: every assignment that binds a name, to a name list's name too.
- **import**: one name that an import statement imports, `Import`, with what it names, `Imported`, in the form of its statement.
- **origin**: the module that a `from` statement names: from the top, or by its level of dots, `Origin`.
- **bound name**: the name that an import binds in its module: its alias, else the first part of its module, else the name it imports; a star import binds none.
- **body**: the body of a class, a function or a method that a statement stands in, `Body`.
- **guard**: a block that a statement stands in: under `TypeChecking`, a clause of a `try` statement, or an `if`, a `with`, a `for`, a `while` or a `match`, `Guard`.
- **clause**: one of the four parts of a `try` statement: `try`, `except` and `else`, each with whether its statement has a `finally` too, and `finally`, `Clause`.
- **lazy import**: an import whose statement is written with the soft keyword `lazy`.
- **used while loading**: of an import, the first place where code that runs while its module loads uses its bound name, `used_while_loading`.
- **name list**: one statement at a module's top level that sets, extends, removes from or deletes its `lazy_modules` or its `all`, with the names that it writes as string literals, `Names`.
- **place**: where a thing is written: its line and its column, each counted from 1, `Place`.
- **codec**: the bytes that facts are kept in: the version, then the facts, in postcard's wire format.
- **major**: the first number of the codec's `Version`: a reader reads its own alone.
- **minor**: the second number of the codec's `Version`: it appends to the one before.

Reads from below: nothing.

Never says: root, another file's path, edge, `when`, hop word, rule; nor record, which is a run's.

## Commands

```sh
cargo nextest run -p importa-facts  # the facts, the codec, the law and its fuzz
cargo test --doc -p importa-facts  # the examples in the documentation
```

## Pointers

- [`docs/spec/graph.md`](../../../../../docs/spec/graph.md), section 2.6: what is read from where an import stands, and from its `lazy`
- [`src/codec/version.rs`](src/codec/version.rs), what a minor may change
- [`src/codec/tests/plugin.rs`](src/codec/tests/plugin.rs), a module and its facts, written out by hand
