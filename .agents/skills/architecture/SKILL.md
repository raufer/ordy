---
name: architecture
description: "Where code goes in this repository: the row, the context and the layer of a crate, what may depend on what, the test that a row, a context or a crate passes to enter, what a face may do and what a host alone does, and how the inside of a crate is laid out. Use when you plan a change that adds a crate, a mod or a file, moves code, or adds a dependency between crates, and when the stage map or deny reports a finding."
---

# Architecture

Where code goes. This file is an index: what to do before you place anything, which reference to open, and each rule in one line with what holds it.

Two kinds of file state the facts, and this skill repeats neither. [`crates/map.toml`](../../../crates/map.toml) says what each row, context and layer holds and what it may depend on. Each part's hub, its `AGENTS.md`, states that part's own rules and its words.

## Before you place anything

1. **Read the hubs,** from the root [`AGENTS.md`](../../../AGENTS.md) down to the folder the change lands in. Each adds to the one above it.
2. **Name the change.** List its concepts, and for each the hub that owns it and the word that hub's `## Language` gives it: [`placing.md`](references/placing.md).
3. **Place each concept.** Go down the questions of the same reference, and stop at the first yes.
4. **Ask whether the place exists.** A crate, a context or a row that does not exist passes the test to enter, which that reference gives. What does not pass is a `mod` of a crate that exists.
5. **Lay it out inside the crate** as [`inside-a-crate.md`](references/inside-a-crate.md) says: the concept is the folder, and the role is the file.
6. **Run `cargo xtask verify --fast`.** The stages `map` and `deny` judge each crate by its folder and by what its manifest declares, and the stage `sizes` its files and its folders by their names and their sizes.

## Which reference to open

| You are about to | Open |
|---|---|
| add a crate, or a dependency of one crate on another; read a `MAP-` finding | [`the-map.md`](references/the-map.md) |
| add a leaf, an option or a rendering; read an argument or a variable of the process; write to a stream | [`the-map.md`](references/the-map.md#a-face-and-a-host) |
| decide where a behaviour goes; propose a crate, a context or a row | [`placing.md`](references/placing.md) |
| add a `mod`, a folder or a file to a crate; split a file | [`inside-a-crate.md`](references/inside-a-crate.md) |

## The rules, each in one line

[`the-map.md`](references/the-map.md):

| Rule | Held by |
|---|---|
| A crate's folder is its place, and its name is its folder's | MAP-002 |
| Dependencies run downward only, by row and by layer | MAP-001, MAP-005 |
| A crate depends on a crate of its own layer only where the map names it | MAP-001 |
| `facts` depends on no crate of the workspace | MAP-004 |
| A face reaches a context through its `application` alone | MAP-003 |
| Only a host depends on `infrastructure` | MAP-007 |
| A suite is a test's dependency alone | MAP-012 |
| A supplier's crate enters through the crates that its line of `deny.toml` names as its wrappers | MAP-006 |
| A face returns the output, and never prints it | `print_stdout`, `print_stderr`, `disallowed_methods` |
| Only a program reads the process's arguments and variables | nothing yet |
| A host composes, and holds no logic | nothing yet |

[`placing.md`](references/placing.md):

| Rule | Held by |
|---|---|
| Name the change before you place it: each concept, its owner, its word | the fifth check of [`REVIEW.md`](../../../REVIEW.md), for a public name |
| Place a concept at the first yes | nothing yet |
| A row, a context and a crate each pass a test to enter | nothing yet |
| When no place fits, the map changes, and never a list of exceptions | nothing yet |

[`inside-a-crate.md`](references/inside-a-crate.md):

| Rule | Held by |
|---|---|
| A crate's root is its `//!` text, its `mod` lines and what it publishes | `STRUCT-005` |
| The concept is the folder, and the role is the file | nothing yet |
| A part outside a family names each file for what it holds | nothing yet |
| No file or folder gathers one role across concepts | `NAME-004`, for the six names that it refuses |
| No folder holds its `mod.rs` and nothing else | `STRUCT-009` |
| The folders of a crate depend in one direction | nothing yet |
| Under `crates/`, the first line of a crate's `//!` is the line its manifest and its hub show | `GUIDE-003`, for the hub; nothing yet for the manifest |
| Nothing is `pub` that its crate does not publish | `unreachable_pub` |

## Pointers

- [`crates/map.toml`](../../../crates/map.toml), the map
- [`crates/AGENTS.md`](../../../crates/AGENTS.md), the workspace's rules and its words
- [`tools/xtask/src/map/mod.rs`](../../../tools/xtask/src/map/mod.rs), each `MAP-` id and what it holds
- [`writing-tests`](../writing-tests/SKILL.md), where a test lives
- [`coding-style`](../coding-style/SKILL.md), how the code inside the place is written
- [`decide-apart-from-apply.md`](../../patterns/decide-apart-from-apply.md), why a face returns and a host writes
