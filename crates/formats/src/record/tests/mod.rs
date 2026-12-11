// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the record, a file for each behaviour: the record as read, a check's record written and read back, and its committed schema, with the page's example record that they read and what the reader expects of each field.

mod bounded;
mod check;
mod example;
mod expected;
mod held;
mod read;
mod schema;
