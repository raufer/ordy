How code loads: files, module names and the edges between them, how a name resolves, the names of Python's standard library, the frozen graph and its layout, two graphs aligned, and the sets and chains asked of a graph.
A crate of the engine's `domain`. It holds what its line names, save two graphs aligned, reach, dependents and chains. It depends on `facts`, and its tests alone on the reference model.

## Rules

- **A graph is built once and then frozen: nothing changes a snapshot, or the graph that reads it,** so that every reader of one graph reads the same one. Held by the types: `Graph` is a copied borrow of bytes, and no method gives them out to be changed; `a_frozen_graph_is_a_copied_borrow_of_its_bytes_and_reading_it_changes_none`, in `src/graph/tests.rs`, stops building where `Graph` is no longer `Copy`.
- **The same content gives the same bytes whatever order it was given in:** files are numbered in the order of their paths, byte by byte; labels, units' names and module names stand in theirs; a file's edges stand by the file at their other end, then their mechanism, then their hop word, which is the order in which two values of `Edge` compare. So an id compares as its path does. Held by `tests/it/model.rs`, and by the tests of each order in `src/graph/tests.rs`.
- **The frozen graph answers as the reference model does:** its files, each file's edges in both directions with their manner, and its units; an edge given twice is one edge, certain where it was given as certain. Held by `tests/it/model.rs`.
- **An edge, an edge into an external package and a missing import each keep one line or none, which tells no two apart:** the least line that it is given with as it is kept, a certain edge as certain, and none where it is given so with no line alone. Held by `src/build/tests/lines.rs` and `src/graph/tests/lines.rs`; `tests/it/lines.rs` holds linking's lines equal to the reference model's.
- **What makes no graph is refused at the freeze, in one order, with the path or the name that comes first,** so that the same content is refused in the same way whatever its order. Held by the tests of `src/build/tests/refusals.rs`, and by `a_freeze_refuses_a_drawn_graph_where_the_model_refuses_it`, in `tests/it/refusals.rs`.
- **An id is of one role: `FileId`, `MechanismId`, `UnitId`, `ExternalId` and `Graph` carry `Base` or `Head` as a type parameter,** so that an id of the base is never given to the graph of the head; the snapshot's bytes say no role. The type does not tell two graphs of one role apart: there an id names nothing, or another file. Held by the compiler, in the example of `Role` that does not build, and by `an_id_of_a_larger_graph_of_the_same_role_names_nothing_in_a_smaller_one`.
- **A snapshot is one run of bytes: a header of signature, major, minor and seal, a table, then its sections in the table's order, every number little-endian and of a fixed width.** [`src/snapshot/layout.rs`](src/snapshot/layout.rs) states it. Held by `src/snapshot/tests/golden.rs`, whose bytes are written out by hand.
- **A reader refuses another major as soon as it reads it, and bytes that do not hold `facts`' seal, which finds damage and not forgery, before it reads the table; it reads every minor of its own, and ignores what a later minor appends,** as `VERSION` says in `src/snapshot/layout.rs`. Held by `src/snapshot/tests/hostile.rs`, and by the golden.
- **Opening holds everything that reading relies on, as `src/snapshot/open.rs`, `check.rs` and `names.rs` list it, and allocates nothing,** so that no bytes make a reader panic or read outside them, and what opens is, byte for byte, what a freeze of its own content writes. Held by the planted cases of `src/snapshot/tests/`; nothing holds the allocations but those three files, which name no type that owns memory.
- **The bytes are read where they lie, through `zerocopy`'s checked casts, as numbers of no alignment,** so that a file mapped into memory is read as any other bytes; the crate holds no file. Held by `unsafe_code` and UNSAFE-001.
- **The builder and the frozen graph take what a dotted name gives as given, and so a file's kind and its module name:** neither looks a name up in roots or reads a path; `link` looks names up, and `kind` reads a path. A name gives one thing, a file or a package with no file, and its parent gives something too; a file's module name is one of the names that give it. Held by `src/graph/tests/names.rs` and `src/build/tests/wellmade.rs`.
- **An external package is a node that is no file: edges go into it, none leaves it, and no view follows one; a missing import is kept by its file, its name and its hop word.** An import root is one part that gives nothing; a missing import's name from the top gives nothing, under a first part that gives something. Held by `src/graph/tests/names.rs`, `src/build/tests/wellmade.rs` and `tests/it/outside.rs`.
- **A view reads the certain graph or the possible one and follows its edges up to a point, of the mechanisms named, or of every one where none is named; its components are the largest sets of files each of which reaches every other, a file alone among them,** listed by their first paths, each in the order of its paths, so that the answer is the same on every run. What a page counts of them is that page's. Held by `tests/it/components.rs`, against the model's reach, and by `src/view/tests.rs`.
- **A codebase is read from what is given, and from no file, clock or other setting: `link` reads its files with their facts, its roots in their order and its lazy mode into a builder, each edge with its statement's line; `roots` gives what is found of its roots, `Found`; `kind` gives a file's kind from its path. `link` and `roots` each refuse what builds no graph, `Twice` and `Unfound`, as `src/link/read.rs` and `src/roots.rs` say.** Held equal to the reference model's by `tests/it/link.rs`, `tests/it/roots.rs` and `tests/it/kinds.rs`, and by hand in `src/link/tests/`, `src/roots/tests.rs`, `src/roots/tests/by_project.rs` and `src/kind/tests.rs`.

