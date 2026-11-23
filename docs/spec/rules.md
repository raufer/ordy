# The rules

What a rule says of a graph, the files that it judges, what breaks it and what proves each breach, the sign of each rule, its three verdicts, and how the breaches of two graphs are compared. A rule is written with the selectors of [`selector.md`](selector.md), over a graph as [`graph.md`](graph.md) states it. This page states what a rule means, and not how a rule is declared in a file: no command of this version judges a rule. Section 10 names what holds each statement.

## 1. Rules, their subjects and their members

1. A **rule** says something of a graph that is kept there or broken. It has an **id**: a short name, scoped to the unit that declares it and never a file's path, such as `placement/domain-loads-no-client`, so that it stays the same when files move.
2. A rule has one of three **forms**: **forbid**, **acyclic** and **bound**.
3. A rule's **subject** is a set and a **grain**. At the grain of files its **members** are the set's files, each a member that holds itself. At the grain of units they are the units that hold a file of the set, each a member that holds the files of the set that are in it.
4. A member is named by its file's path, or by its unit's name.
5. A **forbid** has a subject and a second set, and says that no member reaches a file of the second set. The second set may hold `self` and `siblings(self)` (section 4 of [`selector.md`](selector.md)).
6. An **acyclic** rule has a subject, and says that no two members reach each other.
7. A **bound** has a **count**, a set, and a **limit**, a whole number, on one **side**: its **upper side** says that the count holds at most as many files as the limit, and its **lower side** at least as many. A bound that has a subject says it of each member, and its count may hold `self` and `siblings(self)`; a bound with none says it once.
8. A bound with both sides is two rules, one for each side, and each has its own breaches, its own verdict and its own sign (section 4). The id of each is the bound's id with its side.
9. A rule follows the edges up to a point, which its key `when` names, and of the mechanisms that it names, or of every mechanism where it names none (2.9 of [`graph.md`](graph.md)). A forbid's and an acyclic rule's routes follow those edges, and so does each reach and each dependents of its sets, for the point and the mechanisms that it is not given itself (3.7 of [`selector.md`](selector.md)), and each imports and importers for the point that it is not given itself (3.11); a bound reads the graph through its sets alone.
10. A rule judges the files of its **universe**: it is judged on the graph that holds those files alone, the edges between them, and its units' files among them, so that each of its sets, routes, members and counts holds files of its universe alone.
11. A rule says one of three things of its universe: nothing of tests, and its universe is the graph's source files; that it judges the tests too, and it is the graph's files of both kinds (1.5 of [`graph.md`](graph.md)); or the universe itself, which it names (1.18). On this page a rule that says nothing of tests is one that says the first of the three, and so names no universe either.
12. So no breach of a rule that says nothing of tests names a test file, as a member, a file reached, a file of its proof or a file counted, and its judgment is the same whatever edges go from or to a test file: a rule that only some files may reach is never broken by those files' own tests.
13. A forbid may say **`direct = true`**: it then says that no member names a file of the second set (2.12 of [`graph.md`](graph.md)), by one hop and never by a route. A forbid that does not say it says what 1.5 says, of what its members reach.
14. A forbid with `direct = true` names up to its rule's point, whatever mechanisms the rule follows (2.16 of [`graph.md`](graph.md)): by the edges by an import statement of a member's files whose hop word the point includes, and by no other. Its sets follow the edges as 1.9 says.
15. So a forbid with `direct = true` finds no breach that the same forbid without it does not find, following the same edges: up to the same point, where the rule follows the edges by an import statement, naming no mechanism or naming that one. What a member names up to the rule's point, it reaches by one hop up to that point, and each certain breach of the first is a certain breach of the second; at another point the sets of the two may differ, and so may their breaches.
16. A rule with no member in its universe, such as a forbid or a bound for each member of `kind:test` in a rule that says nothing of tests, is kept, on nothing; so is a forbid whose second set holds no file of its universe.
17. A bound with no subject counts once, whatever its universe, so that its lower side is broken by a count that holds no file of the universe, such as `kind:test` in a rule that says nothing of tests.
18. A rule may **name its universe**: it gives a selector, and its universe is the set of the graph's files that the selector names, files of either kind, as a selector asked outside a rule names them (1.7 of [`selector.md`](selector.md)), in place of the source files and of the files of both kinds (1.11). The set itself says which test files the rule judges, so a rule has one universe: what a declaration that says two of the three is, is not promised (section 9).
19. The selector that names a universe **follows no edge**: it is a path, a list of paths, a unit or a kind, or the union, the intersection or the difference of two such selectors (sections 1 and 2 of [`selector.md`](selector.md)), and it holds none of reach, dependents, imports and importers, the operators that read the graph's edges (4.4), and no `self` or `siblings(self)`. So a rule's universe is one set on both readings of the rule (section 5), and the same set on every graph of the same files, kinds and units, whatever its edges.
20. A rule that names its universe is judged as 1.10 says. For each form the table says what that asks of each part of a breach: its member, the file reached or named, its proof and its count.

