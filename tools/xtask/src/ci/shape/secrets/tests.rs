// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{Read, expressions};

/// An expression is read with its white space taken out and its case
/// folded, between its braces, and an `if` is one whole.
///
/// Scenario: a value that holds two expressions around plain text, the
/// first with spaces, a line break and capitals inside it; a value that
/// opens an expression and does not close it; a value with no expression;
/// and the value of an `if`, with no braces.
///
/// Expected behavior:
/// - the two expressions are given, each without white space and in small
///   letters, and the text between them is not;
/// - an expression that is not closed is given to the value's end;
/// - a value with no expression gives none;
/// - an `if` gives its whole value as one expression.
#[test]
fn an_expression_is_read_without_white_space_in_small_letters() {
    assert_eq!(
        expressions(
            "a ${{ toJSON(\n Secrets ) }} b ${{ GitHub.Ref }} c",
            Read::Braces
        ),
        ["tojson(secrets)", "github.ref"]
    );
    assert_eq!(
        expressions("x ${{ github . token", Read::Braces),
        ["github.token"]
    );
    assert_eq!(
        expressions("secrets and github", Read::Braces),
        Vec::<String>::new()
    );
    assert_eq!(
        expressions("github.event_name == 'push' && always()", Read::Whole),
        ["github.event_name=='push'&&always()"]
    );
}
