# The profile

What `ordy profile` answers of the graph of a codebase, as [`graph.md`](graph.md) states a graph: how many files of each kind the graph holds, the roots that it was read under, what its import statements name outside it, its cycles at import with the largest of them, and what of the tree was not read whole. This page states version 0 of the format `profile.v0`, which is in preview: it may change or go in any release, as [`../versioning.md`](../versioning.md) says. The tree of 6.1 of [`output.md`](output.md) lists the command. Section 8 names what holds each statement.

## 1. The command

1. `ordy profile [<folder>]` answers with the **profile** of the graph of the files under a folder: the result of section 2. Its effect is `read`.
2. The words after the command's path, joined by one space, name the folder by its path. Each word is read as the process gives it: a word that is not text is refused `invalid_word` before any folder is asked (5.6 of [`output.md`](output.md)). With no word the folder is `.`, the folder that the program runs in.
3. The line's `args` carry `folder` as it was given, cut as 8.3 of [`output.md`](output.md) says, and are `{}` when no folder was given. A folder whose path is longer than a line carries is asked of by its whole path all the same.
4. A profile judges nothing: it reads no rule and no configuration, and compares the files with no other state of them. So a result exits `0`, whatever it counts.
5. A path that names no folder, because nothing is there or because what is there is no folder, is refused `unknown_folder`, with the code `not_found` and the exit `3` (section 5 of [`output.md`](output.md)).
6. After a result, and after a refusal, the next actions describe `profile` and then list every leaf; after `inside_repository`, the profile of the repository's top comes first, where a command line can carry it as it is written (section 5 of [`output.md`](output.md)).
7. The files are read as the working tree of the git repository whose top the folder is. A folder in no repository is refused `no_repository`; a folder inside a repository that is not its top, `inside_repository`, which names the top as the system gives it, its links resolved, or as it was found where the system cannot resolve it, and then no next action names it (8.5 of [`output.md`](output.md)), the top written as the tree writes a path, each byte that is no UTF-8 as `\x` and its two hexadecimal digits and each backslash as two; a repository with no working tree, or a folder inside one, `bare_repository`; a folder that cannot be read, or a file under it, `unreadable_folder`; and a graph that cannot be built of the files read, or whose roots cannot be found, which is a fault of the program, `unbuilt_graph`: no option gives a root, and a tree lists each file and each project once. Neither a project passed over nor a stated root dropped refuses anything (1.19 and 1.32 of [`graph.md`](graph.md)): the profile names each project passed over with why (9.2), and each root dropped with the file that states it (9.3).

A result:

```json
{"format_version":1,"ok":true,"command":"ordy profile","args":{},"result":{"format_version":0,"producer":"ordy 1.2.3","revision":{"working":{}},"files":{"source":6,"test":1},"roots":{"used":{"count":2,"total":2,"truncated":false,"roots":[{"folder":"src","source":"stated","file":"pyproject.toml"},{"folder":"tools","source":"inferred"}]},"dropped":{"count":1,"total":1,"truncated":false,"roots":[{"folder":"plugins","file":"pyproject.toml"}]},"passed_over":{"count":1,"total":1,"truncated":false,"projects":[{"file":"tools/pyproject.toml","why":"form"}]}},"imports":{"external":{"statements":3,"packages":{"count":2,"total":2,"truncated":false,"names":[{"name":"requests","statements":2,"standard_library":false},{"name":"os","statements":1,"standard_library":true}]}},"missing":{"statements":2,"names":2}},"cycles":{"when":"at-import","count":2,"largest":{"count":3,"total":3,"truncated":false,"files":["src/billing/invoice.py","src/billing/ledger.py","src/billing/totals.py"]},"possible":{"count":0}},"unread":{"not_admitted":{"count":1,"total":1,"truncated":false,"files":["src/legacy/old.py"]},"capped":{"count":0,"total":0,"truncated":false,"files":[]},"left_out":{"links":{"count":1,"total":1,"truncated":false,"files":["venv"]},"nested":{"count":0,"total":0,"truncated":false,"files":[]},"not_text":{"count":0,"total":0,"truncated":false,"files":[]}}}},"next_actions":[{"command":"ordy describe profile","description":"Describe `profile`: its template, its parameters and its refusals."},{"command":"ordy describe","description":"List every leaf of the tree, and the options that every command takes."}]}
```

A refusal:

```json
{"format_version":1,"ok":false,"command":"ordy profile","args":{"folder":"nope"},"error":{"code":"not_found","reason":"unknown_folder","message":"The path that was asked about names no folder.","details":{"folder":"nope"}},"fix":"Give the path of a folder that is there, or give none to ask about the current folder.","next_actions":[{"command":"ordy describe profile","description":"Describe `profile`: its template, its parameters and its refusals."},{"command":"ordy describe","description":"List every leaf of the tree, and the options that every command takes."}]}
```

## 2. The result

