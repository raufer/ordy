// SPDX-License-Identifier: MIT OR Apache-2.0
//! The calls that load a module whose name their file does not work out, kept beside a builder's content and not frozen (2.86 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use super::builder::Builder;

/// One call that loads a module whose name its file does not work out, as
/// linking reads it (2.86 of `docs/spec/graph.md`): the path of its file,
/// what is called, and the line that it starts on.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnresolvedCall {
    /// The path of the file that writes the call.
    pub file: String,
    /// The line that the call starts on.
    pub line: NonZeroU32,
    /// What is called, as written, or the callee's own name where what is
    /// called is no chain of names.
    pub called: String,
}

impl Builder {
    /// Gives a call of the file at `path`, on `line`, of `called`, that
    /// loads a module whose name the file does not work out. One given
    /// twice is one call.
    pub fn unresolved_call(&mut self, path: &str, line: NonZeroU32, called: &str) {
        self.unresolved.insert(UnresolvedCall {
            file: path.to_owned(),
            line,
            called: called.to_owned(),
        });
    }

    /// Returns each call given as one that loads a module whose name its
    /// file does not work out, once, in the order of its file's path, then
    /// of its line, then of what is called.
    #[must_use]
    pub fn unresolved_calls(&self) -> Vec<UnresolvedCall> {
        self.unresolved.iter().cloned().collect()
    }
}
