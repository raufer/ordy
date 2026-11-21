// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command tree: its leaves, the reading of a command line, and the rendering for a person. It returns the output, and never prints.
//!
//! [`tree()`] gives the program's tree, each leaf a [`Command`]. [`answer`]
//! reads a command line against it, runs the leaf that the command line names, and returns
//! an [`Answered`]: the one [`formats::Output`], the [`Form`] that the caller
//! asked for, the text to write, the [`Stream`] to write it to and the exit
//! status. A host writes that text and returns that status; nothing here
//! reads the process or writes to it. The program's version is the host's
//! to give: this crate states none.
//!
//! # Examples
//!
//! ```
//! let tree = importa_cli::tree();
//! let words = ["describe".to_owned(), "nope".to_owned()];
//! let answered = importa_cli::answer(&tree, &words, None, "1.2.3");
//! assert!(answered.text().starts_with(r#"{"format_version":1,"ok":false,"command":"importa describe","args":{"name":"nope"},"error":{"code":"not_found","reason":"unknown_name","#));
//! assert_eq!(answered.exit(), 3);
//! ```

mod answer;
mod describe;
mod human;
mod line;
mod tree;

pub use answer::{Answered, Form, OUTPUT, Stream, answer, tree};
pub use human::render;
pub use line::ECHO;
pub use tree::{Command, DESCRIBE, HELP, HUMAN, OPTIONS, Ran, Resolve, Run, Tree, VERSION};
