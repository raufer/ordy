// SPDX-License-Identifier: MIT OR Apache-2.0
//! A directive to a tool, written in a comment.

use serde::{Deserialize, Serialize};

use super::place::Place;

/// Holds one directive that a comment writes in the form
/// `# <tool>: <verb>(<arguments>)`, anywhere in the comment's text: the tool
/// word, the verb and the arguments as written. Which tool's directives
/// count is not the facts' to say: they hold every tool's alike.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pragma {
    /// The word before the colon, `tool` of `# tool: loads(a.b)`.
    pub tool: String,
    /// The word before the bracket, `loads`.
    pub verb: String,
    /// What the brackets hold, cut at each comma, each part trimmed of the
    /// blanks around it, and an empty part left out.
    pub arguments: Vec<String>,
    /// Where the `#` that opens the directive stands.
    pub place: Place,
}
