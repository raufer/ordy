# Versioning

What a version of importa promises, and how each change is recorded.

## What the number tracks

The number is the program's, `importa`. importa judges an adopter's code by the rules that the adopter declares, and selects the tests that a change owes. So its findings can fail an adopter's CI, and its selection decides which of an adopter's tests run. The policy is therefore one sentence:

**The minor number rises for any change that can turn a passing CI red, hide a test that would have run, or change what a script reads. The patch number rises for everything else.**

The program and the Python package carry that one version. Every other Rust crate is internal: it is numbered `0.0.N`, where N rises at every release, and it promises nothing. Cargo treats each `0.0.N` as incompatible with the last, so nobody floats onto a break, and an internal crate needs no exact pin on another.

## What a bump means before 1.0

Until 1.0 a version is `0.MINOR.PATCH`. Cargo's default requirement on `0.2.1`, and Python's compatible-release requirement `~=0.2.1`, each admit `0.2.5` and never `0.3.0`: both read such a number as this page means it.

- A bump of the middle number, as from 0.1.3 to 0.2.0, may break a stable surface.
- A bump of the last number, as from 0.1.0 to 0.1.1, never does.

A patch may hold:

- a fix that makes a stable rule report **fewer** findings;
- a fix that makes the default selection **wider**;
- an addition that changes nothing that exists: an optional key of a document that an adopter writes, an option of a command, a field of an output;
- behaviour in preview;
- a deprecation, with its warning;
- a format's next version, offered behind an option;
- support for a later version of Python.

A minor may also hold:

- a fix that makes a stable rule report **more** findings;
- any change that makes the default selection **narrower**;
- a changed default;
- behaviour in preview made stable;
- the removal of a deprecated thing, once it has kept working through one release at least after the release that first warned;
- a format's next version as the default;
- the end of support for a version of Python that has reached its end of life.

So a fix that makes importa stricter is never a patch: an adopter who admits patches alone never sees CI turn red, or a test go unrun, because of a fix.

## The surfaces and their tiers

The policy covers:

- the commands, their options and their exit classes;
- the JSON output, and each record that importa writes for a program to read;
- the documents that an adopter writes, with their keys and their defaults;
- the rules that importa holds with no configuration, what each stable form of rule means, and the default selection;
- the documented interface of the Python package, and the hooks of its plugins.

A surface is a part of what is covered that the tree holds and that a committed file states: a schema, the registry's data, the goldens of a command's JSON output. Each has a tier:

- **stable**: what this page states holds for it;
- **preview**: it may change or go in any release.

| Surface | What it is | Files | Tier |
|---|---|---|---|
| `importa describe` | the command that describes the command tree, with its arguments and the options that every command takes | `crates/faces/cli/tests/it/goldens/json/*.json` | stable |
| `output.v1` | the one line of JSON that every command prints | `crates/formats/schemas/output.v1.json` | stable |
| `description.v1` | what `importa describe` returns | `crates/formats/schemas/description.v1.json` | stable |
| `registry.v1` | the registry as data: the exit classes, the codes with the exit class that each sets, and the reasons | `crates/formats/registry.v1.json` | stable |

A change names the surfaces it touches by the names in the first column. A command's surface is named `importa` and the command's path, and a format's by its name and its version. `tools/xtask/surfaces.toml` holds this table as data.

**The tools hold what a file states, and nothing else.** `cargo xtask verify` holds the files of the third column: a change to one of them is recorded, as the last section of this page says. A part of what is covered that no committed file states is held by the tests and by review: the class that a command exits with, and the public names of the Python package. "Not built yet" lists each.

The options `--human` and `--help`, and the variable `IMPORTA_OUTPUT` with its values `json` and `human`, belong to every command and are stable as names and values.

Not covered, in any release:

- the rendering for a person, and the wording of any message, fix or description: a program reads the line, and branches on `code`, on `reason` and on the keys of `details`;
- the notes and the logs on standard error, which a program never reads for a value;
- speed;
- what importa stores for its own use, such as a cache, which any release may invalidate;
- the Rust crates;
- anything in preview.

Section 9 of [`spec/output.md`](spec/output.md) lists what the output itself does not promise. What neither list of this section names promises nothing.