| Form | In the universe that the rule names |
|---|---|
| forbid | a member holds only files of the universe, the file reached is one, and so is each file of the chain between them: a route through a file outside the universe is no route |
| forbid with `direct = true` | a member holds only files of the universe, and the file named is one: what a file outside the universe names, and a file outside it that a member names, are not judged |
| acyclic | each of the two members holds only files of the universe, and each chain of the cycle passes files of the universe alone |
| bound, upper side and lower side | a member holds only files of the universe, and the count holds only files of the universe, so that a file outside it is never counted |

21. So no breach of a rule that names its universe names a file outside it, as a member, a file reached, a file of its proof or a file counted, and its judgment is the same whatever edges go from or to a file outside it: what 1.12 says of the test files of a rule that says nothing of tests holds of every file, of either kind, that the named set leaves out.
22. A universe that names no file of a graph leaves the rule no file to judge there, as a subject that names none does: a rule that has a subject then has no member, and is kept, on nothing (1.16), and a bound with no subject counts once, a count of no file (1.17). So a rule is judged on a base that holds none of its universe's files (7.1): one that has a subject has no breach there, and each breach of its head is new; a bound with no subject is broken there on its lower side, and that breach of its head is owed. A declaration whose universe names no file of the head is a finding of the declarations, as one whose subject names none is (section 9).

## 2. Breaches and their identities

1. A **breach** is what breaks a rule: for each form and side, what the table says.

| Form | A breach is | Its identity |
|---|---|---|
| forbid | a pair: a member, and a file of the second set that the member reaches | the rule's id, the member and the file |
| forbid with `direct = true` | a pair: a member, and a file of the second set that a file of the member names | the rule's id, the member and the file |
| acyclic | a pair of two members, each of which reaches the other | the rule's id and the two members, the one whose name comes first by code point first |
| bound, upper side | a member whose count holds more files than the limit, or for a bound with no subject the count itself | the rule's id, the side, and the member, or no member |
| bound, lower side | a member whose count holds fewer files than the limit, or for a bound with no subject the count itself | the rule's id, the side, and the member, or no member |

2. Two breaches of one identity are one breach.
3. The identity holds no proof, no number and no certainty, so a breach whose chain or count is another on another graph is the same breach.

## 3. Proofs

1. Every breach carries its **proof**, as the table says.

| Form | Its proof |
|---|---|
| forbid | the chain from the member's files to the file (3.6 of [`graph.md`](graph.md)) |
| forbid with `direct = true` | the one edge by which a file of the member names the file: of the member's files that name it, the one whose path comes first, then the file |
| acyclic | the cycle: the chain from the first member's files to the second's, and the chain from the second's back to the first's |
| bound, upper side | how many files the count holds, and those files |
| bound, lower side | how many files the count holds, and how many it lacks: the limit less that number |

