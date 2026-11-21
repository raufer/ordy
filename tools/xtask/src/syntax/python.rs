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

/// Matches what a test asserts with: an `assert` statement, and a call of
/// `raises`, of `warns` or of a name that opens with `assert`, named alone
/// or as an attribute, such as `pytest.raises` and `self.assertEqual`.
pub const ORACLE: &str = r"id: python-oracle
language: Python
rule:
  any:
    - kind: assert_statement
    - kind: call
      has:
        field: function
        any:
          - kind: identifier
            regex: ^(assert|raises$|warns$)
          - kind: attribute
            has:
              field: attribute
              regex: ^(assert|raises$|warns$)
";

/// Matches a function's docstring, the string that is the first statement
/// of its body, with the function: `$ITEM` is the function.
pub const DOC: &str = r"id: python-doc
language: Python
rule:
  kind: string
  inside:
    kind: expression_statement
    nthChild:
      position: 1
      ofRule:
        not: { kind: comment }
    inside:
      kind: block
      inside:
        kind: function_definition
        pattern: $ITEM
";

/// Matches a comment that holds a directive by which a file silences one of
/// the member's tools or turns it off, after a `#`, wherever it stands in
/// the comment: `noqa`; `ruff:` or `flake8:` with `noqa` or `disable`;
/// `isort:` with `skip`, `skip_file` or `off`; `fmt:` with `off` or `skip`;
/// `yapf: disable`; `type: ignore`; and `pyright:` with `ignore`, `basic`,
/// `standard` or a rule set to a value, among whatever settings its commas
/// part. A comment that turns a tool on again, or makes it stricter and
/// nothing else, is none.
pub const SILENCED: &str = r"id: python-silenced
language: Python
rule:
  kind: comment
  regex: '#\s*((?i:noqa)\b|type:\s*ignore\b|pyright:\s*([^#]*,\s*)?(ignore\b|basic\b|standard\b|\w+\s*=)|(ruff|flake8):\s*(noqa|disable)\b|(ruff:\s*)?isort:\s*(skip_file|skip|off)\b|fmt:\s*(off|skip)\b|yapf:\s*disable\b)'
";

/// Matches a comment that a tool of Python reads as addressed to it, after
/// a `#`, wherever it stands in the comment, in the tool's own spelling:
/// every directive of [`SILENCED`]; what turns a tool on again or orders
/// it, `fmt: on`, `yapf: enable`, `ruff: enable`, and `isort:` with `on` or
/// `split`; any other comment that opens `pyright:`; and the comments of
/// tools that are not the member's, `pragma: no cover` and `pragma: no
/// branch`, `mypy:`, `pylint:` and `nosec`. Such a comment speaks to its
/// tool and tells a reader nothing; a sentence that only opens with a
/// tool's name, as `Type: …` does, is none.
pub const ADDRESSED: &str = r"id: python-addressed
language: Python
rule:
  kind: comment
  regex: '#\s*((?i:noqa)\b|type:\s*ignore\b|pyright:\s*\S|(ruff|flake8):\s*(noqa|disable|enable)\b|(ruff:\s*)?isort:\s*(skip_file|skip|off|on|split)\b|fmt:\s*(off|on|skip)\b|yapf:\s*(disable|enable)\b|pragma:\s*no\s+(cover|branch)\b|(mypy|pylint):\s*\S|nosec\b)'
";
