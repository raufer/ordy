// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lints that read the source's syntax: `TEST-017` and `TEST-005` over
//! two samples that the real ast-grep read with the stage's own rules
//! (`cases/source/samples.txt`), and `UNSAFE-001` and `LINTS-002` over six
//! more (`cases/source/forms.txt`); `STRUCT-005` over four roots and two
//! files that are none (`cases/source/roots.txt`), and over libraries' own
//! sources of another name (`cases/source/named.txt`); what the stage `source`
//! reads and starts, on the fake machine; and the four other lints through
//! a whole run of `verify`, recorded in a scratch repository
//! (`cases/known/source-*.txt`).

mod forms;
mod recorded;
mod roots;
mod samples;
mod spellings;
mod stage;
mod walk;