2. A proof is read on the reading of the graph that found its breach: a certain breach's on the lenient reading, a possible breach's on the strict one (section 5).

## 4. Signs

1. Each **position** of a rule, a place where it names a set or reads the graph, has a **sign**: it is **positive** where a larger set, or a graph with more edges, makes the rule stricter, and **negative** where either makes it looser.
2. The subject of each form is positive, and so are the second set of a forbid and the count of a bound's upper side. The count of a bound's lower side is negative.
3. A forbid and an acyclic rule read the graph at a positive position, where they ask what their members reach, or, for a forbid with `direct = true`, what they name.
4. Inside a set, each part of a union and of an intersection, the argument of reach, of dependents, of imports and of importers, and the first part of a difference keep the sign of their place; the second part of a difference takes the other sign. Reach, dependents, imports and importers read the graph at the sign of their place.
5. A rule's **sign** follows from where it reads the graph. A rule that reads it at positive positions alone **holds on smaller graphs**: kept on a graph, it is kept on every graph of the same files with fewer edges. A rule that reads it at negative positions alone **holds on larger graphs**: kept on a graph, it is kept on every graph of the same files with more edges. A rule that never reads it holds on both, and of a rule that reads it at both signs neither is known.
6. So the lower side of a bound whose count reads the graph at positive places alone, and whose subject reads no graph, holds on larger graphs, the reverse of a forbid and of an acyclic rule; where its count reads the graph at both signs, or its subject reads the graph too, neither is known. Each side of a bound with both sides has its own sign (1.8).
7. `self` and `siblings(self)` read the graph where the subject's set reads it, at the sign of the place where they stand: on one reading of the rule (section 5), a name that stands at a negative place names the member in hand as the other reading gives the subject.
8. A rule's point gives it no sign of its own: a later point follows more edges (2.10 of [`graph.md`](graph.md)), as a graph with more edges does. So the same rule with a later point finds, on each reading, every breach that it finds with an earlier one where it holds on smaller graphs, and no breach that it does not find with the earlier one where it holds on larger graphs.
9. A rule's universe gives it no sign of its own: a file's kind is no edge, so a graph of the same files with more edges or fewer has the same universe, and a rule's sign is the same whatever its universe.
10. The place where a rule names its universe is a position (4.1): 4.11 gives its sign for the forms, and the signs of a rule, that its table names, and for any other no sign is stated. It follows no edge (1.19), so it adds nothing to the rule's sign (4.5): 4.9 holds of a universe that a rule names as of a file's kind.
11. Of two universes of one graph, the **wider** holds every file of the other, as the files of both kinds hold the source files. A wider universe holds more files and more edges between them, at once: a set whose reads of the graph each stand at the sign of the set's own position (4.4) holds every file that it held, and any other set may lose one. So the sign of the position follows the rule's form and its own sign (4.5), as the table says.

| Form | With a wider universe |
|---|---|
| forbid, on loads or with `direct = true`; acyclic; bound, upper side | stricter, where the rule holds on smaller graphs or on both: on each reading it finds every breach that it finds with the narrower universe, each certain one certain. Of a rule of any other sign, it is not stated which |
| bound, lower side, with no subject | looser, where the rule holds on larger graphs or on both: on each reading it finds no breach that it does not find with the narrower universe. Of a rule of any other sign, it is not stated which |
| bound, lower side, with a subject | not stated, whatever the rule's sign: its members grow with the universe, which may break it, and each count grows with it, which may keep it |

12. So a forbid, an acyclic rule or an upper side that holds on smaller graphs or on both, said to judge the tests too, finds every breach that it finds saying nothing of tests.

## 5. Verdicts