## Language

Owns:

- **builder**: what takes a graph's content in any order, `Builder`.
- **freeze**: what puts a builder's content in its order, refuses what makes no graph, `BuildError`, and writes the snapshot.
- **snapshot**: a frozen graph as one run of bytes, `Snapshot`.
- **frozen graph**: a snapshot's bytes read in place, `Graph`.
- **role**: which of two compared graphs a graph and its ids are of, `Role`: the base, `Base`, or the head, `Head`.
- **linking**: reading a codebase as written, `Codebase`, each file a `Written`, into a graph's content, by `link`.
- **id**: the place of a file, a mechanism, a unit or an external package in its graph's order, `FileId`, `MechanismId`, `UnitId`, `ExternalId`.
- **edge into an external package**: a file's statement that names one, with its hop word, `External`.
- **manner**: an edge's certainty, its hop word and its mechanism together, which a snapshot keeps in one number of 4 bytes.
- **view**: a graph as it is followed: the certain graph or the possible one, up to a point and of a set of mechanisms, `View`.
- **component**: a largest set of files each of which reaches every other on a view, `Components`.
- **resolution**: what `resolve` finds for a dotted name, `Resolved`: the longest prefix that gives something, the parts dropped, and what it gives.
- **unfound**: why a codebase has no roots, `Unfound`.
- **roots found**: what finding the roots gives of the whole codebase, `Found`: the roots as given, or each project rooted; its roots in their order, the roots dropped and the projects passed over are read from it.
- **rooted**: how one project is rooted, `Rooted`, one of three: at the roots that its file states; at the one inferred, each with those dropped; or passed over, at the one inferred, with why.
- **statement counts**: what the builder counts of the import statements that name an external package or write a missing import, `Statements`.
- **twice**: why a codebase is not linked, a path given twice with two kinds or with facts that differ, `Twice`.
- **signature**: the 12 bytes that every snapshot opens with.
- **table**: the 32 entries after the header, each the start and the length of a section.
- **layout**: where each part of a snapshot stands and what it holds, as `src/snapshot/layout.rs` states it, under the version `VERSION`.
- **section**: one list of a snapshot, `Section`.
- **fault**: what a section holds that the layout does not admit, `Fault`; with its section, one of the reasons why bytes do not open, `OpenError`.

Reads from below: seal, major and minor, as [`facts`](../facts/AGENTS.md) defines them; the seal is its `seal`, and a version its `Version`; and, for linking, import, origin, body, guard, clause, enclosure, name list, definition and used while loading.

Reads from the specification: file, path, kind, root, lazy mode (`LazyMode`), module name, gives (`Given`), package with no file, external package (`ExternalId`), import root, missing import (`Missing`), edge, an edge's line (`line`, `external_line`, `missing_line`, `OutLines`, `ExternalLines`, `MissingLines`), certain, possible, hop word, mechanism, label, point, follows, reaches, unit, project, states (`States`), a root's source (`Source`), a project passed over (`Passed`) with why (`Why`), a root dropped (`Dropped`), each as [`docs/spec/graph.md`](../../../../../docs/spec/graph.md) defines it; base and head, as [`docs/spec/rules.md`](../../../../../docs/spec/rules.md) does; of the standard library (`standard_library`), as `docs/spec/profile.md` does.

Never says: rule, breach, selection, contract; a parser's node; the name of a packaging tool.

## Commands

```sh
cargo nextest run -p ordy-graph  # the crate's tests, the model held equal
cargo test --doc -p ordy-graph  # the examples in the documentation
```

## Pointers

- [`docs/spec/graph.md`](../../../../../docs/spec/graph.md), sections 1, 2 and 4: what a graph holds
- [`src/snapshot/tests/sample.rs`](src/snapshot/tests/sample.rs), one small graph and its 32 sections, written out by hand
- [`tools/model/AGENTS.md`](../../../../../tools/model/AGENTS.md), the reference model
