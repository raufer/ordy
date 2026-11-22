// SPDX-License-Identifier: MIT OR Apache-2.0
//! The squashed commit's message.

use crate::known::branch::Trailer;
use crate::land::message::{Message, composed};

/// Returns the trailer `key: value`.
fn trailer(key: &str, value: &str) -> Trailer {
    Trailer {
        key: key.to_owned(),
        value: value.to_owned(),
    }
}

/// A description whose `## Task` holds a comment and two paragraphs, and
/// whose `## Scope` follows.
const DESCRIPTION: &str = "## Task\n\n<!-- What this change does. -->\n\nIt lands a pull request.\n\nIt says why.\n\n## Scope\n\nThe files.\n";

/// The message is the title and number, the task, each kept trailer once
/// and sorted by its key's place and its value, then each distinct
/// co-author.
///
/// Scenario: pull request 7, titled `feat(x): y`, with the description
/// above, is composed from eleven trailers: two co-authors, one twice and
/// one under a lowercase key; `Test-Change` three times, once repeated and
/// once with no value; one `Known-Finding`; one `Guides-Ack`; and a
/// `Signed-off-by` and a `Refs`, which are not kept.
///
/// Expected behavior:
/// - the subject is `feat(x): y (#7)`;
/// - the body is the task's two paragraphs, a blank line, then the two
///   `Test-Change` trailers by their value, the `Known-Finding`, the
///   `Guides-Ack`, and the two co-authors by their value, under the key
///   `Co-Authored-By`;
/// - the trailers it says it wrote are exactly the lines of that last
///   paragraph;
/// - its lines are the subject, a blank line and the body's lines.
#[test]
fn the_message_is_the_title_the_task_and_each_kept_trailer_once_then_the_co_authors() {
    let trailers = [
        trailer("Co-Authored-By", "B Writer <b@example.org>"),
        trailer("Test-Change", "b.rs::t the reason"),
        trailer("Guides-Ack", "src/AGENTS.md, the hub names no file"),
        trailer("Test-Change", "a.rs::t the reason"),
        trailer("Test-Change", "b.rs::t the reason"),
        trailer("Known-Finding", "STRUCT-001 \"a.rs\" the reason"),
        trailer("co-authored-by", "A Writer <a@example.org>"),
        trailer("Co-Authored-By", "B Writer <b@example.org>"),
        trailer("Signed-off-by", "A Person <p@example.org>"),
        trailer("Refs", "elsewhere"),
        trailer("Test-Change", ""),
    ];
    let body = "It lands a pull request.\n\nIt says why.\n\nTest-Change: a.rs::t the reason\nTest-Change: b.rs::t the reason\nKnown-Finding: STRUCT-001 \"a.rs\" the reason\nGuides-Ack: src/AGENTS.md, the hub names no file\nCo-Authored-By: A Writer <a@example.org>\nCo-Authored-By: B Writer <b@example.org>";

    let message = composed("feat(x): y", 7, DESCRIPTION, &trailers);

    assert_eq!(
        message,
        Message {
            subject: "feat(x): y (#7)".to_owned(),
            body: body.to_owned(),
            trailers: body
                .split("\n\n")
                .last()
                .expect("the body ends with the trailers")
                .lines()
                .map(str::to_owned)
                .collect(),
        }
    );
    let mut lines = vec!["feat(x): y (#7)", ""];
    lines.extend(body.lines());
    assert_eq!(message.lines(), lines);
}

/// A message with no task, or with no trailer, holds what there is.
///
/// Scenario: pull request 7 is composed three times: from a description
/// with no `## Task` and one `Test-Change`; from the description above and
/// no trailer; and from no description and no trailer.
///
/// Expected behavior:
/// - the first body is the trailer alone;
/// - the second body is the task alone;
/// - the third body is empty, and its lines are the subject alone.
#[test]
fn a_message_with_no_task_or_no_trailer_holds_what_there_is() {
    let only = [trailer("Test-Change", "a.rs::t the reason")];

    let trailed = composed("feat(x): y", 7, "## Scope\n\nThe files.\n", &only);
    let tasked = composed("feat(x): y", 7, DESCRIPTION, &[]);
    let bare = composed("feat(x): y", 7, "", &[]);

    assert_eq!(trailed.body, "Test-Change: a.rs::t the reason");
    assert_eq!(tasked.body, "It lands a pull request.\n\nIt says why.");
    assert_eq!(bare.body, "");
    assert_eq!(bare.lines(), ["feat(x): y (#7)"]);
}
