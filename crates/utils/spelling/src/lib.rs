// SPDX-License-Identifier: MIT OR Apache-2.0
//! How far one text is spelled from another.
//!
//! Every place that offers a person the known word nearest to what was
//! written measures it by [`distance`]. Which of the known words it offers,
//! and how near they must be, is its own to say.
//!
//! # Examples
//!
//! ```
//! use ordy_spelling::distance;
//!
//! let known = ["union", "intersect", "except"];
//! let nearest = known.iter().min_by_key(|word| distance("unoin", word));
//!
//! assert_eq!(nearest, Some(&"union"));
//! ```

mod distance;

pub use distance::distance;

#[cfg(test)]
mod tests;
