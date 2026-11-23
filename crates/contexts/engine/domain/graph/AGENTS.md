How code loads: files, module names and the edges between them, how a name resolves, the frozen graph and its layout, two graphs aligned, and the sets and chains asked of a graph.
A crate of the engine's `domain`: the builder that takes a graph's content in any order, the snapshot that a freeze gives, and the frozen graph that reads a snapshot's bytes in place. Its tests alone depend on the reference model.

## Rules

- **A graph is built once and then frozen: nothing changes a snapshot, or the graph that reads it,** so that every reader of one graph reads the same one. Held by the types: `Graph` is a copied borrow of bytes, every method of `Graph` and of `Snapshot` takes it shared, and neither gives its bytes out to be changed; `a_frozen_graph_is_a_copied_borrow_of_its_bytes_and_reading_it_changes_none`, in `src/graph/tests.rs`, stops building where `Graph` is no longer `Copy`.
- **The same content gives the same bytes whatever order it was given in:** files are numbered in the order of their paths, byte by byte; labels, units' names and module names stand in theirs; a file's edges stand by the file at their other end, then their mechanism, then their hop word. So an id compares as its path does. Held by `the_same_content_gives_the_same_bytes_whatever_order_it_is_given_in`, in `tests/it/model.rs`, and by the tests of each order in `src/graph/tests.rs`.
- **The frozen graph answers as the reference model does:** its files, each file's edges in both directions with their manner, and its units; an edge given twice is one edge, certain where it was given as certain. Held by `the_frozen_graph_answers_as_the_reference_model_does_on_drawn_graphs`, in `tests/it/model.rs`.
- **What makes no graph is refused at the freeze, in one order, with the path or the name that comes first,** so that the same content is refused in the same way whatever its order. Held by the tests of `src/build/tests.rs`, and by `a_freeze_refuses_a_drawn_graph_where_the_model_refuses_it`, in `tests/it/refusals.rs`.
- **An id is of one role: `FileId`, `MechanismId`, `UnitId` and `Graph` carry `Base` or `Head` as a type parameter,** so that an id of the base is never given to the graph of the head; the snapshot's bytes say no role. The type does not tell two graphs of one role apart: there an id names nothing, or another file. Held by the compiler, in the example of `Role` that does not build, and by `an_id_of_a_larger_graph_of_the_same_role_names_nothing_in_a_smaller_one`.
- **A snapshot is one run of bytes: a header of signature, major, minor and seal, a table of 20 entries, then 20 sections, one after the other in the table's order, every number little-endian and of a fixed width.** `src/snapshot/layout.rs` states it. Held by `src/snapshot/tests/golden.rs`, whose bytes are written out by hand.
- **A reader judges the major as soon as it reads it and refuses another, reads every minor of its own, and ignores what a later minor appends; a minor appends bytes after the last section of the one before, and any other change is a new major,** so that no reader misreads a snapshot of another version. A snapshot is kept to save a freeze, so a new major costs one freeze. Held by `a_major_other_than_1_is_refused_as_soon_as_it_is_read_whatever_follows_it` and `what_a_later_minor_appends_is_ignored_and_bytes_after_this_minor_s_sections_are_refused`, in `src/snapshot/tests/hostile.rs`, and by the golden, which a change to what minor 0 writes turns red.
- **The seal is the first 8 bytes of the SHA-256 of every other byte, and bytes that do not hold it are refused before a section is read.** It finds damage, not forgery. Held by `a_snapshot_with_one_byte_changed_is_refused_by_its_signature_its_major_or_its_seal`.
- **Opening holds everything that reading relies on, and allocates nothing:** each section inside the bytes and in its place, each count, each order, each index, both directions of the edges, each file's unit and module name. So no bytes make a reader panic or read outside them, no length that bytes state asks for memory, and what opens is, byte for byte, what a freeze of its own content writes. Held by `src/snapshot/tests/planted.rs` and `table.rs`, a planted case for each fault, and by `src/snapshot/tests/hostile.rs`; nothing holds the allocations but `src/snapshot/open.rs`, `check.rs` and `read.rs`, which name no type that owns memory.
- **The bytes are read where they lie, through `zerocopy`'s checked casts, as numbers of no alignment,** so that a file mapped into memory by an adapter is read as any other bytes; the crate holds no file. Nothing of `zerocopy`'s or `sha2`'s own types leaves the crate. Held by `unsafe_code` and UNSAFE-001, for the casts; by nothing yet, for a signature.
- **A file's module name and its kind are taken as given, and a dotted name resolves to the file whose module name is its longest prefix that ends at a dot.** Nothing here reads either from a path. Held by `a_dotted_name_resolves_to_the_file_whose_module_name_is_its_longest_prefix`.

## Language

Owns:

- **builder**: what takes a graph's content in any order, `Builder`.
- **freeze**: what puts a builder's content in its order, refuses what makes no graph, `BuildError`, and writes the snapshot.
- **snapshot**: a frozen graph as one run of bytes, `Snapshot`.
- **frozen graph**: a snapshot's bytes read in place, `Graph`.
- **role**: which of two compared graphs a graph and its ids are of, `Role`: the base, `Base`, or the head, `Head`.
- **id**: the place of a file, a mechanism or a unit in its graph's order, `FileId`, `MechanismId`, `UnitId`.
- **manner**: an edge's certainty, its hop word and its mechanism together, which a snapshot keeps in one number of 4 bytes.
- **signature**: the 12 bytes that every snapshot opens with.
- **table**: the 20 entries after the header, each the start and the length of a section.
- **section**: one list of a snapshot, `Section`.
- **fault**: what a section holds that the layout does not admit, `Fault`; with its section, one of the reasons why bytes do not open, `OpenError`.

Reads from below: seal, major and minor, as [`facts`](../facts/AGENTS.md) defines them for its codec: this crate depends on no crate of the workspace, and holds its own bytes to the same rules.

Reads from the specification: file, path, kind, module, edge, certain, possible, hop word, mechanism, label and unit, each as [`docs/spec/graph.md`](../../../../../docs/spec/graph.md) defines it; base and head, as [`docs/spec/rules.md`](../../../../../docs/spec/rules.md) does.

Never says: rule, breach, selection, contract; a parser's node; the name of a packaging tool.

## Commands

```sh
cargo nextest run -p importa-graph  # the builder, the snapshot, the frozen graph, and the model held equal
cargo test --doc -p importa-graph  # the examples in the documentation
```

## Pointers

- [`docs/spec/graph.md`](../../../../../docs/spec/graph.md), sections 1, 2 and 4: what a graph holds
- [`src/snapshot/layout.rs`](src/snapshot/layout.rs), the layout of a snapshot, section by section
- [`src/snapshot/tests/sample.rs`](src/snapshot/tests/sample.rs), one small graph and its 20 sections, written out by hand
- [`tools/model/AGENTS.md`](../../../../../tools/model/AGENTS.md), the reference model
