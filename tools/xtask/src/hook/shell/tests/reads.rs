// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a call of `gh` is read where two readings would part: a value
//! joined to a short option, two bodies, the method of `graphql`, a body
//! beside a query, several events, the query part of a path, and the two
//! forms of a placeholder.

use super::on_topic;
use crate::hook::shell::Refusal;

/// A value that is joined to a short option is that option's value, and
/// its letters are no options of their own.
///
/// Scenario: the path of a merge with the method `GET` joined to `-X`,
/// alone and in a cluster behind `-i`, each beside a field; a write to
/// the reviews with the approving event joined to `-f`, alone and beside a
/// joined `GET`; `gh pr merge` with `-R` and a joined repository that is
/// the letter `h`, and one that opens with it beside the option that
/// turns an armed merge off; and a review that comments, with `-R` and a
/// joined repository that is the letter `a`.
///
/// Expected behavior:
/// - with `GET` joined to `-X`, the call is a read and goes ahead;
/// - the event joined to `-f` is refused as an approval by hand, and goes
///   ahead where the joined method makes the call a read;
/// - the merge with the repository `h` is refused as a merge by hand: the
///   letter asks for no help;
/// - the armed merge is turned off, and the review of the repository `a`
///   goes ahead: the letter approves nothing.
#[test]
fn a_value_joined_to_a_short_option_is_that_options_value() {
    for line in [
        "gh api -XGET repos/o/r/pulls/41/merge -f note=1",
        "gh api -iXget repos/o/r/pulls/41/merge -f note=1",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
    assert_eq!(
        on_topic("gh api repos/o/r/pulls/41/reviews -fevent=APPROVE"),
        Some(Refusal::ApprovedByHand)
    );
    assert_eq!(
        on_topic("gh api -XGET repos/o/r/pulls/41/reviews -fevent=APPROVE"),
        None
    );
    assert_eq!(on_topic("gh pr merge 41 -Rh"), Some(Refusal::MergedByHand));
    assert_eq!(on_topic("gh pr merge 41 -Rhub/part --disable-auto"), None);
    assert_eq!(on_topic("gh pr review 41 --comment -Ra"), None);
}

/// Of two bodies that a call names with `--input`, the last is its body.
///
/// Scenario: `graphql` with a file and then standard input, fed a query
/// that only reads, and with the two in the other order; a write to the
/// reviews with a file and then standard input, fed an event that
/// comments, and with standard input first, fed the approving event.
///
/// Expected behavior:
/// - with standard input last, the body is what the line feeds, and each
///   call goes ahead;
/// - with the file last, the body is not on the line, and each call is
///   refused as unread, the one that is fed an approving event too.
#[test]
fn of_two_bodies_the_last_is_the_body_of_the_call() {
    let reading = "{\"query\": \"query { viewer { login } }\"}";
    for line in [
        format!("gh api graphql --input body.json --input - <<'EOF'\n{reading}\nEOF"),
        "gh api repos/o/r/pulls/41/reviews --input review.json --input - <<< '{\"event\": \"COMMENT\"}'".to_owned(),
    ] {
        assert_eq!(on_topic(&line), None, "{line}");
    }
    for line in [
        format!("gh api graphql --input - --input body.json <<'EOF'\n{reading}\nEOF"),
        "gh api repos/o/r/pulls/41/reviews --input - --input review.json <<< '{\"event\": \"APPROVE\"}'".to_owned(),
    ] {
        assert_eq!(on_topic(&line), Some(Refusal::UnreadBody), "{line}");
    }
}

/// `graphql` is judged whatever method the call names.
///
/// Scenario: `graphql` with the method `GET`, by `-X` and by `--method=`
/// in small letters: a query that queues a merge, one that dismisses a
/// review, and one that only reads.
///
/// Expected behavior:
/// - the first is refused as a merge by hand;
/// - the second is refused as a dismissal by hand;
/// - the read goes ahead.
#[test]
fn graphql_is_judged_whatever_the_method() {
    assert_eq!(
        on_topic(
            "gh api -X GET graphql -f query='mutation { enqueuePullRequest(input: {pullRequestId: \"PR_x\"}) { clientMutationId } }'"
        ),
        Some(Refusal::MergedByHand)
    );
    assert_eq!(
        on_topic(
            "gh api --method=get graphql -f query='mutation { dismissPullRequestReview(input: {pullRequestReviewId: \"PRR_x\", message: \"over\"}) { clientMutationId } }'"
        ),
        Some(Refusal::DismissedByHand)
    );
    assert_eq!(
        on_topic("gh api -X GET graphql -f query='query { viewer { login } }'"),
        None
    );
}

/// A query on the line does not excuse a body that the line does not hold.
///
/// Scenario: `graphql` with a query that only reads in a field, and
/// beside it a body from a file; a body from standard input with nothing
/// fed; the same behind a pipe; and a body from standard input that the
/// line feeds, whose query only reads too.
///
/// Expected behavior:
/// - each of the first three is refused as unread;
/// - with the body on the line, the call goes ahead.
#[test]
fn a_query_on_the_line_does_not_excuse_a_body_that_the_line_does_not_hold() {
    let read = "gh api graphql -f query='query { viewer { login } }'";
    for line in [
        format!("{read} --input more.json"),
        format!("{read} --input -"),
        format!("git log -1 --format=%B | {read} --input -"),
    ] {
        assert_eq!(on_topic(&line), Some(Refusal::UnreadBody), "{line}");
    }
    let fed = format!("{read} --input - <<< '{{\"query\": \"query {{ viewer {{ id }} }}\"}}'");
    assert_eq!(on_topic(&fed), None, "{fed}");
}

/// Each field that gives a review its event is read, wherever it stands
/// among the others.
///
/// Scenario: a write to the reviews of a pull request with three fields
/// `event`, by three options, of which the first, the second or the last
/// is the approving one and the others comment; and with three that
/// comment or ask for changes.
///
/// Expected behavior:
/// - with the approving event first, second or last, the call is refused
///   as an approval by hand;
/// - with none, it goes ahead.
#[test]
fn each_field_that_gives_a_review_its_event_is_read() {
    let write = "gh api repos/o/r/pulls/41/reviews";
    for events in [
        "-f event=APPROVE -F event=COMMENT --raw-field event=COMMENT",
        "-f event=COMMENT -F event=approve --raw-field event=COMMENT",
        "-f event=COMMENT -F event=COMMENT --raw-field event=APPROVE",
    ] {
        let line = format!("{write} {events}");
        assert_eq!(on_topic(&line), Some(Refusal::ApprovedByHand), "{line}");
    }
    let none =
        format!("{write} -f event=COMMENT -F event=REQUEST_CHANGES --raw-field event=COMMENT");
    assert_eq!(on_topic(&none), None, "{none}");
}

/// A review's event that stands in the query part of a path is read as a
/// field is.
///
/// Scenario: a write to the reviews of a pull request, and to the events
/// of one review, with the approving event after the `?` of the path:
/// alone; after another parameter, in small letters; with a letter of the
/// key and one of the value as escapes; after a `;` and with a `+` behind
/// it; and where the call is a write by a field and names no method. Then
/// `graphql` with a query that merges in its query part. Then what does
/// not approve: the same path read; an event that comments beside a text
/// that holds the approving word; the approving word in the value of
/// another key; what follows a `#`; and an event that comments beside a
/// body that the line feeds.
///
/// Expected behavior:
/// - each of the first five is refused as an approval by hand;
/// - the query that merges is refused as a merge by hand;
/// - each of the last five goes ahead.
#[test]
fn an_event_in_the_query_part_of_a_path_is_read_as_a_field_is() {
    for line in [
        "gh api -X POST 'repos/o/r/pulls/41/reviews?event=APPROVE'",
        "gh api --method POST 'repos/o/r/pulls/41/reviews/9/events?body=fine&event=approve'",
        "gh api -X POST 'repos/o/r/pulls/41/reviews?%65vent=%41PPROVE'",
        "gh api -X POST 'repos/o/r/pulls/41/reviews?body=fine;event=APPROVE+'",
        "gh api 'repos/o/r/pulls/41/reviews?event=APPROVE' -f body='reads well'",
    ] {
        assert_eq!(on_topic(line), Some(Refusal::ApprovedByHand), "{line}");
    }
    assert_eq!(
        on_topic(
            "gh api 'graphql?query=mutation+%7B+mergePullRequest(input:+%7B%7D)+%7B+clientMutationId+%7D+%7D'"
        ),
        Some(Refusal::MergedByHand)
    );
    for line in [
        "gh api 'repos/o/r/pulls/41/reviews?event=APPROVE'",
        "gh api -X POST 'repos/o/r/pulls/41/reviews?event=COMMENT&body=I+would+not+APPROVE'",
        "gh api -X POST 'repos/o/r/pulls/41/reviews?note=event=APPROVE'",
        "gh api -X POST 'repos/o/r/pulls/41/reviews#?event=APPROVE'",
        "gh api 'repos/o/r/pulls/41/reviews?event=COMMENT' --input - <<< '{\"body\": \"a note\"}'",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// A placeholder that `gh` fills is read alike in its two forms: a part
/// of a path that holds one may be any part.
///
/// Scenario: a write to a path of a pull request whose last part is the
/// branch's placeholder after a colon, alone, before an ending and inside
/// a longer part, before a dash; one with the repository's placeholder in
/// the place of `pulls`; and one under a review, whose last part is the
/// placeholder. Then what is no placeholder or no act: the colon and a
/// name that goes on with a letter or with `_`; a branch deleted by its
/// placeholder; and a read of a path that ends in one.
///
/// Expected behavior:
/// - each of the first four is refused as a merge by hand;
/// - the write under a review is refused as a dismissal by hand;
/// - each of the last four goes ahead.
#[test]
fn a_placeholder_after_a_colon_is_read_as_one_in_braces_is() {
    for line in [
        "gh api -X PUT repos/:owner/:repo/pulls/41/:branch",
        "gh api -X PUT repos/o/r/pulls/41/:branch.json",
        "gh api -X PUT repos/o/r/pulls/41/mer:branch-x",
        "gh api -X PUT repos/o/r/:repo/41/merge",
    ] {
        assert_eq!(on_topic(line), Some(Refusal::MergedByHand), "{line}");
    }
    assert_eq!(
        on_topic("gh api -X PUT repos/o/r/pulls/41/reviews/7/:branch"),
        Some(Refusal::DismissedByHand)
    );
    for line in [
        "gh api -X PUT repos/o/r/pulls/41/:branches",
        "gh api -X PUT repos/o/r/pulls/41/:owner_x",
        "gh api -X DELETE repos/:owner/:repo/git/refs/heads/:branch",
        "gh api repos/:owner/:repo/pulls/41/:branch",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}
