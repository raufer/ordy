---
name: semantic
description: "How the semantic tier is used: when `cargo xtask semantic` runs, how a finding of a rule is fixed or dismissed in place, what its four exits mean, and how a rule is proposed, measured and made to gate. Use when a change is about to be called ready, when a finding of a rule under `.perch/rules/` arrives, when you write or read a dismissal, or when you propose or change a rule."
---

# The semantic tier

`cargo xtask semantic` asks a model, through the program perch, what no lint can answer about a change. A rule is one item of a file under [`.perch/rules/`](../../../.perch/rules/): a sentence that must hold of each file, each method or each test that the rule covers. "Rule" and "gate" are perch's words, said here of perch's things alone. The part's own rules are in its hub, [`tools/xtask/src/semantic/AGENTS.md`](../../../tools/xtask/src/semantic/AGENTS.md), which this file does not repeat.

Of a test's doc, each half has its own holder: the lints `TEST-005` and `TEST-017`, in the stage `source` of `verify`, hold that the doc has its three parts in their order and that the test asserts, and the rule `TEST-005.outcomes` judges what no lint can read, whether the outcomes that the list names are the ones that the body asserts.

## When it runs

1. **Once, before a change is called ready,** as `cargo xtask semantic --base origin/main`: each file that the change edited is put to each rule that covers it. A second run asks only of a file that changed since.
2. **Never at a stop, and never as a stage of `verify`:** each question is a request to a service, which costs time and money, and may not be answered.
3. **By a maintainer.** The command needs the endpoint and its key in its environment, `PERCH_BASE_URL` and `PERCH_API_KEY`, for that one command. A contributor needs no key: `cargo xtask verify` is all that a contribution owes.
4. **As advice.** Every rule in force states `gate: false`, so what the model finds is printed and fails no run. Only a rule that gates fails a run, and only under `IMPORTA_SEMANTIC=enforce`.

## A finding, and how it is answered

A finding of a rule is one line on standard output: the rule's id, the unit's place, how sure the model is, and the rule's sentence. A unit that also fires on the base's text is inherited, and one under a dismissal is dismissed; each is a note, and neither is a finding. Each finding gets one of two answers.

- **Fix the unit,** where the sentence does not hold of it.
- **Dismiss it in place, with the reason,** where the model is wrong: `// perch: ignore[ID] -- why` on a line of its own directly above the unit, with nothing between the two but comment lines and attributes, each on one line; `#` in Python. For a rule of whole files, the line stands among the comment lines that open the file.

A dismissal is counted in the run's notes, with its reason, and is never silent. One that gives no reason, names no rule of its file, stands above no unit or stands where its rule does not fire is a finding of the command's own, `[semantic]`, which fails the run under either mode. So is a rule file that does not read, and a covered file that is a link or is not text.

Two things are judged by no rule, and are held by review: a test that a macro makes, which perch does not read (a note names its file), and a rule that its own change weakens (a note names each rule that the change edits).

## The four exits

| Exit | Meaning | What to do |
|---|---|---|
| `0` | nothing that the change brought fires, or the rules in force are advice | read the findings and the notes, and answer each finding |
| `1` | a finding of the command's own, or, under `IMPORTA_SEMANTIC=enforce`, of a rule that gates | fix what the line names |
| `2` | a tool failed: perch could not be installed or started, the key was refused, or a covered file cannot be read by perch | follow the failure's own fix; a file that perch cannot read is spared with the rule's `except` |
| `3` | the far side did not answer, and nothing had fired: the run fails open | run it again later; nothing was judged |

## Proposing a rule

1. **The maintainer approves the rule first:** its sentence, what it covers and its floor. A change of a rule's sentence or floor that changes what it judges goes back to the maintainer.
2. **It lands as advice:** `gate: false`, written out, with a floor from 50 to 99.
3. **It lands with its labelled cases,** in [`.perch/rules/cases.toml`](../../../.perch/rules/cases.toml): a planted offender that must fire, and at least six exemplars that must stay quiet, with a twin in each language that the rule covers. A rule of a part's language has no labelled case: it is asked three times of every file it covers, and judged two of three.
4. **`cargo xtask semantic --calibrate` measures it** against the far side, and the pull request states each case's probability. A case that the model answers otherwise is a finding: reword the sentence until the case answers as expected. The floor is never raised to pass a case, and no case is removed for its answer.
5. **It gates only after it has been measured on this repository's own pull requests,** by a change of its own, on the maintainer's word.

## What holds this

The command holds its own contract: the tests of [`tools/xtask/src/semantic/`](../../../tools/xtask/src/semantic/AGENTS.md) and of `tools/xtask/tests/verify/semantic/`. A rule file and the cases beside it are among the files that judge a change, which [`GOVERNANCE.md`](../../../GOVERNANCE.md) says a person reads before they merge. Nothing holds when the tier is run, or that a finding was answered: each is held by the one who follows this file.