| Field | Type | Present | Meaning |
|---|---|---|---|
| `format_version` | whole number | always | The version of this format: `0`. |
| `producer` | text | always | What wrote the profile: the program's name and its version, one space apart, such as `ordy 0.1.0`. |
| `revision` | object | always | Which state of the files was read, below. |
| `files` | object | always | How many files of each kind the graph holds: `source` and `test`, each a whole number (section 3). |
| `roots` | object | always | The roots that the graph was read under, the stated roots dropped, and the projects passed over (section 9), below. |
| `imports` | object | always | What the graph's import statements name outside it (section 10), below. |
| `cycles` | object | always | The graph's cycles at import (section 4), below. |
| `unread` | object | always | What of the tree was not read whole (section 5), below. |

The parts of `revision`, which holds one of the two:

| Field | Type | Present | Meaning |
|---|---|---|---|
| `working` | object | when the files were read as they stand in the folder | Nothing names that state, and a later reading may differ. The object holds no field. |
| `fixed` | object | when the files were read at a revision that a history holds | `id`, a text: the id that the history gives the revision. |

The parts of `roots`:

| Field | Type | Present | Meaning |
|---|---|---|---|
| `used` | object | always | The roots, in their order, as a list of roots, below (9.1). |
| `dropped` | object | always | The stated roots dropped, as a list of roots, below (9.3). |
| `passed_over` | object | always | The projects passed over, as a list of projects, below (9.2). |

A root, a root dropped, and a project passed over:

| Field | Type | Present | Meaning |
|---|---|---|---|
| `folder` | text | always, in a root and in a root dropped | The root's path from the folder's top, `.` for the top. |
| `source` | text | always, in a root | How it was found: `given`, `stated` or `inferred`. |
| `file` | text | in a root, when `source` is `stated`; always, in a root dropped and in a project | The path of the `pyproject.toml` that states the root, or of the project passed over. |
| `why` | text | always, in a project | Why it was passed over: `form` or `invalid`. |
| `detail` | text | in a project, when `why` is `invalid` | Why the file is invalid, in the words of what read it. |

The parts of `imports`:

| Field | Type | Present | Meaning |
|---|---|---|---|
| `external` | object | always | `statements`, a whole number: how many statements name an external package; and `packages`, a list of packages, below (10.2). |
| `missing` | object | always | `statements` and `names`, each a whole number: how many statements write a missing import, and how many missing imports they write (10.3). |

A package: `name`, a text, its import root; `statements`, a whole number, one at least: how many statements name it; and `standard_library`, a boolean, always present: whether its import root is of the standard library (10.5).

The parts of `cycles`:

| Field | Type | Present | Meaning |
|---|---|---|---|
| `when` | text | always | The point up to which the cycles follow the edges: `at-import` (2.8 of [`graph.md`](graph.md)). |
| `count` | whole number | always | How many cycles the graph holds. |
| `largest` | object | when `count` is 1 or more, and never when it is 0 | The largest cycle, as a list of files, below: its `total` is the cycle's size. |
| `possible` | object | always | The cycles that only possible edges close (4.10): `count`, how many, and `largest`, as above, present when `count` is 1 or more and never when it is 0. |

The parts of `unread`:

| Field | Type | Present | Meaning |
|---|---|---|---|
| `not_admitted` | object | always | The files that are not admitted, as a list of files, below. |
| `capped` | object | always | The files that are capped, as a list of files, below. |
| `left_out` | object | always | What the tree holds and the codebase leaves out (5.7), below. |

The parts of `left_out`, each a list of files, below, whose paths are written as 5.8 says:

| Field | Type | Present | Meaning |
|---|---|---|---|
| `links` | object | always | The links of the tree, which are not read through. |
| `nested` | object | always | The nested trees of the tree, which are not entered. |
| `not_text` | object | always | The files that 1.13 of [`graph.md`](graph.md) would take, whose path is no text. |

A list, of files in each `largest`, in `not_admitted`, in `capped` and in each part of `left_out`, and of other items in `roots.used`, `roots.dropped`, `roots.passed_over` and `imports.external.packages`:

| Field | Type | Meaning |
|---|---|---|
| `count` | whole number | How many items it names: 100 at most. |
| `total` | whole number | How many items there are in all. |
| `truncated` | boolean | `true` when `total` is more than `count`, and `false` when it names every one. |
| `files`, `roots`, `projects` or `names` | list | The first `count` items: of files, their paths, in the order of 4.7, each once; of roots, roots dropped, projects and packages, each in the order that 9.1, 9.3, 9.2 and 10.2 give. |

