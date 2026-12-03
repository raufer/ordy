// SPDX-License-Identifier: MIT OR Apache-2.0
//! The frozen graph through its public surface, on graphs drawn from seeds: `model.rs` holds it equal to the reference model, and its bytes the same whatever order the content is given in; `refusals.rs` holds a freeze to refuse what the model refuses; `components.rs` holds a view's components to the sets that the model's reach gives; `outside.rs` holds what a graph keeps of names and of the outside to what was drawn; `link.rs` holds linking equal to the model's reading of a codebase as written, `several.rs` where several projects give the roots and several files bear one name, and `lines.rs` in the line that each edge keeps; `recorded.rs` holds linking under given roots to what Python itself loaded, as the reference model's recorded files hold it; `roots.rs` holds the roots of a codebase to the model's; `select.rs` holds a selector read, written and refused to the model's, and `asked.rs` the set that it names on a graph; `kinds.rs` holds a file's kind read from its path to the model's; `measure.rs`, run by hand and ignored otherwise, prints the times of a selector asked of a snapshot, and judges nothing; `drawn.rs` draws the graphs and gives each to the model and to a builder, and `written.rs` draws the codebases.

mod asked;
mod components;
mod drawn;
mod kinds;
mod lines;
mod link;
mod measure;
mod model;
mod outside;
mod recorded;
mod refusals;
mod roots;
mod select;
mod several;
mod written;
