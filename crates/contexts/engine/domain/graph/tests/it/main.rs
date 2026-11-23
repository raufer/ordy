// SPDX-License-Identifier: MIT OR Apache-2.0
//! The frozen graph through its public surface, on graphs drawn from seeds: `model.rs` holds it equal to the reference model, and its bytes the same whatever order the content is given in; `refusals.rs` holds a freeze to refuse what the model refuses; `components.rs` holds a view's components to the sets that the model's reach gives; `outside.rs` holds what a graph keeps of names and of the outside to what was drawn; `roots.rs` holds the roots of a codebase to the model's; `kinds.rs` holds a file's kind read from its path to the model's; `drawn.rs` draws the graphs and gives each to the model and to a builder.

mod components;
mod drawn;
mod kinds;
mod model;
mod outside;
mod refusals;
mod roots;