1. The result is valid against `crates/formats/schemas/profile.v0.json`, which is also the `result` that the description of `profile` declares.
2. A reader reads `format_version` in its plain spelling alone, as 3.1 of [`output.md`](output.md) says of a line's, refuses a profile whose version it does not know before it reads any other field, and ignores a field that it does not know.
3. Every count is present, and a count of none is `0`: a profile leaves out no field for what it did not find or did not read. The fields that are not always present are the ones whose table says when: a `largest`, absent where there is no cycle of its kind; `file` and `detail`; and the two states of `revision`, of which one stands.
4. `producer` is the program's name, one space, and its version, the one that `--version` gives (5.5 of [`output.md`](output.md)): a version that is not empty and holds no space.
5. `revision` is one object whose one key names which state of the files was read, `working` or `fixed`, and never both.
6. A count is a whole number in its plain spelling, digits with no sign, fraction or exponent. A profile that writes one as `4.0` meets the schema, which compares numbers by their value, and a reader refuses it: meeting the schema is necessary and not sufficient.
7. A list names exactly its first items: `count` is the lesser of `total` and 100, the list holds that many items, and `truncated` is `true` exactly when `total` is more than `count`. A path of a list of files is never empty.
8. A reader refuses a profile that does not hold together: a list that 2.7 does not hold, or whose paths do not stand each once in the order of 4.7; a root named twice, or whose `file` is present where its source is not `stated` or absent where it is, or whose source is another word; roots dropped whose files' paths do not stand in their order, or that lack a `folder` or a `file`; projects passed over that do not stand each once in the order of their files' paths, or that lack the `detail` that `invalid` calls for, or give another `why`; packages that do not stand each once, the one that the most statements name first and those named by as many in the order of their names, or a package named by no statement or by more than `imports.external.statements`, or one that lacks `standard_library` or gives it as anything but `true` or `false`; a `largest` of either kind that is absent where its `count` is 1 or more, present where it is 0, or of fewer than two files; cycles of either kind that cannot fit the source files (4.9, 4.11), a count of them too large to add up among them; a list of files that are not admitted or capped that counts more files than the graph holds (5.6); and a list of a largest cycle, of the files not admitted or of the capped files whose `total`, with the paths that the other such lists name and that it lacks, is more than `files.source` and `files.test` together, since every file that such a list counts is a file of the graph. What was left out is no file of the graph, nor is a root or a project's `pyproject.toml`, and none of `left_out`, `roots` or `imports` is held to `files`. A list lacks each path that it does not name when it is not truncated, and, since it names its first paths (2.7), each path that it does not name and that comes before its last when it is. It refuses the first of these in the order of the fields, each part as it is read, and what holds across fields once each is read.

## 3. Files

1. The graph is the one of the files under the folder, which is the codebase's top: a path names a file from there (1.1 of [`graph.md`](graph.md)).
2. `files.source` and `files.test` are how many files of each kind the graph holds (1.5 of [`graph.md`](graph.md)), each file's kind read from its path alone as 1.21 and 1.22 of [`graph.md`](graph.md) say. Every file of the graph is counted once, so their sum is the graph's size.
3. A file that is not admitted or that is capped (section 5) is a file of the graph, and is counted.
4. The graph's files are the codebase's files, read from the folder's tree: the files whose name ends in `.py` and holds at least one character before it, and whose path is text (1.13 and 1.14 of [`graph.md`](graph.md)). What else the tree holds is left out (5.7), or is no file of the codebase. Its roots are found as 1.15 to 1.20 and 1.32 of [`graph.md`](graph.md) say, each project's `pyproject.toml` read for the roots that it states as 1.23 to 1.31 say. The command takes no option that gives a root, so a root is given only through the application; where a stated root is dropped (1.32), the profile names it, and where a project is passed over (1.19), its root is inferred (1.18), and the profile names its file (section 9).
5. The command reads the files as they stand in the folder, so the `revision` of its profile is `working`. A profile of a revision that a history holds states `fixed`, and no command of this version asks for one.

## 4. Cycles

