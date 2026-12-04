// SPDX-License-Identifier: MIT OR Apache-2.0
//! The frozen graph through its public surface, on graphs drawn from seeds: `model.rs` holds it equal to the reference model, and its bytes the same whatever order the content is given in; `refusals.rs` holds a freeze to refuse what the model refuses; `components.rs` holds a view's components to the sets that the model's reach gives, numbered sinks first within each universe, and its closure to the model's reach; `outside.rs` holds what a graph keeps of names and of the outside to what was drawn; `link.rs` holds linking equal to the model's reading of a codebase as written, `several.rs` where several projects give the roots and several files bear one name, and `lines.rs` in the line that each edge keeps; `recorded.rs` holds linking under given roots to what Python itself loaded, as the reference model's recorded files hold it; `roots.rs` holds the roots of a codebase to the model's; `select/` holds a selector read, written and refused to the model's, and the set that it names on a graph; `chains.rs` holds the witness and what a question reaches to the model's, and `chains/views.rs` the witness on a view within each universe, to a set and to each node of one, and `asking.rs` times a question, run by hand; `kinds.rs` holds a file's kind read from its path to the model's; `drawn.rs` draws the graphs and gives each to the model and to a builder, and `written.rs` draws the codebases; `overlays/` holds an overlay to a freeze of the graph that it assumes and to the model's, and two graphs aligned and their difference to the model's.

mod asking;
mod chains;
mod components;
mod drawn;
mod kinds;
mod lines;
mod link;
mod model;
mod outside;
mod overlays;
mod recorded;
mod refusals;
mod roots;
mod select;
mod several;
mod written;
