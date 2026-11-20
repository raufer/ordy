// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program's tree: every leaf, in the one list that the census reads.

use crate::{Tree, describe};

/// Returns the program's command tree. A leaf is added by one entry here.
#[must_use]
pub fn tree() -> Tree {
    Tree::new(vec![describe::command()])
}
