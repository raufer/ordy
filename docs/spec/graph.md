# The graph

What the graph of a Python codebase holds, as far as the sets of [`selector.md`](selector.md) and the rules of [`rules.md`](rules.md) ask of it: its files, its modules, the edges between them and the facts of each edge, the edges that a rule or a question follows, what each file reaches, and its units. No command of this version answers from a graph. Section 6 names what holds each statement.

## 1. Files and modules

1. A **file** is a file of the codebase, named by its **path**: the names of the folders from the codebase's top down to it, and its own name, joined by `/`. Two different paths name two different files.
2. Each node of the graph is a file, and each file of the graph is one node. This version states no other kind of node.
3. A file's **module** is the dotted name by which an import statement names the file, such as `billing.ledger`.
4. This version states no rule that finds a file's module from its path, or the file that an import statement loads: the edges of section 2 join files.

## 2. Edges

1. An **edge** goes from one file to another, and says that the first file can load the second, or, for an edge for types only (2.6), that it names the second and never loads it.
2. Every edge is **certain** or **possible**: a certain edge is surely there, and a possible edge may be.
3. Between two files, in one direction, there is at most one edge of each hop word and each mechanism (2.6, 2.7). An edge that is given twice, once certain and once possible, is certain.
4. The **certain graph** holds the graph's files and its certain edges. The **possible graph** holds the graph's files and all its edges, certain and possible.
5. A graph **between** the certain graph and the possible graph holds the same files, every certain edge, any of the possible edges, and no other edge, each of its edges certain.
6. When an edge's target loads is said by one of three **hop words**, a reading of where the edge's statement stands in its own file's text, and not of a run, taken in this order: **for types only**, for a statement that stands under `if TYPE_CHECKING:`, at any depth; else **later**, for a statement with a function's or a method's body among its enclosing bodies, at any depth, a class body inside a function among them; else **at import**, for a statement at the top level of its file, in a class body, or in a top-level `if`, `try` or `with` block. So a route followed up to `at-import` (2.9) is the top-level statements of each file on the route: a run of Python may load less (a branch not taken, a fallback not run) or more (a function called while a module loads), and neither is promised. Under Python 3.15, a `lazy import` loads later, unless its name is used while its module loads, and then at import. Under a run whose lazy mode is `all`, and for the names of a module's `__lazy_modules__`, an import that loads at import by the order above is read as a `lazy import` is, save in the positions that CPython 3.15 keeps eager: the `try`, `except` and `else` clauses of a `try` statement, not its `finally`; a star import; and a class body. The mode that a hop is read under is the one that the project declares for its runs.
7. An edge's **mechanism** says how the edge is known, as a label: an import statement; a parent package, which Python loads on the way to a module that an import statement names; a module's name folded from strings; a call that discovers modules while the program runs; and others. The labels are an open set: the facts of a file name the label of each of its edges.
8. A **point** is one of three, in this order, each of which includes what the one before it includes: **`at-import`** includes the edges that load at import; **`loaded`**, those that load at import or later; and **`mentioned`**, every edge, those for types only among them.
9. A rule or a question **follows** the edges up to a point, which its key `when` names, and of the mechanisms that it names, or of every mechanism where it names none: it follows an edge whose hop word its point includes and whose mechanism it names.
10. Of two points, the later follows every edge that the earlier follows, of the same mechanisms: a point is a threshold and never a set of hop words, so no point follows the edges for types only and leaves out those that load later.
11. The certain graph and the possible graph followed up to a point and with a set of mechanisms hold the graph's files and the certain edges, or all the edges, that are so followed.

## 3. Routes, reach and dependents

1. A **route** from one file to another is a list of files that starts with the first and ends with the second, each file joined to the next by an edge. A route may pass a file more than once. A file alone is a route from it to itself, of no edge.
2. A file **reaches** another when a route goes from the first to the second. So every file reaches itself.
3. The **reach** of a set of files is the set of the files that some file of the set reaches. The set's own files are in it, so that the files that are not used, those outside the reach of the codebase's entry points and tests, never count the entry points and the tests themselves.
4. The **dependents** of a set of files is the set of the files that reach some file of the set. The set's own files are in it.
5. Of two routes, the **shorter** has fewer edges. Of two routes of as many edges, the one that comes **first** is the one whose path comes first at the first place where their paths differ, two paths compared character by character, by code point.
6. The **chain** from one set of files to another is the shortest route that starts at a file of the first set and ends at a file of the second, and of the shortest such routes the one that comes first. There is no chain where no file of the first set reaches a file of the second.
7. The reach, the dependents and the chains of a graph are the same whatever order its files and its edges were given in.
8. Routes, and so reach, dependents and chains, are read on a graph followed up to a point and with a set of mechanisms (2.11). Each edge of a route is a **hop**, and a route is there at a point only where each of its hops is followed: a route is as weak as its weakest hop. So a route with one hop for types only is there at `mentioned` alone, and `at-import` follows a route only where every hop loads at import.
9. When a hop's target loads is said by its hop word, at import, later or for types only, and a point by its name, `at-import`, `loaded` or `mentioned`: a hop has a hop word, and only a rule or a question has a point.

