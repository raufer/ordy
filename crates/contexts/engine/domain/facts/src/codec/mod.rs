// SPDX-License-Identifier: MIT OR Apache-2.0
//! The codec: the bytes that facts are kept in, and back. `version.rs`
//! states the codec's version and what a minor may change, `encode.rs`
//! writes the bytes and `decode.rs` reads them.

mod decode;
mod encode;
mod version;

#[cfg(test)]
mod tests;

pub use decode::DecodeError;
pub use encode::EncodeError;
pub use version::{VERSION, Version};