## What a reader of the output owes

[`spec/output.md`](spec/output.md) is the contract of the output, and its section 3 states a reader's duties. Every line that a command prints carries `format_version`, a whole number, and the committed schema of the line carries the same number in its file name, as `output.v1.json` does. A reader:

- ignores a field that it does not know;
- refuses a line whose `format_version` it does not know, and reads no other field of it;
- still has the `code`, the `fix` and the exit class of a refusal whose reason it does not know: the set of reasons may grow, and the codes and the exit classes are closed.

Adding a field never raises the number. It rises only for a change that a reader of the older version would misread: a field removed, renamed or given another type or another meaning.

This page adds how such a change arrives: as the format's next version. It is first offered beside the current one, behind an option, in any release. It becomes the default in a minor, and the older version stays available for at least one minor after that.

## Preview

A form of rule that is added, and a change to what a stable thing does, arrive behind the option `--preview` first. Each is made stable only in a minor, after at least one minor in preview. An addition that changes nothing that exists, such as an option or a field, is no change of behaviour, and neither is a fix: the two lists above say which release may hold each.

A surface that exists only in preview has the tier `preview`, and may change or go in any release.

## Deprecation

A deprecated command, option or field of the JSON keeps working through one release at least after the release that first warned, and is removed only in a minor. An option that first warns in 0.3.2 still works in the next release, whichever that is. If that release is 0.3.3, the option may go in 0.4.0; if it is 0.4.0, the option may go no sooner than 0.5.0.

The warning is given at every use. It names the release that removes the thing, it goes to standard error, and it is never part of the JSON. The changelog records a deprecation as a change of the kind `deprecated`.

## Pre-releases

A pre-release is `-alpha.N`, `-beta.N` or `-rc.N`, and nothing else. Python's index spells the same pre-release in Python's own way: `0.2.0-rc.1` is `0.2.0rc1` there.

## Pinning

An adopter pins importa with the key `required-version` of its configuration: importa refuses to run at a version outside what the key admits. So findings and selections change only when the adopter chooses to upgrade.

## Support

Only the latest release receives fixes. `SECURITY.md`, at the repository's root, says how to report a vulnerability.

importa supports every version of CPython that has not reached its end of life. Building it from source needs the Rust compiler that `rust-version` names in the root `Cargo.toml`, or a later one.

## A bad release

A version number is never used twice. A bad release is fixed forward, by a later patch. It is then yanked on each registry that holds it, with its reason, and never deleted, and the changelog marks it.

A release's tag is made last, with the GitHub release, once everything else is published: a tag cannot be taken back.

## 1.0

1.0 puts the stable surfaces under the major number: from then on, only a later major version may break one. It comes once each format has stayed at one version for two minors.

## The changelog

The changelog is data. A pull request that alters what a surface's file states adds one file under `changes/` at the repository's root; the rules below say exactly when one is owed. At a release, the release tool gathers those files into that version's entry, which stays in the repository as data, and removes them. It then writes `CHANGELOG.md` from every version's entry, and attaches the version's entry to the release as JSON. So the page that a person reads and the data that a program reads cannot disagree.

A change's file is TOML, named for the change in lower-case words joined by `-`, as `changes/describe-command.toml`. It opens with its licence's SPDX line, as the example below shows, and holds these four keys and no other:

| Key | Value |
|---|---|
| `kind` | one of `added`, `changed`, `deprecated`, `removed`, `fixed`, `security` |
| `breaks` | `true` if the change breaks a stable surface, else `false` |
| `surfaces` | the names of the surfaces it touches, as the table of surfaces gives them; one at least |
| `text` | one sentence for a person, ending with a full stop, on one line |

For example, `changes/describe-command.toml`:

```toml
# SPDX-License-Identifier: MIT OR Apache-2.0
kind = "added"
breaks = false
surfaces = ["importa describe"]
text = "`importa describe` prints the command tree, or one leaf of it with its form, its parameters and its refusals, as one line of JSON or, with `--human`, as a rendering for a person."
```

A change of the kind `fixed` that makes a stable rule report more findings, or the default selection narrower, states `breaks = true`.

