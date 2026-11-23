// SPDX-License-Identifier: MIT OR Apache-2.0
//! The view: a graph as it is followed, and what is asked of it. `point.rs`
//! holds the three points; `followed.rs` what a caller follows; `edges.rs`
//! the view and the edges that it follows; `components.rs` its components.

mod components;
mod edges;
mod followed;
mod point;

#[cfg(test)]
mod tests;

pub use components::Components;
pub use edges::View;
pub use followed::Followed;
pub use point::Point;