1. A **cycle** is a component of two source files or more (3.10 of [`graph.md`](graph.md)) of the certain graph of the source files (2.4 there), followed up to `at-import` and of the edges by an import statement alone (2.9 and 2.11 there): a set of files each of which reaches every other (3.2 there), that is part of no larger such set.
2. So an import that stands in a function's body, which loads later (2.6 of [`graph.md`](graph.md)), closes no cycle; neither does an edge by a parent package (2.13 there), nor an edge from or to a test file.
3. Every source file is in one cycle at most, and a file alone is none, whatever it names: no edge goes from a file to itself (2.25 of [`graph.md`](graph.md)).
4. A cycle is a set of files, where the cycle that proves a breach of an acyclic rule is a route (3.1 of [`rules.md`](rules.md)). Two files are in one cycle exactly where they are a certain breach of an acyclic rule whose subject is the graph's source files at the grain of files, and which follows those edges (1.6, 1.9 of [`rules.md`](rules.md)).
5. `cycles.count` is how many cycles the graph holds.
6. A cycle's **size** is how many files it holds. The **largest** cycle is the one of the greatest size, and of cycles of one size the one whose files' paths come first, the two lists of 4.7 compared path by path.
7. `largest.files` lists the cycle's files in the order of their paths, each once, two paths compared character by character, by code point (3.5 of [`graph.md`](graph.md)).
8. `largest.total` is the largest cycle's size, and `largest.files` names the first 100 of its files at most, as 2.7 says of every list of files.
9. Cycles share no file (4.3) and each holds two at least, so the largest cycle's size and two files for each other cycle are no more than the source files: `largest.total` and twice `cycles.count` less one are, together, `files.source` at most.
10. The cycles that **only possible edges close** are the components of two source files or more of the possible graph of the source files (2.4 of [`graph.md`](graph.md)), followed as 4.1 follows the certain graph, that are no cycle of the certain graph: a component that holds a certain cycle and more files besides is one; one that is a certain cycle is not. An edge is possible where Python may never load its target (2.24 of [`graph.md`](graph.md)), so such a cycle may not be there at a run, and a file of a certain cycle may be in one too.
11. `cycles.possible.count` is how many such cycles there are, and `cycles.possible.largest` their largest, chosen and listed as 4.6 to 4.8 say of the certain ones, and absent where there is none. They share no file and each holds two at least, so they fit the source files as 4.9 says of the certain ones.

## 5. What was not read whole

1. A file is **not admitted** when its bytes are not UTF-8, when it declares in a comment on its first or second line an encoding other than UTF-8, so that its text is not read, or when the grammar of Python refuses it at one place or more. What such a file says is read only as far as the reading went, so the graph may lack edges from it.
2. A **cap** is a bound that a part of a file passed, such as a bound on how deep a statement nests: that part is not read, and the reading goes on after it. A file is **capped** where a part of it passed a cap.
3. `unread.not_admitted` and `unread.capped` are each a list of files (2.7): `total` is how many such files the graph holds, and `files` their paths in the order of 4.7, the first 100 at most. A file may be in both, and is in each once, at however many places the grammar refuses it and at however many caps its reading met.
4. A missing import is not counted here: `imports.missing` counts the statements that write missing imports, and the missing imports that they write (10.3).
5. The three are always present, and what a profile did not read whole is never omitted from it, so that no count is taken for more than it is. A `0` in `not_admitted` or `capped` says that no file of the graph is so, and in a part of `left_out` that the tree holds no such entry.
6. A file that is not admitted or that is capped is a file of the graph (3.3), so neither list counts more files than `files.source` and `files.test` together.
7. `unread.left_out` holds what the tree holds and the codebase leaves out (1.14 of [`graph.md`](graph.md)), each entry in one of its three lists: `links`, each link; `nested`, each nested tree; and `not_text`, each file that 1.13 of [`graph.md`](graph.md) would take, its name ending in `.py` and holding at least one character before it, but whose path is no text, a name on it being no UTF-8. None of them is a file of the graph, so none is counted in `files`; a file whose name ends otherwise, or that is named `.py` alone, whatever its path, is no file of the codebase and is in no list.
8. A path of `left_out` is written in the tree's form for a path: its text as text, a backslash as two, and each byte that is no UTF-8 as `\x` and its two hexadecimal digits in lower case, such as `odd\xff.py`. So the written path reads back to its bytes exactly, and no two paths are written alike. A list of `left_out` holds its paths in the order of 4.7, as written.
9. A project whose `pyproject.toml` states its layout in a form that this version does not read is not listed here either: `roots.passed_over` names its file, with why (9.2).

## 6. The rendering

1. With `--human`, or under `ORDY_OUTPUT=human`, a result is rendered as a few lines (section 7 of [`output.md`](output.md)): the first says how many files the graph holds, how many cycles at import, and the size of the largest; those under it give the files of each kind, the first files of the largest cycle, the cycles that only possible edges close, the roots, the roots dropped and the projects passed over, what the statements name outside the graph, with the packages that the most statements name, what was not read whole, how many entries of each kind were left out, which state of the files was read and what wrote the profile, and the commands that may follow.
2. The rendering shows no fact that the line lacks, and it is not covered (7.3, 7.5 of [`output.md`](output.md)). The refusal is rendered as every refusal is.

## 9. Roots

