# The selector

What a selector names, and the law of each of its operators. A selector names a set of the files of one graph, as [`graph.md`](graph.md) states a graph, and the rules of [`rules.md`](rules.md) are written with selectors. This page states what each atom and each operator means, and not how it is spelled: no command of this version reads a selector. Section 6 names what holds each statement.

## 1. Sets

1. A **selector** names a **set**: some of the files of the graph that it is asked of, each at most once.
2. A **path** names the one file at that path, and no file where the graph has none. A list of paths names the files that its paths name.
3. A **unit**, by its name, names the unit's files, and no file where the graph has no unit of that name.
4. A selector is a path, a list of paths, a unit or a kind, or is built from selectors by the operators of sections 2 and 3, or is one of the two names of section 4. It holds nothing else: no other name, no loop and no arithmetic.
5. A selector names the same set whatever order the graph's files, edges and units, and the selector's own paths, were given in.
6. A **kind**, `kind:source` or `kind:test`, names the graph's files of that kind (1.5 of [`graph.md`](graph.md)), and no file where the graph has none.
7. A selector asked inside a rule names only files that the rule judges (1.10 of [`rules.md`](rules.md)), and one asked outside a rule names files of either kind, as does the selector by which a rule names its universe (1.18 of [`rules.md`](rules.md)), which is asked before any file is judged: so inside a rule that says nothing of tests, `kind:test` and the path of a test file name no file.

## 2. Union, intersection and difference

1. The **union** of two sets holds every file of the first and every file of the second, and no other file.
2. The **intersection** of two sets holds the files that are in both.
3. The **difference** of two sets holds the files of the first that are not in the second.
4. The union and the intersection of two sets are each the same set whichever of the two comes first.

## 3. Reach and dependents, imports and importers

1. The operator **reach**, given a set, names the reach of the set on the graph (3.3 of [`graph.md`](graph.md)), and the operator **dependents** its dependents (3.4).
2. Each holds its argument: every file of a set is in its reach and in its dependents.
3. Each is closed: the reach of the reach of a set is the reach of the set, and the dependents of its dependents are its dependents.
4. Each grows with what it is given: the reach of a larger set holds the reach of the smaller, and on a graph with more edges between the same files, the reach of a set holds its reach on the graph with fewer. So do the dependents.
5. Each is the union of its parts: the reach of the union of two sets is the union of their reaches, and so are the dependents.
6. The two are a **mirror pair**: the reach of a first set meets a second set exactly when the first set meets the dependents of the second, where two sets **meet** when a file is in both.
7. Reach and dependents may each be given a point, by the key `when`, and a set of mechanisms (2.8 and 2.9 of [`graph.md`](graph.md)). Each follows the edges up to its own point, or, where it is given none, the point of the rule that holds it (1.9 of [`rules.md`](rules.md)), and `mentioned` outside a rule; and of its own mechanisms, or, where it names none, those of the rule that holds it, and every mechanism outside a rule. So inside a rule that names mechanisms, a reach or a dependents may follow the edges up to another point than the rule's, and never of every mechanism: naming none, it follows the rule's.
8. Each grows with its point: the reach of a set followed up to a later point holds its reach up to an earlier one, of the same mechanisms, and so do the dependents.
9. A selector asked outside a rule is read as a rule's strict reading reads (5.1 of [`rules.md`](rules.md)): the possible graph at a positive place, and the certain graph at a negative one, the second part of a difference. So a selection misses no file that the graph may reach.
10. The operator **imports**, given a set, names the files that some file of the set names (2.12 of [`graph.md`](graph.md)), and the operator **importers** the files that name some file of the set.
11. Each is one hop, by the edges by an import statement alone, whatever mechanisms a rule follows (2.16 of [`graph.md`](graph.md)), and each may be given a point of its own, by the key `when`, as reach may (3.7): it follows the edges up to its own point, or, where it is given none, the point of the rule that holds it, and `mentioned` outside a rule. It is given no mechanisms.
12. Neither holds its argument: a file of a set is in its imports only where a file of the set names it, and in its importers only where it names a file of the set.
13. Each grows with what it is given, and is the union of its parts, as reach and dependents are (3.4, 3.5).
14. The two are a mirror pair, as reach and dependents are (3.6): the imports of a first set meet a second set exactly when the first set meets the importers of the second.
15. What a set names, it reaches: its imports are in its reach, and its importers in its dependents, where the two are asked up to one point and the reach and the dependents follow the edges by an import statement, as they do outside a rule (3.7).
16. Each grows with its point, as reach and dependents do (3.8): the imports of a set up to a later point hold its imports up to an earlier one, and so do its importers.

