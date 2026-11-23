// SPDX-License-Identifier: MIT OR Apache-2.0
//! The frozen graph through its public surface, on graphs drawn from seeds: `model.rs` holds it equal to the reference model, and its bytes the same whatever order the content is given in; `refusals.rs` holds a freeze to refuse what the model refuses; `drawn.rs` draws the graphs and gives each to the model and to a builder.

mod drawn;
mod model;
mod refusals;
