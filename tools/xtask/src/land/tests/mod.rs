// SPDX-License-Identifier: MIT OR Apache-2.0
//! The unit tests of `land`: its command line, the readers of a
//! description, a record line, a title and the code owners, the held
//! paths, and the message it composes. The command end to end, on GitHub's
//! recorded answers, is held by the tool's `tests/verify/land/`.

mod description;
mod held;
mod message;
mod parse;
mod review;
mod title;