## 4. Units, and the unit graph

1. A **unit** is a set of the graph's files under a name, such as a directory and the files under it.
2. No file is in two units of one graph, and a unit holds only files of its graph. Files and units given otherwise make no graph, and nothing is asked of them.
3. The **unit graph** of a graph holds the same files and units. It joins each file to every file of its own unit, and each file of one unit to every file of another unit when an edge of the graph goes from a file of the first to a file of the second; a file in no unit stands for itself in both. An edge of the unit graph is certain when some edge of the graph that it stands for is certain, or when it joins two files of one unit, and possible otherwise.
4. The unit graph holds every edge of its graph: what a file reaches on the graph, it reaches on the unit graph, in the certain graph as in the possible one.
5. No two units of one graph have one name, so that a unit's name names one set of files: two units given one name make no graph either.
6. An edge of the unit graph that stands for an edge of the graph has that edge's hop word and mechanism, and an edge that joins two files of one unit is followed at every point and with every set of mechanisms. So 4.4 holds of the two graphs followed alike: what a file reaches on the graph followed up to a point and with a set of mechanisms, it reaches on the unit graph followed so.

## 5. What is not promised

- The labels of the mechanisms, their spelling, and which label the facts of a file give each edge (2.7).
- How a project's declared lazy mode is read, and a filter of lazy imports set while the program runs (2.6).
- What a run of Python loads, as against the hop words read from the text: a branch not taken, a fallback not run, a function called while a module loads; and any position other than those of 2.6 that CPython keeps eager under the mode `all` or for `__lazy_modules__` (2.6).
- How a file's text is read into its edges: where each statement stands, and each edge's mechanism and certainty.
- How a file's module is found, how the name in an import statement resolves to a file, and what loading a module loads besides it (1.4).
- A node that is not a file, such as a package that the codebase does not hold.
- Units that hold a file in common, or that nest.
- How a graph is built, stored or read, and how its reach and its chains are found.
- The order of the files of a set: a set has none. A route and a chain are lists, and their order is stated.

## 6. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.2, 2.1, 2.2, 2.6, 2.7, 4.1 | the code alone: a file is its path, and an edge its two files, its certainty, its hop word and its mechanism, in `tools/model/src/graph/`; that a hop word is read from where a statement stands, in its order, and when a lazy import loads, no test: the facts of a file are read by no code of this version, and the case `docs/spec/cases/u09-import-time-budget.md` reads each of its imports by that order by hand |
| 1.3, 1.4, 3.9 | no test: a definition, which no answer of this version gives, or what this version does not state |
| 2.3, 2.4 | `tools/model/src/graph/tests.rs` |
| 2.8, 2.9, 2.11 | `tools/model/src/graph/tests.rs`; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force, on graphs whose edges are of each hop word, certainty and mechanism and rules that follow the edges up to each point and of each set of mechanisms, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry |
| 2.10 | `tools/model/src/graph/tests.rs`; the property `a_later_point_never_follows_fewer_edges`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it |
| 2.5 | the property `verdicts_are_three_valued`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it: a rule kept, or broken, is so on a graph between the two |
| 3.1 to 3.4 | `tools/model/src/graph/tests.rs`; the property `selectors_are_an_algebra`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it |
| 3.5, 3.6 | `tools/model/src/graph/tests.rs`; the property `no_answer_depends_on_order`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it, against a search of every route; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry |
| 3.7 | the property `no_answer_depends_on_order`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it |
| 3.8 | `tools/model/src/graph/tests.rs`; `tools/model/src/laws/tests/caught.rs` and `tools/model/src/laws/tests/apart.rs`, as for 2.8; the cases `docs/spec/cases/u01-first-hour.md` and `docs/spec/cases/u09-import-time-budget.md`, judged by `tools/replay/tests/it/canonical.rs` |
| 4.2 to 4.6 | `tools/model/src/graph/tests.rs`; for 4.6, `tools/model/src/rules/tests/verdicts.rs`, and the property `the_unit_graph_proves_kept_alone`, in `tools/model/src/laws/tests/laws.rs`, on rules that follow the edges up to each point |
