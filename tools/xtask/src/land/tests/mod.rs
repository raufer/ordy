// SPDX-License-Identifier: MIT OR Apache-2.0
//! The unit tests of `land`: its command line, the readers of a
//! description, a record line and a title, the held paths and the file of
//! code owners that names their owner, the code owner and the stop that a
//! request for changes puts on a change, and the message it composes. The command end to end, on GitHub's
//! recorded answers, is held by the tool's `tests/verify/land/`.

mod description;
mod held;
mod message;
mod owners;
mod parse;
mod review;
mod title;