1. `roots.used` is a list of roots (2.7): the roots that the graph was read under (1.7, 1.15 to 1.20 and 1.32 of [`graph.md`](graph.md)), in the order in which Python searches them, each once, the first 100 at most. Each holds its `folder`, by its path from the folder's top, `.` for the top itself, and its `source`: `given`, `stated`, with the `file` that states it, by its path, or `inferred`.
2. `roots.passed_over` is a list of projects (2.7): each project passed over (1.19 of [`graph.md`](graph.md)), by the path of its `pyproject.toml`, in the order of those paths, each once, the first 100 at most, with `why`: `form`, where its file states its layout in a form that this version does not read (1.31 there); or `invalid`, where its file is invalid (1.30 there), with the `detail`, why, in the words of what read it, cut as 8.3 of [`output.md`](output.md) cuts a text. A project whose file states roots is never listed here, whatever they hold (9.3).
3. `roots.dropped` is a list of roots (2.7): each stated root dropped (1.32 of [`graph.md`](graph.md)), by its `folder`, with the `file` that states it, in the order of those files' paths and then in the order stated, the first 100 at most. A stated root is dropped where no file of the codebase stands under it, whichever key states it, a link counting as holding none (section 5 there); that alone is why, so a root dropped carries no field to say it. A dropped root changes nothing else: the roots that the same file states and that hold a file are in `roots.used`, as `stated`. Where none of them holds a file, the project's root is inferred and stands in `roots.used` as `inferred`: a reader tells that case by the project's file, which names roots in `roots.dropped` and none in `roots.used`, and an inferred root names no project, as no inferred root does. A folder may stand in both lists, dropped from one file and inferred for another project, or for the project itself, where its file states its own folder and no file of the codebase stands there.
4. A project passed over, and a project none of whose stated roots holds a file, is rooted at its inferred root (1.18 of [`graph.md`](graph.md)). `roots.used` holds that root as `inferred`, save where an earlier project gave the same folder: a folder found twice is one root at its first place (1.20 there), with the source that it was found with there, so the folder may stand as `stated`, and no `inferred` root is listed for the project at all. A file that is read and states nothing, and a file that states roots, are not listed among the projects passed over.
5. A project whose folder's path is no text is not listed: none of its files is a file of the codebase (1.14 of [`graph.md`](graph.md)). A `pyproject.toml` is no file of the graph, and no list of this section is held to a count of files.
6. The command takes no option that gives a root (3.4), so no root of its profiles is `given`, and every project's file is read whose path is text (9.5). A root that is given and holds no file still leaves the codebase with no roots, and is refused, as 1.19 of [`graph.md`](graph.md) says; no command of this version gives one.

## 10. Imports

1. The import statements counted here are those of the graph's files, each known by where it stands in its file (2.18 of [`graph.md`](graph.md)): one that imports several names counts once. Each count of this section is of import statements, save `missing.names`.
2. `imports.external.statements` is how many statements name an external package (2.26 of [`graph.md`](graph.md)): a statement whose dotted name's first part gives nothing, a misspelt import root among them, and a helper that a test names by its bare name (section 5 there). Such a statement is no missing import: the graph holds an edge from its file into the package. `imports.external.packages` is a list of packages (2.7): each external package by its import root, its `name`, with how many statements name it, its `statements`, one at least; the package that the most statements name first, and packages named by as many in the order of their names, compared as 4.7 compares paths; the first 100 at most. A statement that names two packages counts once in `statements`, and once for each package.
3. `imports.missing.statements` is how many statements write a missing import (2.27 of [`graph.md`](graph.md)): a statement whose name's first part gives something and whose name gives nothing at a later part, or one with a level that names nothing, which counts once however many missing imports it writes. `imports.missing.names` is how many missing imports the codebase as read keeps: one for each file, hop word and name, however many statements of the file write that name at that hop word. So a statement that writes two names counts as one statement and two missing imports; two statements of a file that write one name where the same hop word holds are two statements and one missing import; and two that write it at two hop words, one at the top level and one in a function's body, are two statements and two missing imports. Where a project's root is its folder `src`, a file under its folder `tests` stands under no root (1.18 there), so each of its imports with a level writes a missing import.
4. The four are always present. A `0` in `external.statements` says that every statement's first part gives something; a `0` in `missing.statements` and in `missing.names`, that no statement whose first part gives something writes a missing import. Neither an external package nor a missing import is a file of the graph, and neither count is held to `files`.
5. Each package of `imports.external.packages` says whether it is of the standard library: its `standard_library` is `true` where its import root is, and `false` where it is not. A name is **of the standard library** where the list of the standard library's modules that CPython publishes for a Python, the one that the Python gives as `sys.stdlib_module_names`, has held it for a final version of any of the minor versions Python 3.11, Python 3.12, Python 3.13, Python 3.14 and Python 3.15, each read from its first final version to the newest that `crates/contexts/engine/domain/graph/src/stdlib/names.rs` states beside the names. So `os` and `typing` are of the standard library, and so is `annotationlib`, which came with Python 3.14; `requests` is not.
6. The mark is read from the import root alone, whole and letter for letter: `os` is of the standard library, and `OS`, `os2` and `o` are not. No interpreter is run and nothing is read of which Python a project runs, so one version of the program gives a tree the same marks, whoever asks and whichever Python its projects run. Where the codebase does not hold a package of its own repository, as one that stands under no root, that package is an external package like any other (2.26 of [`graph.md`](graph.md)), and it is marked where its name is one of the standard library's.
7. The mark changes no count and no order: a package of the standard library is counted in `external.statements`, in its own `statements` and in the list's `total` as any other, and stands in the list where 10.2 puts it.
8. A name that a Python of 10.5 held stays of the standard library where a later Python drops it: `distutils`, which Python 3.11 holds and Python 3.12 dropped, is marked.