## 4. `self` and `siblings(self)`

1. A rule judges each **member** of its subject in turn, as section 1 of [`rules.md`](rules.md) states. Inside the rule, **`self`** names the files of the member in hand.
2. **`siblings(self)`** names the files of every other member of the same subject.
3. A selector that holds `self` or `siblings(self)` names a set only where a rule has a member in hand: in the second set of a forbid, and in the count of a bound that has a subject. Anywhere else it names none, and the rule that holds it is an error, judged on no graph.

## 5. What is not promised

- How a selector is spelled: its operators, its atoms, a list of paths, the point and the mechanisms of reach and dependents, the point of imports and importers, `self` and `siblings(self)` in a rule file, and how a selector is quoted on a command line.
- An atom other than a path, a unit and a kind, such as a tag, a package that the codebase does not hold, or what a change touches.
- A path that names a directory, and a pattern that names several paths.
- A set that a route must avoid.
- The units that hold the files of a set, and the files of a set of units, as operators.
- Which of the test files of a set hold tests that a run collects, as against a conftest or another file kept with the tests.
- The order of the files of a set, and how a set is found.

## 6. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.4 | the code alone: a set of paths, and the closed sum of `tools/model/src/selector/set.rs` |
| 1.2, 1.3 | `tools/model/src/selector/tests.rs`; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry |
| 1.5 | the property `no_answer_depends_on_order`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it, whose rules hold their selectors' paths in another order |
| 1.6, 1.7 | `tools/model/src/selector/tests/naming.rs`; for the selector by which a rule names its universe, which names files of either kind, `tools/model/src/rules/tests/universes.rs`; `tools/model/src/laws/tests/caught.rs` and `tools/model/src/laws/tests/apart.rs`, as for 1.2, on graphs with test files and rules of each universe, the reading red where the model judges the tests of a rule that says nothing of them; the cases `docs/spec/cases/u05-selection.md`, `docs/spec/cases/u08-bounds-for-each-member.md`, `docs/spec/cases/u10-the-widest-hub.md` and `docs/spec/cases/u11-two-agents.md`, judged by `tools/replay/tests/it/canonical.rs` |
| 2.1 to 2.3 | `tools/model/src/selector/tests.rs`; the property `selectors_are_an_algebra`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry |
| 2.4 | the property `selectors_are_an_algebra`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it |
| 3.1 | `tools/model/src/selector/tests.rs`; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry |
| 3.2 to 3.6 | the property `selectors_are_an_algebra`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it |
| 3.7 | `tools/model/src/selector/tests.rs`; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force, on selectors whose reach and dependents are given a point, a set of mechanisms, both or neither, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry; the case `docs/spec/cases/u09-import-time-budget.md`, judged by `tools/replay/tests/it/canonical.rs` |
| 3.8 | the property `a_later_point_never_follows_fewer_edges`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for its reach alone and one wrong for its dependents alone |
| 3.9 | `tools/model/src/selector/tests.rs`; the case `docs/spec/cases/u05-selection.md`, judged by `tools/replay/tests/it/canonical.rs` |
| 3.10 to 3.12 | `tools/model/src/selector/tests/naming.rs`; `tools/model/src/laws/tests/caught.rs` and `tools/model/src/laws/tests/apart.rs`, as for 3.1, the reading red where the model takes a parent package for a name or its names ignore a rule's point; the cases `docs/spec/cases/u03-moved-contracts.md` and `docs/spec/cases/u08-bounds-for-each-member.md`, judged by `tools/replay/tests/it/canonical.rs` |
| 3.13, 3.14 | the property `selectors_are_an_algebra`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation whose importers are the imports, wrong for the mirror pair |
| 3.15 | the property `what_a_file_names_it_reaches`, in `tools/model/src/laws/tests/laws.rs`, on the model, on an implementation whose imports are the importers and on one whose importers are the imports |
| 3.16 | the property `a_later_point_never_follows_fewer_edges`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for its imports alone and one wrong for its importers alone |
| 4.1, 4.2 | `tools/model/src/selector/tests.rs`; `tools/model/src/rules/tests/forms.rs`, for `siblings(self)` at the grain of units; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry |
| 4.3 | `tools/model/src/selector/tests.rs`, and `tools/model/src/selector/tests/naming.rs` for `self` named through imports and importers; `tools/model/src/rules/tests/forms.rs`, for a rule that is an error |
