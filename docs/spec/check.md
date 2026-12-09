# The check

What `ordy check` answers of a change: the rules that it holds, judged on the graph of the change's head and on the graph of its base, each breach of the head with its state, `new` or `owed`, and whether the change may go in. The answer is a record, as [`record.md`](record.md) states one; the rules and their states are those of [`rules.md`](rules.md), judged on the graphs of [`graph.md`](graph.md). This page states the check in its **native** reading; with `--compat`, `check` reads import-linter's contracts instead, as [`compat.md`](compat.md) states. The tree of 6.1 of [`output.md`](output.md) lists the command. Section 8 names what holds each statement.

## 1. The command

1. `ordy check [<folder>] [--base <revision>] [--at <revision>] [--exit-zero]` judges a change: the rules of section 3, on the graph of its head and on the graph of its base (section 2), as section 7 of [`rules.md`](rules.md) compares two graphs. It answers with a record (section 4). Its effect is `read`.
2. The folder is given and read as `profile` reads it (1.2, 1.3, 1.5, 1.7 and 1.8 of [`profile.md`](profile.md)), and refused for the same reasons: `invalid_word`, `unknown_folder`, `no_repository`, `inside_repository`, `bare_repository`, `unreadable_folder`, `not_a_tree` and `unbuilt_graph`. The line's `args` carry `folder`, `base` and `at` as each was given, cut as 8.3 of [`output.md`](output.md) says, where it was, and `exit_zero` as `true` where the switch was given.
3. `--base` and `--at` each take a revision, and are refused `invalid_option_use` given twice or with no value (5.1 of [`output.md`](output.md)). Neither is taken with `--compat`, and `--config` is taken with `--compat` alone: each is then refused `invalid_option_use`, its `why` `reading`.
4. `--exit-zero` is a switch, taken in both readings (section 5).

## 2. The head and the base

1. With no `--at`, the **head** is the files of the folder's working tree as they stand, with work that no commit holds, as `profile` reads them (1.7 of [`profile.md`](profile.md)). With `--at <revision>`, it is the files that the history records for that revision, read with no checkout, as `profile --at` reads them (1.9 of [`profile.md`](profile.md)), and the working tree is not read.
2. The **head's commit** is the revision that `--at` names, or the commit that `HEAD` names where `--at` is not given. A repository whose `HEAD` names no commit, as one with no commit yet, is refused `no_such_revision`, its `details.revision` `HEAD` and its `details.option` `--at`.
3. `--base <revision>` names a revision as `--at` does. The **base** is not that revision but each **merge base** of it and the head's commit, as `git merge-base --all` gives them: each commit that both reach through their parents, itself among them, that no other such commit reaches. So a base named by a branch that has moved on since the head left it is the commit where the head left it, and the branch's work since then is no part of the change.
4. With no `--base`, the revision is the **default branch** of the history's remote: `refs/remotes/<remote>/HEAD`, which `git clone` writes, where `<remote>` is the remote of the current branch's upstream, where the branch has one, and `origin` otherwise. Where the history holds no such reference, the check is refused `no_default_base`, with the code `not_found` and the exit `3`: `details.remote` names the remote, and its fix names `--base origin/main` and what to fetch in CI. No branch's name is guessed: its next actions are a check against each branch of that remote named `main`, `master` or `dev` that the history holds, where 8.5 of [`output.md`](output.md) lets a command line carry it, then the description of the leaf and the list of every leaf.
5. A revision that `--base` or `--at` names and that the history does not hold is refused `no_such_revision` where the history is whole, and `shallow_history` where it is cut, as 1.10 of [`profile.md`](profile.md) says; the base's and the head's trees are refused `missing_objects` and `invalid_path` as 1.10 there says. Each of the four holds `details.option`, `--base` or `--at`, the option that named the revision, or that would have named it.
6. Where both revisions are found and have no merge base, the check is refused `shallow_history` where the history is cut, so that the merge base may stand before the cut, with `details.revision` the base asked and `details.option` `--base`; and `no_merge_base`, with the code `not_found` and the exit `3`, where the history is whole, so that the two share no history, as an orphan branch does not.
7. A history that is cut and gives a merge base is read as one that is whole: the check runs, and the record's `base.shallow` says that the history is cut (section 2 of [`record.md`](record.md)).
8. With several merge bases, each is a graph of the base: the rules are judged on each, and a breach of the head is owed where any base owes it (7.13 of [`rules.md`](rules.md)).
9. The base's graph is built from the history as `profile --at` builds one (1.79 of [`graph.md`](graph.md)), whatever the base's working tree holds: no file of the folder as it stands takes part.
10. The files of the head and of each base are paired across the moves that git's rename detection finds from the base's commit to the head, the working tree's files among them (7.11 of [`rules.md`](rules.md)): so a file that the change moves keeps the breaches that it owed, each compared through the pairing (7.12 there).

