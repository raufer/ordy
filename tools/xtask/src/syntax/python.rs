// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that ast-grep runs over Python, each in its one home.
//!
//! A rule is named `python-<fact>`. A part that reads Python gives ast-grep
//! the rules it needs, joined by [`crate::syntax::set`], and reads each match
//! by its rule; what a fact means for a lint is that lint's to say.

/// Matches the root of a Python file with text, whether or not the file
/// parses, so that a file with no answer is known to have been passed over.
pub const FILE: &str = r"id: python-file
language: Python
rule:
  any: [{ kind: module }, { kind: ERROR }]
  not:
    inside:
      stopBy: end
      any: [{ kind: module }, { kind: ERROR }]
";

/// Matches a function's definition. `$NAME` is its name.
pub const DEF: &str = r"id: python-def
language: Python
rule:
  kind: function_definition
  has:
    field: name
    pattern: $NAME
";

/// Matches a class's definition. `$NAME` is its name.
pub const CLASS: &str = r"id: python-class
language: Python
rule:
  kind: class_definition
  has:
    field: name
    pattern: $NAME
";
