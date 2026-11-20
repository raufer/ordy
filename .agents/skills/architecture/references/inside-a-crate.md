# Inside a crate

How a crate is laid out, so that a path says what a file is for. Open this before you add a `mod`, a folder or a file to a crate, and before you split a file.

Nothing mechanical holds these rules yet, but for the one that names its lint. Each has its exemplar in the tree: open it, and match it.

## The root

**A crate's root is its `//!` text, its `mod` lines and what it publishes, and nothing else,** so that the root is where a reader finds the way, never where the work is done. The same holds for the `mod.rs` of each folder.

Exemplar: [`crates/formats/src/lib.rs`](../../../../crates/formats/src/lib.rs) is its documentation, `mod output;` and one `pub use`. [`crates/faces/cli/src/answer/mod.rs`](../../../../crates/faces/cli/src/answer/mod.rs) is one sentence, three `mod` lines, its tests' `mod` and what the folder gives the crate.

**Nothing is `pub` that its crate does not publish.** What a folder gives the rest of its crate is `pub(crate)`, as in [`crates/faces/cli/src/describe/mod.rs`](../../../../crates/faces/cli/src/describe/mod.rs). Held by `unreachable_pub`.

## The concept is the folder, and the role is the file

**Where a crate holds a family, each member is a folder, and each folder holds the same roles under the same file names,** so that a member is found by its name, and a reader who knows one knows them all.

Exemplar: the leaves of the command tree are a family. Each is a folder of [`crates/faces/cli/src/`](../../../../crates/faces/cli/src/lib.rs), with `leaf.rs` for what it declares, `args.rs` for how its words become arguments, `run.rs` for what it returns, and `tests.rs`: see [`crates/faces/cli/src/describe/`](../../../../crates/faces/cli/src/describe/leaf.rs). [`crates/faces/cli/AGENTS.md`](../../../../crates/faces/cli/AGENTS.md) says how a leaf is added.

**A part outside a family names each file for what it holds.** A crate also has parts that belong to no family: a reader, a renderer, the files of one format. There the folder is still the concept, and each file is named for the one thing in it.

Exemplar: [`crates/formats/src/output/`](../../../../crates/formats/src/output/mod.rs) holds `line.rs`, `read.rs`, `refusal.rs`, `reason.rs`, `code.rs`, `describe.rs`, `schema.rs` and `text.rs`, and its `mod.rs` says in one sentence what each holds. [`crates/faces/cli/src/line/`](../../../../crates/faces/cli/src/line/mod.rs) holds `read.rs`, how the words name a leaf, and `bound.rs`, how much of a caller's text is carried.

**No file or folder gathers one role across concepts:** no `utils`, `helpers`, `common` or `models` inside a crate. A helper lives in the folder of the concept that it serves, and one that two folders share lives in the lower of the two.

## One direction

**The folders of a crate depend in one direction,** so that no two folders need each other, and each is read without the ones above it.

Exemplar: in `importa-cli` the order is `tree`, then `line` and `describe`, then `answer`, and `human` reads `formats` alone; its hub states it. A folder that would need one above it holds a concept that belongs lower: move the concept, never add the `use`.

## The first lines

**Under `crates/`, the first line of a crate's `//!` says what the crate is, and it is the `description` of its manifest and the first line of its hub,** so that a crate is described once. The first line of each folder's `mod.rs`, and of each file, says what it holds.

Exemplar: [`crates/faces/cli/src/lib.rs`](../../../../crates/faces/cli/src/lib.rs), [`crates/faces/cli/Cargo.toml`](../../../../crates/faces/cli/Cargo.toml) and [`crates/faces/cli/AGENTS.md`](../../../../crates/faces/cli/AGENTS.md) open with the same sentence.

## Where the tests sit

A concept's unit tests sit in its folder, and a crate has one integration binary: [`kinds-and-places.md`](../../writing-tests/references/kinds-and-places.md) of `writing-tests` says where each kind of test lives.

## How large

A function holds at most 80 lines, a file 500 and a folder 15 files: [`coding-style`](../../coding-style/SKILL.md) says what holds each. A file near its size is split by concept, into a folder of files that are each named for what they hold, and never into numbered parts.