## 7. What is not promised

- Anything of this page, from one release to the next: the format is in preview.
- Any measure of structure beyond these counts: the share of the files that are in a cycle, how much of the graph a change to one file reaches, how deep the graph is, and every other measure that a profile may come to hold.
- Which files of the folder its tree lists, such as one that its history ignores (1.12 of [`graph.md`](graph.md)); of those it lists, which are the graph's files is stated (3.4, after 1.13 and 1.14 of [`graph.md`](graph.md)).
- What a project says of its own tests: a file's kind is read from its path alone, as 1.21 and 1.22 of [`graph.md`](graph.md) state, and from no setting of the project's (section 5 there).
- The files of a cycle other than the largest, of either kind.
- A way to read the items of a list past its first 100: no command of this version pages a list, and no next action offers one.
- A cycle that holds a test file, and cycles followed up to another point or of other mechanisms.
- The route by which the files of a cycle reach each other.
- Which statements write the missing imports, and which statements name an external package: the profile counts them (section 10).
- Which Python a project runs: a profile reads none, and marks a package by the lists of every Python of 10.5 together.
- That a package marked `standard_library` can be imported on the Python of a project or of a reader: one Python lacks names that another holds, and the lists name modules that a system or a build of Python leaves out (10.5).
- That a package marked `standard_library` is no package of the repository: the mark is of the name (10.6).
- That a package not marked is one that a project must install, or is no part of any Python: the lists leave out names that come with Python, as `test`; a module that only a Python before Python 3.11 held, as `binhex`, or that only a Python later than those read holds, is not marked; and neither is a misspelt import root, a helper that a test names by its bare name, or a package of the repository that stands under no root, where its name is none of the lists' (10.2, 10.5, 10.6).
- The words of a `detail`: they are those of what read the invalid file, and may change in any release (9.2).
- The roots that the file of a project passed over states, and which key of a project's file states a root (section 9).
- Where the grammar refuses a file that is not admitted, which part of a capped file was not read, and where each cap lies.
- For files that were read as they stand, the revision that they stand on, and whether they differ from it.
- What the version of `producer` holds, beyond that it is not empty and has no space.
- The rendering (section 6).

## 8. What holds each statement

