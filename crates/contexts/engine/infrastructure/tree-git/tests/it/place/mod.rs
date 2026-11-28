// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a file of exclude rules stands, and what the way to it may pass:
//! `stands.rs` holds what is read, what is not and what refuses, by where
//! the file stands; `way.rs` what a way that passes a link outside the
//! repository gives, how many links are followed and how long a path may
//! be; `bound.rs` how many bytes one file of rules holds; `empty.rs` a
//! link whose target is empty, where one can be made; and `made.rs` what
//! they prepare and ask.

mod bound;
#[cfg(target_os = "macos")]
mod empty;
mod made;
mod stands;
mod way;
