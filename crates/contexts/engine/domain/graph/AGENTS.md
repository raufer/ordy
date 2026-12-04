How code loads: files, module names and the edges between them, how a name resolves, the names of Python's standard library, the frozen graph and its layout, two graphs aligned, and the sets and chains asked of a graph.
A crate of the engine's `domain`. It holds what its line names, save two graphs aligned. It depends on `facts` and `spelling`, and its tests alone on the reference model.

## Rules

- **A graph is built once and then frozen: nothing changes a snapshot, or the graph that reads it,** so that every reader of one graph reads the same one. Held by the types and by `src/graph/tests.rs`' `a_frozen_graph_is_a_copied_borrow_of_its_bytes_and_reading_it_changes_none`.
- **The same content gives the same bytes whatever its order:** each list stands in one order, which `src/build/freeze.rs` and `src/snapshot/layout.rs` state, files by their paths, so an id compares as its path does. Held by `tests/it/model.rs` and `src/graph/tests.rs`' order tests.
- **The frozen graph answers as the reference model does:** its files, each file's edges in both directions with their manner, and its units; an edge given twice is one edge, certain where it was given as certain; and a selector is read, refused, written and asked of it so, at each sign and point. Held by `tests/it/model.rs`, `tests/it/select/`, `src/select/tests/` and `src/algo/tests.rs`.
- **No answer depends on the order edges are read in.** Held by `src/graph/tests/order.rs`.
- **An edge, an edge into an external package and a missing import each keep one line or none, which tells no two apart:** the least line that it is given with as it is kept, a certain edge as certain, and none where it is given so with no line alone. Held by `src/build/tests/lines.rs` and `src/graph/tests/lines.rs`; `tests/it/lines.rs` holds linking's lines equal to the reference model's.
- **What makes no graph is refused at the freeze, in one order, with the path or the name that comes first,** so that the same content is refused alike in any order. Held by `src/build/tests/refusals.rs` and by `a_freeze_refuses_a_drawn_graph_where_the_model_refuses_it`, in `tests/it/refusals.rs`.
- **An id and its graph carry their role, `Base` or `Head`, as a type parameter, and the snapshot's bytes say none,** so that an id of the base is never given to the graph of the head, as `Role`'s doc says. Held by the compiler, in that doc's example that does not build, and by `an_id_of_a_larger_graph_of_the_same_role_names_nothing_in_a_smaller_one`.
- **A snapshot is one run of bytes, laid out, refused by its major and seal, opened, and read in place through `zerocopy`'s checked casts, as `src/snapshot/mod.rs`'s doc says in full.** Held by `src/snapshot/tests/golden.rs`, written out by hand, `src/snapshot/tests/hostile.rs`, the planted cases and marks of `src/snapshot/tests/`, `opening_allocates_nothing_but_its_bits_as_its_files_name_no_type_that_owns_memory`, `unsafe_code` and UNSAFE-001.
- **The builder and the frozen graph take what a dotted name gives as given, and so a file's kind and its module name:** neither looks a name up in roots or reads a path; `link` looks names up, and `kind` reads a path. A name gives each file that it is said to give, by their paths, or a package with no file, and its parent gives something too; several files may bear one name, and a file's module name is one of the names that give it. Held by `src/graph/tests/names.rs` and `src/build/tests/wellmade.rs`.
- **An external package is a node that is no file: edges go into it, none leaves it, and no view follows one; a missing import is kept by its file, its name and its hop word.** A package's name gives nothing, of one part or under a first part that gives something; its import root is its first part. A missing import's name from the top stands under a first part that gives something. Held by `src/graph/tests/names.rs`, `src/build/tests/wellmade.rs` and `tests/it/outside.rs`.
- **A view follows the edges of the graph that it reads up to its point, of the mechanisms named or of every one, and lists its components, a file alone among them, in the order of `src/view/components.rs` or sinks first, its closure, a witness and members as graph 3.3, 3.11 to 3.18 say;** what a page counts of them is that page's. Held by `tests/it/components.rs`, `tests/it/chains.rs`, `src/view/tests.rs` and `src/algo/tests/chain.rs`.
- **A codebase is read from what is given, and from no file, clock or other setting: `link` reads its files with their facts, what is found of its roots and its lazy mode into a builder, each name looked up part by part on the orders that count, each edge with its statement's line; `roots` gives what is found of its roots, `Found`; `kind` gives a file's kind from its path. `link` and `roots` each refuse what builds no graph, as `src/link/read.rs` and `src/roots.rs` say.** Held equal to the model's by `tests/it/link.rs`, `tests/it/several.rs`, `tests/it/roots.rs` and `tests/it/kinds.rs`, to CPython's answers by `tests/it/recorded.rs`, and by hand in the tests of `src/link/`, `src/roots/` and `src/kind/`.
- **Every change to what `link`, `roots`, `kind` and a freeze give raises `LINKER`,** so that a cache keyed by it keeps no other linking's graph. Held by `tests/it/link/pinned.rs`: `LINKER_READS` whole, its census both ways, what its inputs reach; no path given twice, no name opening with a dot.

