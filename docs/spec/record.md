# The record

What a run leaves for a program to read: the run's record, with the record of each rule that it judged and of each finding. This page states version 0 of the format, in the words of [`rules.md`](rules.md) and [`graph.md`](graph.md). No command of this version writes a record. Section 10 names what holds each statement.

## 1. A record

1. A run's **record** is one JSON object that says which revision a run judged, which rules it was asked to judge, and what it found.
2. A file of records holds one record on each line, written in UTF-8, each line ended by one line feed. A line that holds nothing is no record.
3. A reader reads each field by its name; the order of the fields and the spacing are not promised.

A record:

```json
{"format_version":0,"producer":"importa 0.1.0","commit":"c2","base":"c1","rules":[{"id":"billing/ledger-stays-pure","mode":"hold","verdict":"broken"},{"id":"billing/no-cycles","mode":"report","verdict":"kept"}],"findings":[{"code":"billing/ledger-stays-pure","mode":"hold","verdict":"broken","state":"new","message":"billing/ledger can now load billing/client.","span":{"file":"billing/ledger/post.py","line":3},"chain":[{"file":"billing/ledger/post.py","line":3,"imports":"billing/client.py","edge":"certain"}],"why":"A ledger states its rules in its own words.","fix":"Call the client from the application through a port.","fingerprint":["billing/ledger","billing/client.py"]}]}
```

## 2. The fields of a record

| Field | Type | Present | Meaning |
|---|---|---|---|
| `format_version` | whole number | always | The version of this format: `0`. Section 5. |
| `producer` | text | always | What wrote the record: a program's name and its version, one space apart, such as `importa 0.1.0`. |
| `commit` | text | always | The revision whose code the run judged: its graph is the **head** (7.1 of [`rules.md`](rules.md)). |
| `base` | text | when the run compared its head with a base | The revision whose graph is the **base** that each finding's state is against. |
| `rules` | list | always | A **rule's record** for each rule that the run was asked to judge (section 3). |
| `findings` | list | always | A **finding's record** for each breach that the run found (section 4). |

A text is never empty. A rule that was asked and has no finding was kept or not judged, as its own record says: a finding that is absent is never read as a rule that was not asked.

## 3. A rule's record

| Field | Type | Meaning |
|---|---|---|
| `id` | text | The rule's id (1.1 of [`rules.md`](rules.md)). |
| `mode` | text | The rule's mode: `report` or `hold`. |
| `verdict` | text | The rule's verdict: `kept`, `possibly_broken`, `broken` or `not_judged`. |

1. A rule's **mode** says what it does with its breaches: `report` records them, and `hold` refuses those that are new.
2. `kept`, `possibly_broken` and `broken` are the three verdicts of section 5 of [`rules.md`](rules.md). `not_judged` says that the run could not judge the rule.

## 4. A finding's record

A **finding** is one breach that a run found (2.1 of [`rules.md`](rules.md)), as one diagnostic.

| Field | Type | Present | Meaning |
|---|---|---|---|
| `code` | text | always | The id of the rule that the breach breaks. |
| `mode` | text | always | That rule's mode. |
| `verdict` | text | always | `broken` when the breach is certain, and `possibly_broken` when it is possible (5.3 of [`rules.md`](rules.md)). |
| `state` | text | always | The breach's state: `new`, `owed`, `accepted` or `design`. |
| `message` | text | always | What was found, as one line that stands alone. |
| `span` | object | always | Where the author acts: `file`, a path (1.1 of [`graph.md`](graph.md)), and `line`, a whole number from `1`. |
| `chain` | list | always | The breach's chain (3.6 of [`graph.md`](graph.md)), as one **hop** for each of its edges, in the route's order. The list is empty for a breach whose proof is no chain. |
| `why` | text | when the rule says why it holds | Why the rule holds, as its author wrote it. |
| `fix` | text | when the rule says how to mend a breach | What to do, as the rule's author wrote it. |
| `fingerprint` | list of text | always | With `code`, the breach's identity (2.1 of [`rules.md`](rules.md)): for a forbid, the member and the file that it reaches; for an acyclic rule, its two members, the one whose name comes first by code point first; for a bound, its member, or nothing for a bound with no subject. |

A hop:

| Field | Type | Meaning |
|---|---|---|
| `file` | text | The path of the file that the edge goes from. |
| `line` | whole number | The line of `file`, from `1`, that states the edge. |
| `imports` | text | The path of the file that the edge goes to. |
| `edge` | text | `certain` or `possible` (2.2 of [`graph.md`](graph.md)). |

