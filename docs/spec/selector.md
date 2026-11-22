# The selector

What a selector names, and the law of each of its operators. A selector names a set of the files of one graph, as [`graph.md`](graph.md) states a graph, and the rules of [`rules.md`](rules.md) are written with selectors. This page states what each atom and each operator means, and not how it is spelled: no command of this version reads a selector. Section 6 names what holds each statement.

## 1. Sets

1. A **selector** names a **set**: some of the files of the graph that it is asked of, each at most once.
2. A **path** names the one file at that path, and no file where the graph has none. A list of paths names the files that its paths name.
3. A **unit**, by its name, names the unit's files, and no file where the graph has no unit of that name.
4. A selector is a path, a list of paths or a unit, or is built from selectors by the operators of sections 2 and 3, or is one of the two names of section 4. It holds nothing else: no other name, no loop and no arithmetic.
5. A selector names the same set whatever order the graph's files, edges and units, and the selector's own paths, were given in.

## 2. Union, intersection and difference

1. The **union** of two sets holds every file of the first and every file of the second, and no other file.
2. The **intersection** of two sets holds the files that are in both.
3. The **difference** of two sets holds the files of the first that are not in the second.
4. The union and the intersection of two sets are each the same set whichever of the two comes first.

## 3. Reach and dependents

1. The operator **reach**, given a set, names the reach of the set on the graph (3.3 of [`graph.md`](graph.md)), and the operator **dependents** its dependents (3.4).
2. Each holds its argument: every file of a set is in its reach and in its dependents.
3. Each is closed: the reach of the reach of a set is the reach of the set, and the dependents of its dependents are its dependents.
4. Each grows with what it is given: the reach of a larger set holds the reach of the smaller, and on a graph with more edges between the same files, the reach of a set holds its reach on the graph with fewer. So do the dependents.
5. Each is the union of its parts: the reach of the union of two sets is the union of their reaches, and so are the dependents.
6. The two are a **mirror pair**: the reach of a first set meets a second set exactly when the first set meets the dependents of the second, where two sets **meet** when a file is in both.
7. Reach and dependents may each be given a point, by the key `when`, and a set of mechanisms (2.8 and 2.9 of [`graph.md`](graph.md)). Each follows the edges up to its own point, or, where it is given none, the point of the rule that holds it (1.9 of [`rules.md`](rules.md)), and `mentioned` outside a rule; and of its own mechanisms, or, where it names none, those of the rule that holds it, and every mechanism outside a rule. So inside a rule that names mechanisms, a reach or a dependents may follow the edges up to another point than the rule's, and never of every mechanism: naming none, it follows the rule's.
8. Each grows with its point: the reach of a set followed up to a later point holds its reach up to an earlier one, of the same mechanisms, and so do the dependents.
9. A selector asked outside a rule is read as a rule's strict reading reads (5.1 of [`rules.md`](rules.md)): the possible graph at a positive place, and the certain graph at a negative one, the second part of a difference. So a selection misses no file that the graph may reach.

## 4. `self` and `siblings(self)`

1. A rule judges each **member** of its subject in turn, as section 1 of [`rules.md`](rules.md) states. Inside the rule, **`self`** names the files of the member in hand.
2. **`siblings(self)`** names the files of every other member of the same subject.
3. A selector that holds `self` or `siblings(self)` names a set only where a rule has a member in hand: in the second set of a forbid, and in the count of a bound that has a subject. Anywhere else it names none, and the rule that holds it is an error, judged on no graph.

## 5. What is not promised

- How a selector is spelled: its operators, its atoms, a list of paths, the point and the mechanisms of reach and dependents, `self` and `siblings(self)` in a rule file, and how a selector is quoted on a command line.
- An atom other than a path and a unit, such as a tag, a package that the codebase does not hold, a kind of file, or what a change touches.
- A path that names a directory, and a pattern that names several paths.
- What an import statement names, as against what a file loads: section 3 states what a file loads.
- A set that a route must avoid.
- The units that hold the files of a set, and the files of a set of units, as operators.
- The order of the files of a set, and how a set is found.

## 6. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.4 | the code alone: a set of paths, and the closed sum of `tools/model/src/selector/set.rs` |
| 1.2, 1.3 | `tools/model/src/selector/tests.rs`; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry |
| 1.5 | the property `no_answer_depends_on_order`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it, whose rules hold their selectors' paths in another order |
| 2.1 to 2.3 | `tools/model/src/selector/tests.rs`; the property `selectors_are_an_algebra`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry |
| 2.4 | the property `selectors_are_an_algebra`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it |
| 3.1 | `tools/model/src/selector/tests.rs`; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry |
| 3.2 to 3.6 | the property `selectors_are_an_algebra`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it |
| 3.7 | `tools/model/src/selector/tests.rs`; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force, on selectors whose reach and dependents are given a point, a set of mechanisms, both or neither, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry; the case `docs/spec/cases/u09-import-time-budget.md`, judged by `tools/replay/tests/it/canonical.rs` |
| 3.8 | the property `a_later_point_never_follows_fewer_edges`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for its reach alone and one wrong for its dependents alone |
| 3.9 | `tools/model/src/selector/tests.rs`; the case `docs/spec/cases/u05-selection.md`, judged by `tools/replay/tests/it/canonical.rs` |
| 4.1, 4.2 | `tools/model/src/selector/tests.rs`; `tools/model/src/rules/tests/forms.rs`, for `siblings(self)` at the grain of units; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry |
| 4.3 | `tools/model/src/selector/tests.rs`; `tools/model/src/rules/tests/forms.rs`, for a rule that is an error |