1. A rule is judged on two **readings** of a graph. Its **strict reading** reads the possible graph at every positive position and the certain graph at every negative one. Its **lenient reading** reads the certain graph at every positive position and the possible graph at every negative one.
2. A rule is **kept** when its strict reading finds no breach, **broken** when its lenient reading finds a breach, and **possibly broken** otherwise. These are its three **verdicts**.
3. A breach that the lenient reading finds is **certain**, and one that the strict reading alone finds is **possible**. Every breach that the lenient reading finds, the strict reading finds too.
4. A rule kept is kept on every graph between the certain and the possible graph (2.5 of [`graph.md`](graph.md)). A rule broken is broken on each of them, by every one of its certain breaches.
5. Learning more of the same code never turns a kept rule into a broken one, or a broken rule into a kept one: a possible edge found certain, or found to be absent, leaves a kept rule kept and a broken rule broken.
6. A rule's judgment lists every breach that its strict reading finds, each once, as certain or possible, with the proof of the reading that found it (3.2).

## 6. On the unit graph

1. A rule that holds on smaller graphs, and that the strict reading of the unit graph (4.3 of [`graph.md`](graph.md)) keeps, is kept on the graph.
2. A breach on the unit graph proves nothing of the graph.
3. A rule that holds on larger graphs alone, or of which neither is known (4.5), is judged on the graph alone.
4. The unit graph is followed as the graph is, up to the rule's point and with its mechanisms (4.6 of [`graph.md`](graph.md)), so 6.1 to 6.3 hold whatever edges a rule follows.
5. The unit graph of a rule is that of the graph of its universe (1.10), on which a file names what 4.7 of [`graph.md`](graph.md) says, so 6.1 to 6.3 hold of the files that a rule judges, and of a forbid with `direct = true`.

## 7. Two graphs

1. Two graphs, a **base** and a **head**, are compared under one set of rules, the head's: each rule is judged on the base and on the head.
2. Each breach of the head has a **state**: **new** or **owed**. A certain breach of the head is new when no certain breach of the base has its identity, and a possible breach of the head is new when no breach of the base has its identity; a breach that is not new is owed.
3. A breach of the upper side of a bound is new, too, when its count holds more files than the count of the base's breach of the same identity on the same reading: the count is held as a ratchet, never above the larger of the limit and the base's count, a certain breach's against the lenient reading's and a possible breach's against the strict reading's.
4. A breach is compared by its identity alone (2.3): a breach whose chain is shorter on the head than on the base is owed.

## 8. Order

1. No answer of this page depends on order: the breaches of a rule, their proofs, its verdict, its sign and each breach's state are the same whatever order the graph's files, edges and units, the paths of a selector and the rules were given in.

## 9. What is not promised

- How a rule is declared: its file, its keys and their spelling, and how the id of each side of a bound is spelled.
- A set that a route must avoid.
- How a rule says that it judges the tests too, and how it names its universe; a declaration that says two of the three of 1.11, and one whose universe names no file, each a finding of the declarations; a universe that follows edges, named with reach, dependents, imports or importers; and a universe named by a folder or by a pattern, which holds whatever files that names as files come and go, which waits on what [`selector.md`](selector.md) section 5 does not promise: named by a list of paths, a universe is the files listed.
- A declaration whose subject names no file, which is a finding of the declarations.
- How a rule's point and mechanisms are declared, and the point of a rule whose declaration names none; the hop word and the mechanism of each hop of a chain, as a proof would show them.
- A bound on a measure, as against the size of a set; and, in the proof of an upper side, which part of the count adds most to it.
- Doors, grants, exceptions, a rule's mode, a state other than new and owed, and the verdict of a rule that could not be judged.
- The cause of a new breach, a cut, and an item of work.
- Which breaches a codebase is counted as owing, and how they are counted.
- The order in which breaches are listed, and how a rule is judged: whether on the unit graph first, among others.

