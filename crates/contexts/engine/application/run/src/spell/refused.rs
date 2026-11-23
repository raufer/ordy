// SPDX-License-Identifier: MIT OR Apache-2.0
//! A question refused: the refusal in the published language, and the folder that a next action may name.

use formats::Refusal;

/// What a face is handed for a question that is not answered: the refusal, and the folder of the program's own finding that a next action may name.
///
/// A next action names no word of the caller's, so a folder that it names
/// is one that the engine found, as the system gives it. The refusal's own
/// details may hold a folder that is not one, such as a repository's top
/// that the system could not resolve, which may hold the words by which
/// the caller reached it: `found` says which folder, if any, a next action
/// may name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The refusal, in the published language.
    pub refusal: Refusal,
    /// The repository's top, as the refusal carries it, where the refusal
    /// is `inside_repository` and the engine gave the top as the system
    /// gives it, every link resolved; nothing otherwise.
    pub found: Option<String>,
}
