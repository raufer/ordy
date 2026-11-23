// SPDX-License-Identifier: MIT OR Apache-2.0
//! The explanations, read; and a line that is no explanation, one that names a commit and no rule, or one given twice, refused at its line.

use super::Explanation;
use crate::Unread;
use crate::records::Roots;

/// Reads `text` as the reader does for a codebase whose one root is its top.
fn read(text: &str) -> Result<Vec<Explanation>, Unread> {
    super::read(text, &Roots::top())
}

/// Each explanation is read with its rule, its fingerprint or none, its commit or none, and its reason.
///
/// Scenario: a file of two explanations and a line that holds nothing: one of a breach of `no-client` at `c2`, its fingerprint spelt by paths, and one of the rule `custom` as a whole, at every commit.
///
/// Expected behavior:
/// - the two are read, in the file's order, each field as given and the ones absent as none, the fingerprint's names read as the modules that they name.
#[test]
fn each_explanation_is_read_with_its_rule_fingerprint_commit_and_reason() {
    let text = concat!(
        r#"{"rule": "no-client", "fingerprint": ["app/b.py", "app/client/__init__.py"], "commit": "c2", "reason": "The engine counts the parent package."}"#,
        "\n\n",
        r#"{"rule": "custom", "reason": "import-linter judges no rule of a type of its own."}"#,
        "\n",
    );

    let read = read(text);

    assert_eq!(
        read,
        Ok(vec![
            Explanation {
                rule: "no-client".to_owned(),
                fingerprint: Some(vec!["app.b".to_owned(), "app.client".to_owned()]),
                commit: Some("c2".to_owned()),
                reason: "The engine counts the parent package.".to_owned(),
            },
            Explanation {
                rule: "custom".to_owned(),
                fingerprint: None,
                commit: None,
                reason: "import-linter judges no rule of a type of its own.".to_owned(),
            },
        ])
    );
}

/// A line that is no explanation, or that explains what a line above explains, is refused at its line.
///
/// Scenario: the members are ten files: a line that is not JSON; one with no rule and no commit; one that names a commit and no rule; one that names a commit and a fingerprint and no rule; one with no reason; one whose fingerprint holds a number; one whose commit is empty; one with a field that no explanation has; one that gives its reason twice; and one explanation given twice.
///
/// Expected behavior:
/// - each is refused at its line, with the sentence that says what is wrong there.
#[test]
fn a_line_that_is_no_explanation_or_explains_twice_is_refused_at_its_line() {
    const ALONE: &str = "The line names a commit and no rule: a commit that the records do not answer is a difference, and no explanation covers it.";
    let once = r#"{"rule": "a", "reason": "Why."}"#;
    let faults = [
        (
            "nope".to_owned(),
            Unread::at(
                1,
                "The line is not JSON: expected ident at line 1 column 2.",
            ),
        ),
        (
            r#"{"reason": "Why."}"#.to_owned(),
            Unread::at(1, "`rule` is not a text that is not empty."),
        ),
        (
            r#"{"commit": "c3", "reason": "Not run."}"#.to_owned(),
            Unread::at(1, ALONE),
        ),
        (
            r#"{"fingerprint": ["x", "y"], "commit": "c1", "reason": "Why."}"#.to_owned(),
            Unread::at(1, ALONE),
        ),
        (
            r#"{"rule": "a"}"#.to_owned(),
            Unread::at(1, "`reason` is not a text that is not empty."),
        ),
        (
            r#"{"rule": "a", "fingerprint": ["x", 1], "reason": "Why."}"#.to_owned(),
            Unread::at(1, "`fingerprint` is not a list of texts."),
        ),
        (
            r#"{"rule": "a", "commit": "", "reason": "Why."}"#.to_owned(),
            Unread::at(1, "`commit` is not a text that is not empty."),
        ),
        (
            r#"{"rule": "no-client", "fingerprint": ["app.b", "app.client"], "comit": "c1", "reason": "Why."}"#.to_owned(),
            Unread::at(1, "The line holds the field `comit`, which no explanation has: an explanation widens what passes, so a field that the reader does not know is refused."),
        ),
        (
            r#"{"rule": "a", "reason": "First.", "reason": "Second."}"#.to_owned(),
            Unread::at(1, "The line gives the field `reason` twice, and the reader takes neither value."),
        ),
        (
            format!("{once}\n{once}\n"),
            Unread::at(2, "The line explains what a line above already explains."),
        ),
    ];

    for (text, refused) in faults {
        assert_eq!(read(&text), Err(refused.clone()), "{refused}");
    }
}

/// An explanation's fingerprint is read under the codebase's roots, as a record's names are, and a name that names no module is refused at its line.
///
/// Scenario: one explanation names `services/api/shop/web/views.py` and `services/api/shop/clients/http.py`, and is read under the roots `.` and `services/api`, and under the top alone; then a second line names `shop/../web/views.py`, read under the top alone.
///
/// Expected behavior:
/// - under the two roots the fingerprint is `shop.web.views` and `shop.clients.http`, and under the top alone `services.api.shop.web.views` and `services.api.shop.clients.http`;
/// - the line that names a path with a part `..` is refused at line 2, naming the name and why.
#[test]
fn an_explanation_s_fingerprint_is_read_under_the_roots_and_a_name_of_no_module_is_refused() {
    let line = r#"{"rule": "no-clients", "fingerprint": ["services/api/shop/web/views.py", "services/api/shop/clients/http.py"], "reason": "Why."}"#;
    let two = Roots::given(&[".".to_owned(), "services/api".to_owned()]).unwrap();
    let fingerprint = |read: Result<Vec<Explanation>, Unread>| {
        read.map(|given| {
            given
                .into_iter()
                .map(|one| one.fingerprint)
                .collect::<Vec<_>>()
        })
    };
    let names = |one: &str, two: &str| vec![Some(vec![one.to_owned(), two.to_owned()])];
    let faulty = format!(
        "{line}\n{}",
        r#"{"rule": "no-clients", "fingerprint": ["shop/../web/views.py", "shop/clients/http.py"], "reason": "Why."}"#
    );

    assert_eq!(
        fingerprint(super::read(line, &two)),
        Ok(names("shop.web.views", "shop.clients.http"))
    );
    assert_eq!(
        fingerprint(read(line)),
        Ok(names(
            "services.api.shop.web.views",
            "services.api.shop.clients.http"
        ))
    );
    assert_eq!(
        read(&faulty),
        Err(Unread::at(
            2,
            "`fingerprint` names `shop/../web/views.py`, which is not read as a module: a path with a part `.` or `..` is not read from the codebase's top."
        ))
    );
}
