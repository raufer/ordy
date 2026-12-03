// SPDX-License-Identifier: MIT OR Apache-2.0
//! The codec: the bytes that facts are kept in, and back. `version.rs`
//! states the codec's version and what a minor may change, `seal.rs` the
//! seal that the bytes carry of themselves, `coherent.rs` the one check of
//! whether facts hold together, `encode.rs` writes the bytes, `minor.rs`
//! names what each minor writes, and `decode.rs` reads them.

mod coherent;
mod decode;
mod encode;
mod minor;
mod seal;
mod version;

#[cfg(test)]
mod tests;

pub use decode::DecodeError;
pub use encode::EncodeError;
pub use seal::seal;
pub use version::{VERSION, Version};