## 3. The rules and the configuration

1. The check holds the two **default rules** of section 11 of [`rules.md`](rules.md), `ordy/no-cycle-at-import` and `ordy/no-missing-import`, each in the mode `hold` (3.1 of [`record.md`](record.md)). No file declares them, and no option changes them.
2. The **configuration** is looked for at the repository's top alone: the file `ordy.toml` there, or the table `[tool.ordy]` of the top's `pyproject.toml`. No folder above the top and none beneath it is read for one.
3. Where both stand, the check is refused `two_configurations`, with the code `invalid_input` and the exit `6`: `details.folder` holds the folder as it was given. Its fix is to keep one.
4. An `ordy.toml`, or a top's `pyproject.toml`, that does not read as TOML is refused `invalid_configuration`, with the code `invalid_input` and the exit `6`: `details.file` holds the file by its path from the top, and `details.why` the parser's words.
5. This version knows no key of a configuration. One that holds a key is refused `unknown_key`, with the code `invalid_input` and the exit `6`: `details.file` holds the file, and `details.key` the first key of the configuration, in the file's order, as written there; under `[tool.ordy]`, the key under the table. An empty `ordy.toml`, and an empty `[tool.ordy]` table, are read, and the two default rules hold as they hold with no configuration.
6. The record's `configuration` names the configuration read, and is absent where none was found (section 2 of [`record.md`](record.md)).
7. A rule that holds missing names where 1.38 of [`rules.md`](rules.md) refuses them is judged on no graph: its record says that it was not judged, and why (3.3 of [`record.md`](record.md)), and the check exits `4` (5.1). No default rule is such a rule.

## 4. What it answers

1. A check answers with a record, `record.v0` (section 2 of [`record.md`](record.md)): the head's commit, with `working` where the working tree was read; the base; the configuration read; each rule with its verdict on the head and its counts; the new breaches, as findings; the owed breaches and the base's breaches that the head pays, each bounded at 20; and the head's profile in a few lines.
2. Each rule is judged on the head, and on each graph of the base: each breach of the head has its state, each new breach of a forbid or an acyclic rule its cause, and each breach of a base that the head no longer has is paid (section 7 of [`rules.md`](rules.md)). A rule's verdict is its verdict on the head (5.3 of [`rules.md`](rules.md)).
3. A file that the change adds or changes, and that is not read whole on the head (5.1 and 5.2 of [`profile.md`](profile.md)), refuses the check `unread_change`, with the code `invalid_input` and the exit `6`: the graph may lack its edges, so that no rule can be judged whole of the change. A file is changed where a graph of the base lacks it at its path, or holds other bytes there. `details.folder` holds the folder as it was given, `details.files` the first ten such files by their paths, in the order of the paths, each written as the tree writes a path and joined by `, `, and `details.count` how many there are. A file not read whole that the change does not touch refuses nothing: the profile's lines count it (4.4).
4. The record's `profile` holds the head's profile in a few lines, each part as a profile holds it (section 2 of [`profile.md`](profile.md)): how many files of each kind, the roots used, the missing imports, the cycles at import with the largest, and the files not admitted, those capped and the environments left out (section 5 of [`profile.md`](profile.md)).
5. After a result the next actions are, first, `ordy check --compat` where the top holds import-linter's contracts, as 2.1 of [`compat.md`](compat.md) finds them; then the description of `check`, and the list of every leaf. The check never takes the compatible reading by itself.

A result:

```json
{"format_version":1,"ok":true,"command":"ordy check","args":{},"result":{"format_version":0,"producer":"ordy 1.2.3","commit":"5e1f9b2c0d4a6e8f1b3c5d7e9f0a2b4c6d8e0f1a","working":true,"base":{"asked":"origin/main","from":"default","commits":["9a0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b"],"shallow":false},"rules":[{"id":"ordy/no-cycle-at-import","mode":"hold","verdict":"broken","new":{"certain":1,"possible":0},"owed":{"certain":0,"possible":0},"paid":{"certain":0,"possible":0}},{"id":"ordy/no-missing-import","mode":"hold","verdict":"kept","new":{"certain":0,"possible":0},"owed":{"certain":0,"possible":0},"paid":{"certain":0,"possible":0},"undecided":{"total":0,"installed":0,"caught":0,"in_a_module":0,"no_module_name":0,"installers":{"count":0,"total":0,"truncated":false,"files":[]}}}],"findings":[{"code":"ordy/no-cycle-at-import","mode":"hold","verdict":"broken","state":"new","message":"shop/vouchers.py and shop/wallet.py now load each other at import.","span":{"file":"shop/vouchers.py","line":1},"chain":[{"file":"shop/vouchers.py","line":1,"imports":"shop/wallet.py","edge":"certain","when":"at import","mechanism":"import statement"},{"file":"shop/wallet.py","line":1,"imports":"shop/vouchers.py","edge":"certain","when":"at import","mechanism":"import statement"}],"cause":[0],"why":"A cycle at import makes the order in which modules are first imported decide whether the program starts.","fix":"Move what both files need into a module that imports neither, or import it where it is used.","fingerprint":["shop/vouchers.py","shop/wallet.py"]}],"owed":{"count":0,"total":0,"truncated":false,"findings":[]},"paid":{"count":0,"total":0,"truncated":false,"paid":[]},"profile":{"files":{"source":3,"test":0,"through_links":0},"roots":{"used":{"count":1,"total":1,"truncated":false,"roots":[{"folder":".","source":"inferred"}]}},"imports":{"missing":{"statements":0,"names":0}},"cycles":{"when":"at-import","count":1,"largest":{"count":2,"total":2,"truncated":false,"files":["shop/vouchers.py","shop/wallet.py"]},"possible":{"count":0}},"unread":{"not_admitted":{"count":0,"total":0,"truncated":false,"files":[]},"capped":{"count":0,"total":0,"truncated":false,"files":[]},"left_out":{"environments":{"count":0,"total":0,"truncated":false,"files":[]}}}}},"next_actions":[{"command":"ordy describe check","description":"Describe `check`: its template, its parameters and its refusals."},{"command":"ordy describe","description":"List every leaf of the tree, and the options that every command takes."}]}
```

A refusal:

```json
{"format_version":1,"ok":false,"command":"ordy check","args":{},"error":{"code":"not_found","reason":"no_default_base","message":"No base was named, and the history records no default branch for its remote.","details":{"folder":".","remote":"origin"}},"fix":"Name the base, as `--base origin/main` does; in CI, fetch it first: `actions/checkout` with `fetch-depth: 0`, or `--base HEAD^1` on a pull request's test merge with `fetch-depth: 2`.","next_actions":[{"command":"ordy check --base origin/main","description":"Check the change against the branch `main` of the remote `origin`."},{"command":"ordy describe check","description":"Describe `check`: its template, its parameters and its refusals."},{"command":"ordy describe","description":"List every leaf of the tree, and the options that every command takes."}]}
```

## 5. Exits

1. A result exits `4`, the class `refused`, where a rule in the mode `hold` has a new breach, certain or possible, or was not judged; the line's `ok` stays `true`, since the command ran (section 2 of [`output.md`](output.md)). It exits `0` otherwise: where every breach is owed, where breaches are paid, and where there is none.
2. With `--exit-zero` a result exits `0` whatever it holds, in either reading: the compatible reading's exit `1` goes too (5.2 of [`compat.md`](compat.md)). A refusal keeps its class: a check that could not run is never `0`.
3. So a first check of a fresh clone, whose `HEAD` is its remote's default branch, has the head's commit as its one merge base: no breach is new, and it exits `0`, however much the codebase owes.

## 6. The rendering

1. With `--human`, or under `ORDY_OUTPUT=human`, a result is rendered as a few lines (section 7 of [`output.md`](output.md)): the first says whether a configuration was read and against which base, with its merge bases, and whether the history is cut; then the profile's lines; then each new breach, its verdict, its rule, its message, its chain one hop to a line, each hop of its cause marked as added by the change, and its fix; then, for each rule, how many breaches are new, owed and paid, and the missing imports left undecided with why; and last, the exit's word.
2. The rendering shows no fact that the line lacks, and it is not covered (7.3, 7.5 of [`output.md`](output.md)). A refusal is rendered as every refusal is.

## 7. What is not promised

- That a cut history gives the nearest merge base: a cut can hide it and give an older one, so that work of the base's branch reads as new (2.7).
- Which remote a branch's upstream names where the repository's settings are torn or name none; and a base read from a CI's variables, which this version does not read.
- Keys of a configuration: this version reads none (3.5); which keys a later version reads, and whether a configuration may then decline a default rule.
- A configuration in a folder beneath the top, or above it (3.2).
- The words of a finding's `message`, `why` and `fix`, and of the rendering.
- Which of a breach's routes its chain shows, where it has several of one length (3.1 of [`rules.md`](rules.md)).
- A breach that only the merge of the head with its base makes, which no graph of this check holds: the check judges the head, and the queue that merges it judges the merge.
- How long a check takes, and what it keeps between runs.

