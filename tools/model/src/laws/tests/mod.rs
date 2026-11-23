// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the laws: `harness.rs` holds the harness like a guard; `laws.rs` runs each law on the model and on the implementation of `wrong.rs` that is wrong for it, and the laws of points, of names, of the universe and of a larger universe on each implementation of `points.rs`, `wrong/names.rs`, `wrong/universe.rs` and `wrong/larger.rs`, each wrong for one of its checks; `caught.rs` runs a law on each implementation of `planted.rs`, `plants.rs` holds the plants that are no implementation, and the model against `brute.rs`, the pages read by brute force, with the sets of `sets.rs` and the edges followed and named and the routes of `hops.rs`; `apart.rs` holds that reading apart from the model; `larger.rs` holds the law of a larger universe to claim nothing where the page says that neither is known; `random.rs` holds the source of numbers to its seed; `strategy.rs` the strategies to their stated shares.

mod apart;
mod brute;
mod caught;
mod harness;
mod hops;
mod larger;
mod laws;
mod planted;
mod plants;
mod points;
mod random;
mod sets;
mod strategy;
mod wrong;