1. `new` and `owed` are the states of 7.2 of [`rules.md`](rules.md). A breach is **accepted** when a declaration takes it on, with a reason, to be cleared later, and it is **design** when a declaration says that its route is the architecture.
2. The **cause** of a new breach is the edges that the head holds on its chain and the base does not. The `span` of a new breach of a forbid is at the first of them.
3. Two findings of one record are of one breach exactly when their `code` and their `fingerprint` are the same.
4. Where a record is compared with answers that name modules, as import-linter's do, each name of a fingerprint is read as the **module** that it names: its ending `.py` or `.pyi` is dropped, and with it a last name `__init__` that follows a folder, and then each `/` is read as `.`. So `billing/client.py`, its stub `billing/client.pyi`, `billing/client/__init__.py` and the unit `billing/client` each name `billing.client`. A name is read from the codebase's top.

## 5. The format's version, and a reader's duties

1. Every record carries its **format version**, `format_version`, a whole number. It is `0`. The committed schema of a record carries the same number in its file name, `crates/formats/schemas/record.v0.json`, and in the format that it states as its `$id`, `record.v0`. A reader reads it in its plain spelling alone, digits with no sign, fraction or exponent, so a record that writes it `0.0`, `-0` or `1e-400` is not of version 0, and neither is one that gives the text `"0"`. The schema states the version as a number, which JSON Schema compares by its value, so a record that writes it `0.0` meets the schema: meeting the schema is necessary and not sufficient, and the plain spelling is the reader's rule alone.
2. **A reader ignores a field that it does not know.** A later release may add a field to a record, to a rule's record, to a finding's, to a span or to a hop, and adding one never raises the number.
3. **A reader refuses a record whose `format_version` it does not know,** and reads no other field of it.
4. **A reader refuses a record that gives a field a value outside those that sections 3 and 4 list for it.**
5. The number is raised for a change that a reader of version 0 would misread, of each kind that 3.3 of [`output.md`](output.md) lists for the output. Before the first release no reader exists, and no change raises it.
6. A record's **depth**, the levels of objects and lists that it nests with its own object counted, is 64 at most. **A reader refuses a deeper record for its depth,** before it reads its version.

## 6. What a record holds together

A reader refuses a record that does not hold each of these.

1. No two rules' records have one id.
2. The `code` of each finding is the id of a rule's record, and the finding's `mode` is that rule's.
3. A rule that is kept or not judged has no finding; a rule that is broken has a finding that is `broken`; a rule that is possibly broken has a finding, and none that is `broken`.
4. No two findings are of one breach (4.3).
5. A record with no `base` holds no finding that is `owed`.

## 7. Order

1. A reader does not rely on the order of `rules` or of `findings`: two records that list the same members in two orders say the same.

## 8. Comparing records with recorded answers

Records are held against answers recorded elsewhere, an **oracle**'s, such as import-linter's verdicts.

1. A comparison is over the oracle's commits: each must be answered by a record, and is compared rule by rule. A commit that a record alone answers changes no outcome.
2. Its outcome is **equal** when the records answer what the oracle answers; an **explained superset** when they answer more and an explanation covers each extra; and **unexplained** when a difference is left.
3. A superset is the records saying more, never less. An explanation covers an extra of the records alone: a breach that the oracle lacks; a verdict that says more broken than the oracle's, kept then possibly broken then broken, where no such breach accounts for it; a rule that the oracle does not answer and that a record judges; or a verdict of a record's where the oracle has none.
4. Where the records say less, a commit, a rule or a breach of the oracle's that they lack, a verdict that says less broken, or no verdict where the oracle has one, the difference is unexplained whatever the explanations say, and an explanation that names it is a difference too. A rule that neither side judged, the oracle's `not_judged` or `invalid` beside a record's `not_judged`, is equal there.
5. A commit of the oracle's that no record answers is a difference that no explanation covers, and an explanation that names a commit and no rule is refused. A run that cannot judge a commit answers it with each rule `not_judged`, which is an answer and not an absence.
6. An explanation that covers nothing is a difference.
7. Two breaches are one when their rule's id and their fingerprints, read as 4.4 says, are the same; an acyclic rule's two members are compared in the order of 2.1 of [`rules.md`](rules.md), whatever order either side gives them in. A comparison is at the grain of the oracle's answers, modules, so a record's findings are read as pairs of modules, and findings that name one pair are one breach: a record that finds a file and its stub says what the oracle says of their module. An acyclic pair that a record gives in both orders is one breach given twice, by 2.1 of [`rules.md`](rules.md), and gives no outcome, at each commit that both sides answer; a commit that the records alone answer is not read for breaches. An explanation's fingerprint is read as 4.4 says, and its pair in order at a commit where the oracle says that the rule is acyclic, as the sides' are there, and as given elsewhere; one pair of such a rule explained twice, once in each order, gives no outcome.
8. A comparison whose oracle failed at any commit, or in which the oracle judges no rule, kept, possibly broken or broken, at a commit that both sides answer, gives no outcome, whatever the explanations say. Two sides that do not judge one rule are equal there (8.4), and a comparison in which no verdict was compared has no outcome.