## 8. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.2, 1.4, section 3's refusals' rows | `crates/faces/cli/src/check/tests.rs`, for the words of the command line and each option; `crates/faces/cli/tests/it/check.rs`, on its goldens; `crates/hosts/ordy/tests/it/lines.rs`, for each line that the leaf states it refuses, on a tree that `git` made |
| 1.3 | `crates/faces/cli/src/check/tests.rs`, for each option given twice, with no value, and in the other reading |
| 2.1, 2.2 | `crates/contexts/engine/application/run/src/check/tests/heads.rs`, for the working tree, `--at` and a repository with no commit; `crates/hosts/ordy/tests/it/checked.rs`, for uncommitted work that the check reads |
| 2.3, 2.8 | `crates/contexts/engine/infrastructure/tree-git/tests/it/revision/merged.rs`, for the merge bases of a branch that moved on, of a commit and itself, and of a history with two; `crates/contexts/engine/application/run/src/check/tests/bases.rs`, for a breach owed by one base of two |
| 2.4 | `crates/contexts/engine/infrastructure/tree-git/tests/it/revision/merged.rs`, for the upstream's remote, `origin`, and a history with no default branch; `crates/contexts/engine/application/run/src/check/tests/bases.rs`, for the refusal and its next actions; `crates/hosts/ordy/tests/it/checked.rs`, on a clone that `git` made |
| 2.5, 2.6 | `crates/contexts/engine/application/run/src/check/tests/bases.rs`, for each refusal and its option, and two revisions that share no history, whole and cut; `crates/contexts/engine/infrastructure/tree-git/tests/it/revision/merged.rs`, for a cut history that finds no merge base before the cut; `crates/hosts/ordy/tests/it/lines.rs`, for an orphan branch, on a tree that `git` made |
| 2.7 | `crates/contexts/engine/infrastructure/tree-git/tests/it/revision/merged.rs`, for a history that is cut; `crates/contexts/engine/application/run/src/check/tests/bases.rs`, for a cut history that gives a merge base, read with `base.shallow` |
| 2.9 | `crates/contexts/engine/application/run/src/check/tests/bases.rs`, for a base read from its commit while the working tree holds a cycle that the commit lacks |
| 2.10 | `crates/contexts/engine/application/run/src/check/tests/moved.rs`, for a file moved with its bytes, whose cycle and missing import stay owed; `crates/hosts/ordy/tests/it/checked.rs`, for a file that uncommitted work moves; `crates/contexts/engine/infrastructure/tree-git/tests/it/moved/`, for the moves that git itself finds |
| 3.1 | `crates/contexts/engine/domain/rules/src/defaults/tests.rs`; `crates/contexts/engine/application/run/src/check/tests/rules.rs` |
| 3.2 to 3.6 | `crates/contexts/engine/application/run/src/check/tests/configured.rs`, for each file, both, one that is no TOML, a key at each level and an empty one; `crates/contexts/engine/infrastructure/project-files/src/tests/table.rs`, for the reading of a whole file |
| 3.7 | `crates/contexts/engine/application/run/src/check/tests/rules.rs`, for a rule that holds missing names in its subject |
| 4.1, 4.2 | `crates/contexts/engine/application/run/src/check/tests/rules.rs` and `crates/contexts/engine/application/run/src/check/tests/bases.rs`; the case `docs/spec/cases/u01-first-hour.md`, its second layer judged by `crates/hosts/ordy/tests/it/checked/first_hour.rs` |
| 4.3 | `crates/contexts/engine/application/run/src/check/tests/unread.rs`, for a file added and one changed, each not admitted and capped, and one not read whole that the change does not touch |
| 4.4 | `crates/contexts/engine/application/run/src/check/tests/rules.rs`; `crates/contexts/engine/application/run/src/build/tests/environments.rs`, for an environment left out |
| 4.5 | `crates/contexts/engine/application/run/src/check/tests/configured.rs`, for a top that holds `.importlinter` and one that holds no file of contracts; `crates/faces/cli/src/check/tests.rs` and `crates/faces/cli/tests/it/check.rs`, for the next action offered and not |
| the example result and refusal of section 4 | `crates/faces/cli/tests/it/check.rs`, which reads each from this page against the goldens of its case |
| 5.1, 5.2 | `crates/faces/cli/src/check/tests.rs`, for each exit of each reading; `crates/hosts/ordy/tests/it/checked/first_hour.rs`, for the process's exit `4` |
| 5.3 | `crates/hosts/ordy/tests/it/checked.rs`, on a fresh clone that `git` made |
| section 6 | `crates/faces/cli/src/human/tests/check.rs`; it is not covered, so nothing holds its words |