## 10. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.2 | the code alone: an id is text, and a form one of the closed sum of `tools/model/src/rules/rule.rs`; that an id stays when files move, no test |
| 1.3 to 1.8, section 2's table, 3.1 | `tools/model/src/rules/tests/forms.rs`; the property `names_each_breach_in_its_canonical_form`, in `tools/model/src/laws/tests/caught.rs`, for each identity's form on every size the strategies draw; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry |
| 1.9 | `tools/model/src/rules/tests/forms.rs`, for a forbid, an acyclic rule and a bound that follow the edges up to a point, a forbid whose mechanisms leave an edge out, and a bound declared with its mechanisms; `tools/model/src/laws/tests/caught.rs` and `tools/model/src/laws/tests/apart.rs`, as for 1.3 to 1.8, on rules that follow the edges up to each point and of each set of mechanisms; the cases `docs/spec/cases/u01-first-hour.md`, `docs/spec/cases/u02-layered-monorepo.md` and `docs/spec/cases/u09-import-time-budget.md`, judged by `tools/replay/tests/it/canonical.rs` |
| 1.10 to 1.12, 1.16, 1.17 | `tools/model/src/rules/tests/judged.rs`, for a forbid, an acyclic rule and a bound on a graph with a test file, each also said to judge the tests too, rules with no member, a forbid whose second set holds no file, and a bound with no subject, in their universe; `tools/model/src/selector/tests/naming.rs`, for a test file named by no selector of a rule that says nothing of tests; the property `a_rule_that_says_nothing_never_judges_a_test`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for each of its checks; `tools/model/src/laws/tests/caught.rs` and `tools/model/src/laws/tests/apart.rs`, as for 1.3 to 1.8, on graphs with test files and rules of each universe, the reading red where the model judges the tests of a rule that says nothing of them; the cases `docs/spec/cases/u03-moved-contracts.md` and `docs/spec/cases/u08-bounds-for-each-member.md`, judged by `tools/replay/tests/it/canonical.rs`, which also catches an implementation that judges tests by default |
| 1.13, 1.14, the tables' rows of a forbid with `direct = true` | `tools/model/src/rules/tests/judged.rs`, for a forbid with `direct = true` on a graph whose edges are of each hop word and mechanism, up to two points, and one at the grain of units proved by its first file that names; `tools/model/src/laws/tests/caught.rs` and `tools/model/src/laws/tests/apart.rs`, as for 1.3 to 1.8, the reading red where the model takes a parent package for a name or its names ignore a rule's point; the case `docs/spec/cases/u03-moved-contracts.md`, judged by `tools/replay/tests/it/canonical.rs` |
| 1.15 | the property `what_a_file_names_it_reaches`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation whose forbids with `direct = true` breach where a file of the second set names the member |
| 1.18, 1.19 | the code alone: a universe is one of the closed sum `Universe` of `tools/model/src/rules/universe.rs`, and the selector that names one is its `Plain`, which holds no operator that follows an edge and no name of a member; `tools/model/src/rules/tests/universes.rs`, for each operator of that selector, each selector that it refuses, and a universe named by kind, judged as the universe of that kind, which holds 1.11's three as one; `tools/replay/tests/it/planted/universe.rs`, for a case's rule that gives `universe` with `tests`, and for a `universe` that follows an edge or names a member, each refused at its line |
| 1.20 to 1.22 | `tools/model/src/rules/tests/universes.rs`, for each row of 1.20's table, a bound with a subject and with none, a universe that names no file, and a forbid and a lower side with no subject, each judged on a base that holds none of its universe's files, the first's breach of the head new and the second's owed; the property `a_rule_judges_no_file_outside_the_universe_that_it_names`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for each of its checks; `tools/model/src/laws/tests/caught.rs` and `tools/model/src/laws/tests/apart.rs`, as for 1.3 to 1.8, on rules that name their universe, the reading red where the model ignores a universe that a rule names; the case `docs/spec/cases/u03-moved-contracts.md`, judged by `tools/replay/tests/it/canonical.rs`, which also catches an implementation that ignores a universe that a rule names |
| 2.2 | the code alone: breaches are kept by their identity |
| 2.3 | `tools/model/src/rules/tests/states.rs`; the property `a_head_is_compared_with_its_base_by_identity`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it |
| 3.2 | `tools/model/src/rules/tests/verdicts.rs`; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry, for every form and grain, a bound's count included; the property `lists_every_breach_as_the_model_does`, in `tools/model/src/laws/tests/laws.rs` and `tools/model/src/laws/tests/caught.rs`, for an implementation against the model |
| 4.1 to 4.7 | `tools/model/src/rules/tests/signs.rs`, which also holds 4.6's two conditions, on the count and on the subject, and imports, importers, a kind and a forbid with `direct = true` at their signs; `tools/model/src/rules/tests/verdicts.rs`, for the strict reading of a difference's second part and for `self` there (4.7); `tools/model/src/selector/tests.rs`, for the binding flipped with it; the property `a_rule_holds_where_its_sign_says`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it |
| 4.8 | the property `a_later_point_never_follows_fewer_edges`, in `tools/model/src/laws/tests/laws.rs`, on the model, on an implementation wrong for the rules that hold on smaller graphs alone, and on one wrong for those that hold on larger graphs alone |
| 4.9 | the code alone: the sign of `tools/model/src/rules/sign.rs` reads no universe; the property `a_rule_holds_where_its_sign_says`, in `tools/model/src/laws/tests/laws.rs`, on graphs with test files and rules of each universe |
| 4.10 | the code alone: the sign of `tools/model/src/rules/sign.rs` reads no universe, and `Plain` holds no operator that follows an edge; the property `a_rule_holds_where_its_sign_says`, in `tools/model/src/laws/tests/laws.rs`, on rules of each universe, those that name theirs among them |
| 4.11, 4.12 | the property `a_wider_universe_is_stricter_or_looser_as_the_form_says`, in `tools/model/src/laws/tests/laws.rs`, on the model, on an implementation wrong for the table's first row alone and on one wrong for its second alone, the two universes of 4.12 among those it draws; `tools/model/src/rules/tests/universes.rs`, for a rule of each kind of which the table states nothing, kept, broken and kept again, or broken, kept and broken again, as its universe widens; `tools/model/src/laws/tests/wider.rs`, where the property meets its premise for each form at each sign that its row names, and claims nothing at any other sign nor of a lower side that has a subject, of which the claim of its form would be false |
| 5.1 to 5.3 | `tools/model/src/rules/tests/verdicts.rs`; the property `verdicts_are_three_valued`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry |
| 5.4, 5.5 | the property `verdicts_are_three_valued`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it |
| 5.6 | `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry; the property `lists_every_breach_as_the_model_does`, in `tools/model/src/laws/tests/laws.rs` and `tools/model/src/laws/tests/caught.rs`, for an implementation against the model |
| 6.1 to 6.4 | `tools/model/src/rules/tests/verdicts.rs`, which also holds that a lower side may be asked of the unit graph, and, for 6.4, a rule shown kept on the unit graph up to its point that every edge would not show; the property `the_unit_graph_proves_kept_alone`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it |
| 6.5 | `tools/model/src/rules/tests/verdicts.rs`, for a rule kept on the unit graph of its sources that the unit graph of every file would not show, and a forbid with `direct = true` asked of the unit graph; the properties `a_rule_that_says_nothing_never_judges_a_test` and `a_rule_judges_no_file_outside_the_universe_that_it_names`, in `tools/model/src/laws/tests/laws.rs`, each on an implementation that makes a rule's unit graph from every file |
| 7.1 to 7.4 | `tools/model/src/rules/tests/states.rs`, which also holds 7.3's reading; the property `a_head_is_compared_with_its_base_by_identity`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it, against the model's readings of the base; `tools/model/src/laws/tests/caught.rs`, where the model's lists are held equal to the pages' definitions read by brute force on graphs of two to six files, every size the strategies draw, and `tools/model/src/laws/tests/apart.rs`, where that reading is red on each fault the model is made to carry |
| 8.1 | the property `no_answer_depends_on_order`, in `tools/model/src/laws/tests/laws.rs`, on the model and on an implementation wrong for it |
