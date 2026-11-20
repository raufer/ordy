# Versioning

What a version of importa promises, and how each change is recorded.

## What the number tracks

The number is the program's, `importa`. importa judges an adopter's code by the rules that the adopter declares, and selects the tests that a change owes. So its findings can fail an adopter's CI, and its selection decides which of an adopter's tests run. The policy is therefore one sentence:

**The minor number rises for any change that can turn a passing CI red, hide a test that would have run, or change what a script reads. The patch number rises for everything else.**

The program and the Python package carry that one version. Every other Rust crate is internal: it is numbered `0.0.N`, where N rises at every release, and it promises nothing. Cargo treats each `0.0.N` as incompatible with the last, so nobody floats onto a break, and an internal crate needs no exact pin on another.

## What a bump means before 1.0

Until 1.0 a version is `0.MINOR.PATCH`. Cargo's default requirement and Python's compatible-release requirement, `~=`, both read such a number as this page means it: each admits a later patch, and never a later minor.

- A bump of the middle number, as from 0.1.3 to 0.2.0, may break a stable surface.
- A bump of the last number, as from 0.1.0 to 0.1.1, never does.

A patch may hold:

- a fix that makes a stable rule report **fewer** findings;
- a fix that makes the default selection **wider**;
- an optional key added to a document that an adopter writes, and an option added to a command;
- a field added to an output;
- behaviour in preview;
- a deprecation, with its warning;
- a format's next version, offered behind an option;
- support for a later version of Python.

A minor may also hold:

- a fix that makes a stable rule report **more** findings;
- any change that makes the default selection **narrower**;
- a changed default;
- behaviour in preview made stable;
- the removal of what has warned of its removal for at least one release;
- a format's next version as the default;
- the end of support for a version of Python that has reached its end of life.

So a fix that makes importa stricter is never a patch: an adopter who admits patches alone never sees CI turn red, or a test go unrun, because of a fix.

## The surfaces and their tiers

A surface is a part of importa that a version makes promises about. Each has a tier:

- **stable**: what this page states holds for it;
- **preview**: it may change or go in any release.

What is not on this list promises nothing.

| Surface | What it is | Tier |
|---|---|---|
| `importa describe` | the command that describes the command tree, with its arguments and the options that every command takes | stable |
| `exit-classes` | the seven numbers that a command exits with, and the code that sets each | stable |
| `output.v1` | the one line of JSON that every command prints, `crates/formats/schemas/output.v1.json` | stable |
| `description.v1` | what `importa describe` returns, `crates/formats/schemas/description.v1.json` | stable |
| `registry.v1` | the registry of exit classes, codes and reasons as data, `crates/formats/registry.v1.json` | stable |

A change names the surfaces it touches by the names in the first column. A command's surface is named `importa` and the command's path, and a format's by its name and its version.

The options `--human` and `--help`, and the variable `IMPORTA_OUTPUT` with its values `json` and `human`, belong to every command and are stable as names and values.

Not covered, in any release:

- the rendering for a person, and the wording of any message, fix or description: a program reads the line, and branches on `code`, on `reason` and on the keys of `details`;
- the notes and the logs on standard error, which a program never reads for a value;
- speed;
- what importa stores for its own use, such as a cache, which any release may invalidate;
- the Rust crates;
- anything in preview.

Section 9 of [`spec/output.md`](spec/output.md) lists what the output itself does not promise.

## What a reader of the output owes

[`spec/output.md`](spec/output.md) is the contract of the output, and its section 3 states a reader's duties. Every line that a command prints carries `format_version`, a whole number, and the committed schema of the line carries the same number in its file name, as `output.v1.json` does. A reader:

- ignores a field that it does not know;
- refuses a line whose `format_version` it does not know, and reads no other field of it;
- still has the `code`, the `fix` and the exit class of a refusal whose reason it does not know: the set of reasons may grow, and the codes and the exit classes are closed.

Adding a field never raises the number. It rises only for a change that a reader of the older version would misread: a field removed, renamed or given another type or another meaning.

