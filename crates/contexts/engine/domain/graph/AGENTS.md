How code loads: files, module names and the edges between them, how a name resolves, the names of Python's standard library, the frozen graph, its layout and its overlays, two graphs aligned, and the sets and chains asked of a graph.
A crate of the engine's `domain`. It holds what its line names. It depends on `facts` and `spelling`, and its tests alone on the reference model.

## Rules

- **A graph is built once and then frozen: nothing changes a snapshot, or the graph that reads it,** so that every reader of one graph reads the same one. Held by the types and by `src/graph/tests.rs`' `a_frozen_graph_is_a_copied_borrow_of_its_bytes_and_reading_it_changes_none`.
- **The same content gives the same bytes whatever its order:** each list stands in one order, which `src/build/freeze.rs` and `src/snapshot/layout.rs` state, files by their paths, so an id compares as its path does. Held by `tests/it/model.rs` and `src/graph/tests.rs`' order tests.
- **The frozen graph answers as the reference model does:** its files, each file's edges in both directions with their manner (graph 2.3), and its units; and a selector is read, refused, written and asked of it so, at each sign and point. Held by `tests/it/model.rs`, `tests/it/select/`, `src/select/tests/` and `src/algo/tests.rs`.
- **No answer depends on the order edges are read in.** Held by `src/graph/tests/order.rs`.
- **An edge, an edge into an external package and a missing import each keep one line or none, as graph 2.29 to 2.35 say.** Held by `src/build/tests/lines.rs` and `src/graph/tests/lines.rs`; `tests/it/lines.rs` holds linking's lines equal to the model's.
- **What makes no graph is refused at the freeze, in one order, with the path or the name that comes first,** so that the same content is refused alike in any order. Held by `src/build/tests/refusals.rs` and by `a_freeze_refuses_a_drawn_graph_where_the_model_refuses_it`, in `tests/it/refusals.rs`.
- **An id and its graph carry their role, `Base` or `Head`, as a type parameter, and the snapshot's bytes say none,** so that an id of the base is never given to the graph of the head, as `Role`'s doc says. Held by the compiler, in that doc's example that does not build, and by `an_id_of_a_larger_graph_of_the_same_role_names_nothing_in_a_smaller_one`.
- **A snapshot is one run of bytes, laid out, refused by its major and seal, opened, and read in place through `zerocopy`'s checked casts, as `src/snapshot/mod.rs`'s doc says.** Held by `src/snapshot/tests/`' `golden.rs`, written out by hand, and `hostile.rs`, its planted cases and marks, `opening_allocates_nothing_but_its_bits_as_its_files_name_no_type_that_owns_memory`, `unsafe_code` and UNSAFE-001.
- **The builder and the frozen graph take what a dotted name gives as given, and so a file's kind and its module name:** neither looks a name up in roots or reads a path; `link` looks names up, and `kind` reads a path. A name gives each file that it is said to give, by their paths, or a package with no file, and its parent gives something too; several files may bear one name, and a file's module name is one of the names that give it. Held by `src/graph/tests/names.rs` and `src/build/tests/wellmade.rs`.
- **An external package is a node that is no file: edges go into it, none leaves it, and no view follows one; a missing import is kept by its file, its name and its hop word.** A package's name gives nothing, of one part or under a first part that gives something; its import root is its first part. A missing import's name from the top stands under a first part that gives something. Held by `src/graph/tests/names.rs`, `src/build/tests/wellmade.rs` and `tests/it/outside.rs`.
- **A view follows the edges of the graph that it reads up to its point, of the mechanisms named or of every one, and lists its components, a file alone among them, in the order of `src/view/components.rs` or sinks first, its closure, a witness and members as graph 3.3, 3.11 to 3.18 say;** what a page counts of them is that page's. Held by `tests/it/components.rs` and `chains.rs`, `src/view/tests.rs` and `src/algo/tests/chain.rs`.
- **A codebase is read from what is given, and from no file, clock or setting,** as the docs of `src/link/mod.rs`, `src/roots.rs` and `src/kind.rs` say. Held by `tests/it/`'s `link.rs`, `link/relink.rs`, `link/changed.rs`, `several.rs`, `roots.rs`, `kinds.rs` and `recorded.rs`, and the tests of `src/link/`, `src/roots/` and `src/kind/`.
- **Every change to what `link`, `roots`, `kind` and a freeze give raises `LINKER`,** so that a cache keyed by it keeps no other linking's graph. Held by `tests/it/link/pinned.rs`, as its doc says.

## Language

Owns:

- **builder**: what takes a graph's content in any order, `Builder`.
- **freeze**: what puts a builder's content in its order, refuses what makes no graph, `BuildError`, and writes the snapshot.
- **snapshot**: a frozen graph as one run of bytes, `Snapshot`.
- **frozen graph**: a snapshot's bytes read in place, `Graph`.
- **role**: which of two compared graphs a graph and its ids are of, `Role`: the base, `Base`, or the head, `Head`.
- **linking**: reading a codebase as written, `Codebase`, each file a `Written`, into a graph's content, by `link`, numbered `LINKER`, reading `LINKER_READS`; **relinking**, of some files alone, round by round, by `Relinking`, to a `Relinked`; a change's **candidates**, the files whose rows it may move, by `candidates`.
- **id**: the place of a file, a mechanism, a unit or an external package in its graph's order, `FileId`, `MechanismId`, `UnitId`, `ExternalId`.
- **edge into an external package**: a file's statement that names one, with its hop word, `External`.
- **manner**: an edge's certainty, hop word and mechanism together, kept in one number of 4 bytes.
- **edge row**: a file's edges of one manner and one line.
- **target set**: the two or more files an edge row goes to; a row into one file holds it.
- **view**: a graph as it is followed: certain or possible, to a point, of some mechanisms, in a set or not, with or without a cut's edges, `View`.
- **component**: a largest set of files each of which reaches every other on a view, `Components`.
- **closure**: the sets each file of a view reaches, `Closure`.
- **resolution**: what `resolve` finds for a dotted name, `Resolved`.
- **unfound**: why a codebase has no roots, `Unfound`.
- **roots found**: the roots of the whole codebase, `Found`.
- **rooted**: how one project is rooted, `Rooted`, one of three.
- **names borne**: each dotted name that several files bear, with its files and its way, `Borne` and `Way`, kept by the builder.
- **statement counts**: the builder's counts of import statements naming an external package or a missing import, `Statements`.
- **twice**: why a codebase is not linked, a path given twice with other kinds or facts, `Twice`.
- **signs**: the graph that a selector reads at each sign, and what a reach follows where it is given no point, `Signs`.
- **binding**: the member in hand, read at each sign, `Binding`; none in hand, `Unbound`.
- **walk**: the reach, dependents, imports and importers of some files and external packages, in `src/algo/`; a question's: `Reached`.
- **signature**: the 12 bytes every snapshot opens with.
- **table**: the 32 entries after the header, each a section's start and length.
- **layout**: where each part of a snapshot stands and what it holds, as `src/snapshot/layout.rs` states it, under the version `VERSION`.
- **section**: one list of a snapshot, `Section`.
- **fault**: what a section holds that the layout does not admit, `Fault`; with its section, one of the reasons why bytes do not open, `OpenError`.
- **overlay**: imports cut, imports and files added, and a file's edges or edges into external packages given whole, assumed of a graph, `Overlay`.
- **alignment**: two graphs' files paired by path or move, the one bridge between their ids, `Alignment`; their packages paired by name, `Packages`.
- **difference**: the edges that one of two graphs holds and the other does not, `Difference`; not selector 2.3's, of two sets.

Reads from below: seal (`seal`), major and minor (`Version`), as [`facts`](../facts/AGENTS.md) defines them; and, for linking, import, origin, body, guard, clause, enclosure, name list, definition, used while loading, string (`STRING`), folded string, call, callee, anchor and pragma.

Reads from the specification: file, path, kind, test module (`test_module`, 2.63), root, lazy mode (`LazyMode`), module name, bears, gives (`Given`, `Several`), allowed order, regular package, namespace package, portion, extends its path, package with no file, external package (`ExternalId`), import root, missing import (`Missing`), caught, raises (`Raised`), looked up in a module, installed (`Fails`), edge, an edge's line (`line`, `external_line`, `missing_line`), certain, possible, hop word, mechanism, label, point, follows, reaches, chain, witness and hop (`Witness`, `Hop`), unit, project, states (`States`), a root's source (`Source`), passed over (`Passed`, `Why`), a root dropped (`Dropped`), judged (`StatedRoot`), open start, declaration and its missing name (`DECLARED`, `Declarations`, `DeclaredLoad`), not the selector's, basedir (`BASEDIR`, 2.77), discovery (`DISCOVERY`), unresolved call (`UnresolvedCall`), each as [`docs/spec/graph.md`](../../../../../docs/spec/graph.md) defines it; base, head, position (`Position`), sign (`Sign`), universe and cut (`Cut`), as `docs/spec/rules.md` does; selector (`Selector`), set (`Set`), glob, set to avoid, step, member in hand, home, refused (`Refusal`, `Reason`, `Place`), canonical form, missing name (`Position::Missing`, `Set::missing`) and writes (`writing_from`, `written`, `MissingAt`), as `docs/spec/selector.md` does; of the standard library (`standard_library`), as `docs/spec/profile.md` does.

Never says: rule, breach, selection, contract; a parser's node; the name of a packaging tool.

## Commands

```sh
cargo nextest run -p ordy-graph  # the tests
cargo test --doc -p ordy-graph  # the doc examples
```

## Pointers

- [`docs/spec/graph.md`](../../../../../docs/spec/graph.md), sections 1, 2 and 4: what a graph holds
- [`src/snapshot/tests/sample.rs`](src/snapshot/tests/sample.rs), one small graph
- [`tools/model/AGENTS.md`](../../../../../tools/model/AGENTS.md), the reference model