| Statement | Held by |
|---|---|
| 1.1, 1.2, 1.3, 1.5, 1.6, for the leaf | `crates/faces/cli/src/profile/tests.rs`, on the program's tree over an engine in memory; for a folder that an engine knows by another path, which the refusal never names, `crates/contexts/engine/application/run/src/spell/tests.rs` |
| that the program's tree lists the command | `crates/faces/cli/tests/it/census.rs` |
| that a word that is not text is refused before any folder is asked (1.2) | `crates/hosts/ordy/tests/it/profile.rs`, for the program's own process; `crates/faces/cli/src/answer/tests.rs`, for the face |
| that `.` is the folder that the program runs in (1.2) | `crates/hosts/ordy/tests/it/profile.rs`, where the program asked of no folder, in a repository's top, answers as when it is asked of that top by its path |
| 1.7 | `crates/contexts/engine/application/run/src/engine/tests/refused.rs`, for each refusal of a working tree in the engine's own words, and a working tree whose entries or a file's bytes cannot be read; `crates/contexts/engine/application/run/src/spell/tests.rs`, for each as it is spelled; `crates/faces/cli/src/profile/tests.rs`, for the next action of `inside_repository`; `crates/contexts/engine/infrastructure/tree-git/tests/it/repository.rs`, for a top written as the tree writes a path; `crates/faces/cli/tests/it/profile.rs`, for the exit of each; `crates/contexts/engine/application/run/src/engine/tests.rs` too, for a given root that holds no file and a project or a file given twice, each a graph that could not be built; that the files are read as a git repository's working tree, `crates/hosts/ordy/tests/it/profile.rs`, on a repository that `git` made, none of whose files is recorded |
| 1.4 | `crates/faces/cli/src/profile/tests.rs` and `crates/faces/cli/tests/it/profile.rs`, for the exit; that a profile reads no rule and no configuration, the code alone: the leaf is given a folder and nothing else |
| 1.5, for the refusal's code, its keys and its bound | `crates/formats/src/output/tests/registry.rs`; `crates/contexts/engine/application/run/src/spell/tests.rs`; `crates/faces/cli/tests/it/profile.rs`, for a line of 4,096 bytes at most |
| the two example lines of section 1 | `crates/faces/cli/tests/it/profile.rs`, which also reads the example's profile with the format's reader, so that it holds together |
| section 2's tables, 2.1, 2.3 | `crates/formats/src/profile/tests/written.rs`, which writes a profile out and holds it, each field taken out and each field misstated, those of the roots, the imports and the cycles that only possible edges close among them, against the committed schema; `crates/formats/src/output/tests/schema.rs`, for the committed schema as what the code states; `crates/faces/cli/src/profile/tests.rs`, for the `result` that the description declares; `crates/faces/cli/tests/it/profile.rs`, where the census holds the leaf's real result to it |
| 2.2 | `crates/formats/src/profile/tests/read.rs` |
| 2.4 | `crates/contexts/engine/application/run/src/spell/tests.rs`, for the program's name and the version that the application is given; `crates/faces/cli/src/profile/tests.rs`, for the version that the face is given; `crates/formats/src/profile/tests/written.rs` and `crates/formats/src/profile/tests/read.rs`, for a producer of another form, which the committed schema refuses and the reader refuses; that it is the version that `--version` gives, the code alone: the leaf is handed the one version that the face is given |
| 2.5 | `crates/formats/src/profile/tests/written.rs` and `crates/formats/src/profile/tests/read.rs`, for a revision that names no state or both, which the committed schema refuses and the reader refuses; `crates/contexts/engine/application/run/src/spell/tests.rs`, for each of the two as it is written |
| 2.6 | `crates/formats/src/profile/tests/written.rs`, for five counts written with a fraction, a count of statements among them, each of which meets the committed schema and the reader refuses |
| 2.7 | `crates/formats/src/profile/tests/listed.rs`, for a list as it is made; `crates/formats/src/profile/tests/read.rs`, for each list that does not hold it, which the reader refuses; `crates/contexts/engine/application/run/src/spell/tests.rs`, for lists of 100, 101 and 150 files as they are spelled |
| 2.8 | `crates/formats/src/profile/tests/read.rs`; for a list that lacks paths that other lists name, `crates/formats/src/profile/tests/across.rs`; for a `largest` that does not fit the count, `crates/formats/src/profile/tests/written.rs` too, where the committed schema refuses it; for roots, projects passed over and packages that do not hold together, a package named twice, a root whose `file` does not follow its source, a part of the roots, the imports or the cycles taken out, each check of a bounded list alone, and the cycles that only possible edges close held to their count, to the source files and, by their largest, to the files, `crates/formats/src/profile/tests/parts.rs` |
| 3.1 to 3.5, 4.1 to 4.5, 4.10, 5.1, 5.2, 10.3, and what 5.3 counts | `crates/contexts/engine/application/run/src/engine/tests.rs`, which builds the profile of a working tree in memory, its files of each kind, its one cycle at import and the one that only possible edges close, and, in `tests/possible.rs` beside it, a cycle that only possible edges close holding a certain one and more files; a file that the grammar refuses, a missing import and a link left out; `crates/contexts/engine/application/run/src/build/tests.rs`, for which entries of a tree are the codebase's files, the roots that a codebase is linked under, and a file that is not admitted or capped; for a file's kind read from its path (3.2), `crates/contexts/engine/domain/graph/src/kind/tests.rs` and `crates/contexts/engine/domain/graph/tests/it/kinds.rs`; that no edge goes from a file to itself (4.3), what a component is (4.1), and what a missing import and an external package are (10.2, 10.3), section 6 of [`graph.md`](graph.md) |
| 4.6, 4.7, 4.11, the order of 5.3, 9.1 to 9.3 and 10.2 | `crates/contexts/engine/application/run/src/profile/tests.rs`, for the order that a profile holds, and for a file given twice in a list of `unread`; `crates/formats/src/profile/tests/listed.rs`, for the order that a list holds whatever it is given; `crates/contexts/engine/application/run/src/spell/tests.rs`, for the largest as the one spelled; `crates/contexts/engine/application/run/src/profile/tests.rs` too, for the roots in their order, the roots dropped and the projects passed over in the order of their files, and the packages, the most named first |
| 4.8, and the bound of 5.3 | `crates/formats/src/profile/tests/listed.rs`; `crates/contexts/engine/application/run/src/spell/tests.rs` |
| 4.9, 5.6 | `crates/formats/src/profile/tests/read.rs`, for a profile that does not hold either, which the reader refuses, and one at the edge of each, which it reads; that a graph's cycles and unread files hold them, the graph page's own statements (3.10 and 1.13 of [`graph.md`](graph.md)) |
| 5.5 | `crates/formats/src/profile/tests/written.rs` and `crates/formats/src/profile/tests/read.rs`, for a profile that lacks any one of them, which the committed schema refuses and the reader refuses; `crates/contexts/engine/application/run/src/spell/tests.rs`, for the two written empty, and `left_out` written empty |
| 5.7, 5.8 | `crates/formats/src/profile/tests/written.rs` and `crates/formats/src/profile/tests/read.rs`, for a profile that lacks `left_out` or a part of it, which the committed schema refuses and the reader refuses; `crates/formats/src/profile/tests/across.rs`, for lists of `left_out` that no count of files holds, and a path written in the tree's form that reads back as written; `crates/contexts/engine/application/run/src/build/tests.rs`, for which entries of a tree are left out and how their paths are written |
| 9.1 to 9.6 | `crates/contexts/engine/application/run/src/engine/tests.rs`, for the roots of a working tree and the project passed over for a form that is not read, for a project passed over for an invalid file, named with why, for a project whose one stated root holds no file, dropped and rooted where inferred, and for two roots dropped beside one taken, each named with its file; `crates/contexts/engine/application/run/src/build/tests.rs`, for the `pyproject.toml` of a tree's projects, each read with the paths of the tree's files beside it, and one under a folder whose path is no text, which is not read; `crates/contexts/engine/application/run/src/build/tests/links.rs`, for a root dropped that is a link; `crates/hosts/ordy/tests/it/projects.rs`, for the real program on a project passed over for each why, a project of `uv_build` whose one root holds no file, and a root of setuptools' `where` and of poetry-core's `from` that holds no file, dropped beside one taken; `tools/model/src/written/tests/found.rs`, for which roots are dropped and which projects passed over, a project none of whose roots holds a file, a project passed over whose root an earlier project gave, and a folder that stands both dropped and inferred, with `crates/contexts/engine/domain/graph/src/roots/tests.rs` and `crates/contexts/engine/domain/graph/tests/it/roots.rs`, which holds the domain's roots to the model's; `crates/contexts/engine/application/run/src/spell/tests.rs`, for each project passed over and a root dropped as they are spelled, and the detail cut at 128 characters; the goldens of `crates/faces/cli/tests/it/profile.rs`, for a root dropped as it is spelled; `crates/formats/src/profile/tests/parts.rs` and `crates/formats/src/profile/tests/across.rs`, for lists that do not hold together, roots dropped among them, and a list that no count of files holds; `crates/faces/cli/src/human/tests.rs`, for a root dropped as it is rendered; that a given root that holds no file is refused, `crates/contexts/engine/application/run/src/engine/tests.rs`; that no command gives one, the code alone, with `crates/faces/cli/src/profile/tests.rs`, which holds the leaf's parameters |
| 5.4, 5.9 | the code alone: `unread` holds no count of missing imports and no list of projects' files, in `crates/formats/src/profile/result.rs` and the committed schema |
| 10.5 to 10.8, and of 2.8 the package without its mark | `crates/contexts/engine/domain/graph/src/stdlib/tests.rs`, for names that every Python read holds, names that Python 3.11 held and later ones dropped, names that came with Python 3.14 and Python 3.15, and names that no list read holds, one that Python 3.10 held last among them; for a name compared whole and letter for letter; for the committed names, each once, in their order and each found; and for those names and the versions read, which `crates/contexts/engine/domain/graph/src/stdlib/names.rs` states beside them, held together to the seal that the step of that file printed, the five minor versions being the ones that 10.5 names; that no interpreter is run and nothing read of a project's Python, the code alone: a name is judged by a function that is given the import root and nothing else, in a crate that reaches no file and no process; `crates/contexts/engine/application/run/src/profile/tests.rs`, for each package marked by its import root, with its count and its place as they are without the mark; `crates/contexts/engine/application/run/src/engine/tests/marked.rs`, for the packages of a working tree, a package of the repository under no root among them; `crates/contexts/engine/application/run/src/spell/tests.rs`, for the mark as it is spelled; `crates/formats/src/profile/tests/marked.rs`, for the mark as it is written and read back, a mark of another kind, which the committed schema refuses and the reader refuses, a package without its mark, which the reader refuses, and the packages held to their order whichever are marked; `crates/formats/src/profile/tests/written.rs`, for a package without its mark, which the committed schema refuses; `crates/hosts/ordy/tests/it/marked.rs`, for the real program on a repository that `git` made; the goldens of `crates/faces/cli/tests/it/profile.rs`, for a package of each kind as the line spells it |
| 10.1 to 10.4 | `crates/contexts/engine/domain/graph/src/link/tests/statements.rs`, for statements counted by where they stand, a statement of two names into two packages, one writing two missing imports, a numbered relative name that names nothing, and one name written at two hop words, two missing imports; `crates/contexts/engine/application/run/src/engine/tests.rs`, for the counts of a working tree; `crates/contexts/engine/application/run/src/spell/tests.rs`, for the counts as they are spelled; `crates/formats/src/profile/tests/parts.rs`, for packages out of their order or named by more statements than name any |
| 6.1, 6.2 | `crates/faces/cli/src/human/tests.rs`, with `tests/passed.rs` and `tests/rare.rs` beside it, the last for the cycles that only possible edges close, a root given and a project passed over for a root that holds no file; `crates/faces/cli/src/profile/tests.rs`, for the stream and the exit; the goldens under `crates/faces/cli/tests/it/goldens/profile/human/` |