`cargo xtask verify` holds each file under `changes/` to this form (`CHANGE-001`). A name of `surfaces` is a row of the table of surfaces; a file of the kind `removed` alone may name a surface that has left it.

**What a pull request owes** (`CHANGE-002`) is settled by the files of the table of surfaces, and by nothing else:

- a pull request that alters or removes a file of a surface owes a file under `changes/` that names the surface;
- a file that it adds under a path of a row that stands owes nothing, since nothing that was stated changed: a golden for a case that had none is such a file;
- a row that it adds to the table owes a file of the kind `added` that names the surface, and a row that it removes owes one of the kind `removed`;
- it removes no file from `changes/`: a release alone does.

A file under `changes/` answers when the pull request adds it, or alters what it says: its `kind`, its `breaks`, its `surfaces` or its `text`. So two changes to one surface before a release may share one file, whose text the second rewrites. A file that gains a blank line, another mode or another name, with its words as they were, answers nothing.

The file is owed whatever was altered, even wording that this page does not cover: it then states `breaks = false`. A pull request that touches no file of a surface, and not the table, owes nothing, whatever else it changes.

**The table accounts for the tree** (`[surfaces]`). Under each folder that holds a surface's files, every file with the same ending is one that some row names; every path of a row names a file; and a surface's file is a file, and no link to one. So a schema added beside the first, as a format's next version is, is given its row, and with the row its file of the kind `added`. A file that states a surface and is put in a folder that held none is review's to see.

`CHANGELOG.md` lists the versions newest first, each under the heading `## <version> - <YYYY-MM-DD>`, the day of its release, which the version's gathered entry records. Under each, the changes are grouped by kind, in the order that `kind` lists them above. Within a group the changes that break come first, and each part is in the order of the files' names. Each change is one line: its text, then the surfaces it touches in brackets. A change that breaks opens with **Breaks.**

## What holds this page

| Statement | Held by |
|---|---|
| the table of surfaces: its names, its files and its tiers | `tools/xtask/tests/verify/changelog/table.rs`, against `tools/xtask/surfaces.toml` |
| the four keys of a change's file and the six kinds | `tools/xtask/tests/verify/changelog/table.rs`, for the page; the tests under `tools/xtask/src/changelog/form/tests/`, for the lint |
| the form of a change's file, and the surfaces that it may name | `CHANGE-001`: the tests under `tools/xtask/src/changelog/form/tests/` |
| what a pull request owes, and which file answers | `CHANGE-002`: the tests under `tools/xtask/src/changelog/owed/tests/`, and `tools/xtask/tests/verify/changelog/recorded.rs` for whole runs |
| that the table accounts for the tree | `[surfaces]`: `tools/xtask/src/changelog/census/tests.rs`, and `tools/xtask/tests/verify/changelog/recorded.rs` for whole runs |
| what a reader of the output owes | section 10 of [`spec/output.md`](spec/output.md) |
| the example of a change's file | `tools/xtask/tests/verify/changelog/table.rs`, which holds it to the form |
| every other statement | no test: it is the rule for whoever makes a release |

## Not built yet

Parts of this page describe what the tools do not do yet:

- importa holds no rule, with configuration or with none, reports no finding and selects no test; it reads no document that an adopter writes and writes no record: what this page says of them binds from the release that brings each;
- no committed file states the class that a command exits with: the registry's data states the seven classes, and the tests and review hold which one a command gives;
- no committed file states the public names of the Python package, so review holds them; the package states its version and nothing else, and has no plugin;
- the program takes no `--preview`, and no surface is in preview;
- nothing is deprecated, and no command writes a warning of removal;
- importa reads no configuration, and so no `required-version`;
- each format has one version, and no option offers another;
- the Rust crates still carry the program's version, not `0.0.N`;
- nothing yet holds the Python package's version to the program's: each states it in a file of its own;
- the Python package reads no pre-release: `numbers` in `python/src/importa/version.py` refuses `0.2.0rc1`;
- the Python package's tests run on one version of CPython, not on each that is supported;
- no release has been made: nothing is published, tagged or yanked;
- no tool yet gathers the files under `changes/` or writes `CHANGELOG.md`; until one does, the repository holds no `CHANGELOG.md`, and the changes that wait for the first release are the files themselves.
