// SPDX-License-Identifier: MIT OR Apache-2.0
//! The directives that comments give a tool, `# <tool>: <verb>(<arguments>)`,
//! of any tool, read from the parser's comments and never from a string.

use facts::Pragma;

use crate::given::{at, read};

/// Returns the pragma of `tool` and `verb` with `arguments`, at `line` and
/// `column`.
fn pragma(tool: &str, verb: &str, arguments: &[&str], line: u32, column: u32) -> Pragma {
    Pragma {
        tool: tool.to_owned(),
        verb: verb.to_owned(),
        arguments: arguments.iter().map(|each| (*each).to_owned()).collect(),
        place: at(line, column),
    }
}

/// Each directive of any tool in a comment is a pragma, at its `#`, with its arguments split at commas and trimmed.
///
/// Scenario: a file whose comments are `# tool: loads(a.b, c.d)` after an import; `# note # check: verb_1(one , , two)`, whose directive follows another `#`; `# noqa: E501` and `# type: ignore[attr]`, with no brackets; `#tool.v2-x:go-on()`, with no space and no argument; `# gate: needs(src.a)  # other: later(z)`, with two directives; `# 1tool: loads(x)`, whose tool's word starts with a digit; `# tool: loads(unclosed`, with no closing bracket; and `# deep: verb(é)`, indented. A string on the second line holds `# tool: loads(no.string)`.
///
/// Expected behavior:
/// - the pragmas are exactly six, in the order written: `tool` `loads` with `a.b` and `c.d`; `check` `verb_1` with `one` and `two`, the empty argument dropped; `tool.v2-x` `go-on` with none; `gate` `needs` with `src.a` and `other` `later` with `z`, both of one comment; and `deep` `verb` with `é`;
/// - each is at the `#` that opens it, the column counted in characters;
/// - the string's text, the comments with no brackets, the word that starts with a digit and the unclosed bracket give none.
#[test]
fn each_directive_of_any_tool_in_a_comment_is_a_pragma_at_its_hash() {
    let source = "import a  # tool: loads(a.b, c.d)\nx = \"# tool: loads(no.string)\"\n# note # check: verb_1(one , , two)\n# noqa: E501\n# type: ignore[attr]\n#tool.v2-x:go-on()\n# gate: needs(src.a)  # other: later(z)\n# 1tool: loads(x)\n# tool: loads(unclosed\n    # deep: verb(é)\n";

    let found = read(source).pragmas;

    assert_eq!(
        found,
        [
            pragma("tool", "loads", &["a.b", "c.d"], 1, 11),
            pragma("check", "verb_1", &["one", "two"], 3, 8),
            pragma("tool.v2-x", "go-on", &[], 6, 1),
            pragma("gate", "needs", &["src.a"], 7, 1),
            pragma("other", "later", &["z"], 7, 23),
            pragma("deep", "verb", &["é"], 10, 5),
        ]
    );
}

/// A file that the grammar refuses still gives the pragmas of its comments.
///
/// Scenario: a file whose first line is `import (`, which the grammar refuses, and whose second is `# tool: loads(a.b)`.
///
/// Expected behavior:
/// - the pragma is read, at line 2, column 1.
#[test]
fn a_file_that_the_grammar_refuses_still_gives_its_pragmas() {
    let source = "import (\n# tool: loads(a.b)\n";

    let found = read(source).pragmas;

    assert_eq!(found, [pragma("tool", "loads", &["a.b"], 2, 1)]);
}

/// A `#` inside a directive's arguments opens no directive of its own: the next is read after the closing bracket.
///
/// Scenario: one comment, `# tool: loads(a # inner: verb(b)) # after: go(c)`, whose first directive's arguments hold `# inner: verb(b`.
///
/// Expected behavior:
/// - the pragmas are exactly two: `tool` `loads` with the one argument `a # inner: verb(b`, at column 1, and `after` `go` with `c`, at column 35;
/// - the `#` inside the arguments gives none.
#[test]
fn a_hash_inside_a_directive_s_arguments_opens_no_directive_of_its_own() {
    let source = "# tool: loads(a # inner: verb(b)) # after: go(c)\n";

    let found = read(source).pragmas;

    assert_eq!(
        found,
        [
            pragma("tool", "loads", &["a # inner: verb(b"], 1, 1),
            pragma("after", "go", &["c"], 1, 35),
        ]
    );
}
