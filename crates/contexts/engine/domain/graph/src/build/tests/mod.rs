// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the builder, a file for each behaviour: what a freeze makes
//! of content given twice or out of its order; each thing that makes no
//! graph, in the order in which a freeze looks for it; and the text of
//! each refusal; `wellmade.rs`, the names that give something held closed,
//! and what an import root and a missing import's name may be;
//! `lines.rs`, the line that an edge, an edge into an external package
//! and a missing import keep of those that they are given with; with the
//! edge that they give; and `library.rs`, the statements that name a
//! package of the standard library, counted by statement.

mod freeze;
mod given;
mod groups;
mod library;
mod lines;
mod refusals;
mod texts;
mod wellmade;