## 9. What is not promised

- That an object holds only the fields this page lists: fields are added (section 5).
- The order of the fields, and of the members of `rules` and `findings` (section 7).
- The wording of `producer` after the program's name, of `message`, of `why` and of `fix`.
- A cut and an item of work; a bound's proof, its count and what it lacks; when the file that an edge loads is loaded, and by what mechanism an edge is known.
- Where a rule's mode, the verdict `not_judged`, the states `accepted` and `design`, and the cause of a new breach are defined: [`rules.md`](rules.md) does not state them, so this page defines each as far as a record uses it (3.1, 3.2, 4.1, 4.2), and once that page states one, its definition is that page's and leaves this one.
- What a run is asked, and how: no command of this version writes a record, or takes a base.
- How records are stored, gathered or exported.
- The module of a name for a codebase whose top package lies below a folder of its top (4.4).
- The form of an explanation, and the wording of a comparison's report.

## 10. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.3, sections 2, 3 and 4 | `crates/formats/src/record/tests/read.rs`, which reads a record with every field and with each optional field absent, and refuses one that lacks each field that is always present; `crates/formats/src/record/tests/schema.rs`, for the schema of each table |
| 1.2 | `tools/replay/src/records/tests.rs`, which reads a file of records and refuses a line that is not one |
| the example of section 1 | `crates/formats/src/record/tests/schema.rs`, which reads the example from this page, with the reader and against the committed schema |
| 4.3 | `crates/formats/src/record/tests/read.rs`, with 6.4 |
| 5.1 | `crates/formats/src/record/tests/schema.rs`, for the number in the file's name and the format that the schema states; `crates/formats/src/record/tests/read.rs`, for the plain spelling and each spelling that is not; `crates/formats/src/record/tests/schema.rs`, for a record that writes the version `0.0`, which meets `record.v0.json` and which the reader refuses |
| 5.2 to 5.4, 5.6 | `crates/formats/src/record/tests/read.rs` |
| 5.5 | `OUT-003`: `cargo xtask gen` refuses each such change to the committed schema, and `cargo xtask verify` judges the committed schema that a change touches against the base's, as for the output; for another meaning, no test: it is the rule for whoever changes the format |
| section 6 | `crates/formats/src/record/tests/read.rs`, a record planted for each statement |
| 7.1 | `crates/formats/src/record/tests/read.rs` |
| 4.1, 4.2 | no test: definitions, which no answer of this version gives |
| 4.4 | `tools/replay/src/records/tests.rs`, for each form of a name; `tools/replay/src/command/tests/outcomes.rs`, for a breach spelled by paths against one spelled by modules |
| 8.1, 8.5 | `tools/replay/src/compare/tests/sides.rs` and `tools/replay/src/compare/tests/differences.rs`, for a commit that a record alone answers; `tools/replay/src/explained/tests.rs`, for an explanation that names a commit and no rule |
| 8.2, 8.6 | `tools/replay/src/compare/tests/differences.rs` and `tools/replay/src/compare/tests/explanations.rs` |
| 8.3, 8.4 | `tools/replay/src/compare/tests/explanations.rs`, which plants each place where the records say less beside an explanation of it, and the three pairs of a rule with no verdict on one side or both |
| 8.7 | `tools/replay/src/compare/tests/differences.rs` and `tools/replay/src/import_linter/tests.rs`, for both orders; `tools/replay/src/command/tests/outcomes.rs`, for both spellings; `tools/replay/src/explained/tests.rs` and `tools/replay/src/compare/tests/acyclic.rs`, for an explanation's fingerprint and its order; `tools/replay/src/records/tests.rs` and `tools/replay/src/command/tests/outcomes.rs`, for a file and its stub; `tools/replay/src/compare/tests/sides.rs`, for an acyclic pair given twice |
| 8.8 | `tools/replay/src/compare/tests/sides.rs` and `tools/replay/src/command/tests/failures.rs` |