## Language

Owns:

- **builder**: what takes a graph's content in any order, `Builder`.
- **freeze**: what puts a builder's content in its order, refuses what makes no graph, `BuildError`, and writes the snapshot.
- **snapshot**: a frozen graph as one run of bytes, `Snapshot`.
- **frozen graph**: a snapshot's bytes read in place, `Graph`.
- **role**: which of two compared graphs a graph and its ids are of, `Role`: the base, `Base`, or the head, `Head`.
- **linking**: reading a codebase as written, `Codebase`, each file a `Written`, into a graph's content, by `link`, numbered `LINKER`, reading `LINKER_READS`.
- **id**: the place of a file, a mechanism, a unit or an external package in its graph's order, `FileId`, `MechanismId`, `UnitId`, `ExternalId`.
- **edge into an external package**: a file's statement that names one, with its hop word, `External`.
- **manner**: an edge's certainty, its hop word and its mechanism together, which a snapshot keeps in one number of 4 bytes.
- **edge row**: a file's edges of one manner and one line.
- **target set**: the two or more files an edge row goes to; a row into one file holds it.
- **view**: a graph as it is followed: certain or possible, to a point, of some mechanisms, in a set or not, `View`.
- **component**: a largest set of files each of which reaches every other on a view, `Components`.
- **closure**: the sets each file of a view reaches, `Closure`, by `View::closure`.
- **resolution**: what `resolve` finds for a dotted name, `Resolved`, as its doc says.
- **unfound**: why a codebase has no roots, `Unfound`.
- **roots found**: what finding the roots gives of the whole codebase, `Found`, as its doc says.
- **rooted**: how one project is rooted, `Rooted`, one of three, as its doc says.
- **names borne**: each dotted name that several files bear, with its files and its way, `Borne` and `Way`, which the builder keeps beside the content.
- **statement counts**: what the builder counts of the import statements that name an external package or write a missing import, `Statements`.
- **twice**: why a codebase is not linked, a path given twice with two kinds or with facts that differ, `Twice`.
- **signs**: the graph that a selector reads at each sign, and what a reach follows where it is given no point, `Signs`.
- **binding**: the member in hand, read at each sign, `Binding`; none in hand, `Unbound`.
- **part**: an atom of a selector, its member in hand or a walk, with the sign of its place, `Part`.
- **walk**: the reach, dependents, imports and importers of some files and external packages, in `src/algo/`; a question's: `Reached`.
- **signature**: the 12 bytes that every snapshot opens with.
- **table**: the 31 entries after the header, each a section's start and length.
- **layout**: where each part of a snapshot stands and what it holds, as `src/snapshot/layout.rs` states it, under the version `VERSION`.
- **section**: one list of a snapshot, `Section`.
- **fault**: what a section holds that the layout does not admit, `Fault`; with its section, one of the reasons why bytes do not open, `OpenError`.

Reads from below: seal, major and minor, as [`facts`](../facts/AGENTS.md) defines them; the seal is its `seal`, and a version its `Version`; and, for linking, import, origin, body, guard, clause, enclosure, name list, definition and used while loading.

Reads from the specification: file, path, kind, root, lazy mode (`LazyMode`), module name, bears, gives (`Given`, `Several`), allowed order, regular package, namespace package, portion, extends its path, package with no file, external package (`ExternalId`), import root, missing import (`Missing`), edge, an edge's line (`line`, `external_line`, `missing_line`), certain, possible, hop word, mechanism, label, point, follows, reaches, chain, witness and hop (`Witness`, `Hop`), unit, project, states (`States`), a root's source (`Source`), passed over (`Passed`, `Why`), a root dropped (`Dropped`), judged (`StatedRoot`), each as [`docs/spec/graph.md`](../../../../../docs/spec/graph.md) defines it; base, head, sign and universe, as [`docs/spec/rules.md`](../../../../../docs/spec/rules.md) does; selector (`Selector`), set (`Set`), glob, set to avoid, step, member in hand, home, refused (`Refusal`, `Reason`, `Place`) and canonical form, as `docs/spec/selector.md` does; of the standard library (`standard_library`), as `docs/spec/profile.md` does.

Never says: rule, breach, selection, contract; a parser's node; the name of a packaging tool.

## Commands

```sh
cargo nextest run -p ordy-graph  # the tests
cargo test --doc -p ordy-graph  # the doc examples
```

## Pointers

- [`docs/spec/graph.md`](../../../../../docs/spec/graph.md), sections 1, 2 and 4: what a graph holds
- [`src/snapshot/tests/sample.rs`](src/snapshot/tests/sample.rs), one small graph and its 31 sections
- [`tools/model/AGENTS.md`](../../../../../tools/model/AGENTS.md), the reference model