This page adds how such a change arrives: as the format's next version. It is first offered beside the current one, behind an option, in any release. It becomes the default in a minor, and the older version stays available for at least one minor after that.

## Preview

Every form of rule that is added, and every change of behaviour, arrives behind the option `--preview` first. It is made stable only in a minor, after at least one minor in preview. A fix is not such a change: the two lists above say which release may hold it.

A surface that exists only in preview has the tier `preview`, and may change or go in any release.

## Deprecation

A deprecated command, option or field of the JSON keeps working for at least one release after it starts to warn, and is removed only in a minor.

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

The changelog is data. Each pull request that changes a surface adds one file under `changes/` at the repository's root. At a release, the release tool gathers those files into that version's entry, which stays in the repository as data, and removes them. It then writes `CHANGELOG.md` from every version's entry, and attaches the version's entry to the release as JSON. So the page that a person reads and the data that a program reads cannot disagree.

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

`cargo xtask verify` holds each file under `changes/` to this form (`CHANGE-001`).

**A pull request that moves a surface's pin brings a file that names the surface** (`CHANGE-002`). A pin is a committed file that states a surface: its schema, the registry's data, a golden of the JSON output. `tools/xtask/surfaces.toml` holds the table of surfaces as data, with the pins of each. A pull request moves a pin when it adds, alters or removes the file. It brings a change's file when it adds one, or alters one that waits under `changes/`, so that two changes to one surface before a release may share an entry. The file is owed whatever moved, even wording that this page does not cover: the entry then states `breaks = false`.

- The goldens of the rendering for a person pin nothing, since the rendering is not covered.
- No file holds the exit classes alone: the registry's data states them, so a change to them moves the pin of `registry.v1`, and its file names `exit-classes` too.
- A pull request that moves no pin owes no file, whatever else it changes.

`CHANGELOG.md` lists the versions newest first, each under the heading `## <version> - <YYYY-MM-DD>`, the day of its release, which the version's gathered entry records. Under each, the changes are grouped by kind, in the order that `kind` lists them above. Within a group the changes that break come first, and each part is in the order of the files' names. Each change is one line: its text, then the surfaces it touches in brackets. A change that breaks opens with **Breaks.**

## What holds this page

| Statement | Held by |
|---|---|
| the table of surfaces, its names and its tiers | `tools/xtask/tests/verify/changelog/table.rs`, against `tools/xtask/surfaces.toml` |
| the four keys of a change's file and the six kinds | `tools/xtask/tests/verify/changelog/table.rs`, against the lists that `CHANGE-001` reads |
| the form of a change's file | `CHANGE-001`: the tests under `tools/xtask/src/changelog/form/tests/` |
| that a pull request which moves a pin brings a file that names the surface | `CHANGE-002`: `tools/xtask/src/changelog/owed/tests.rs`, and `tools/xtask/tests/verify/changelog/` for a whole run |
| what a reader of the output owes | section 10 of [`spec/output.md`](spec/output.md) |
| the example of a change's file | `tools/xtask/tests/verify/changelog/table.rs`, which holds it to the form |
| every other statement | no test: it is the rule for whoever makes a release |

## Not built yet

Parts of this page describe what the tools do not do yet:

- importa holds no rule, reports no finding and selects no test, and it reads no document that an adopter writes: what this page says of them binds from the release that brings each;
- the program takes no `--preview`, and no surface is in preview;
- nothing is deprecated, and no command writes a warning of removal;
- importa reads no configuration, and so no `required-version`;
- each format has one version, and no option offers another;
- the Rust crates still carry the program's version, not `0.0.N`;
- nothing yet holds the Python package's version to the program's: each states it in a file of its own;
- the Python package's tests run on one version of CPython, not on each that is supported;
- no release has been made: nothing is published, tagged or yanked;
- no tool yet gathers the files under `changes/` or writes `CHANGELOG.md`; until one does, the repository holds no `CHANGELOG.md`, and the changes that wait for the first release are the files themselves.
