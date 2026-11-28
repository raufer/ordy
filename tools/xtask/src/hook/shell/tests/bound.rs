// SPDX-License-Identifier: MIT OR Apache-2.0
//! How much of what a line feeds its calls of `gh` read between them, and
//! what a call past that is.

use crate::hook::shell::{Refusal, judge};

/// The most that the calls of one line read of what it feeds: each text
/// counted as its bytes and one more, for each call that reads it.
const MOST: usize = 1_048_576;

/// Returns a JSON object of `length` bytes whose query only reads.
fn reading(length: usize) -> String {
    let open = "{\"query\": \"query { viewer { login } }\", \"pad\": \"";
    let close = "\"}";
    let pad = "x".repeat(length - open.len() - close.len());
    format!("{open}{pad}{close}")
}

/// Returns what the guard answers to `line` with the branch `topic`
/// checked out.
fn answer(line: &str) -> Option<Refusal> {
    judge(line, Some("topic"))
}

/// A call that reads from standard input exactly as much as the calls of
/// a line are given goes ahead.
///
/// Scenario: `gh api graphql` reads its body from standard input, and a
/// here-string feeds it a JSON object of one byte less than the bound,
/// whose query only reads: the one text counts as the bound.
///
/// Expected behavior:
/// - the text holds one byte less than the bound;
/// - the call goes ahead.
#[test]
fn a_call_that_reads_as_much_as_the_bound_goes_ahead() {
    let body = reading(MOST - 1);
    let line = format!("gh api graphql --input - <<< '{body}'");

    assert_eq!(body.len(), 1_048_575);
    assert_eq!(answer(&line), None);
}

/// A call that would read one character more than the calls of a line are
/// given is refused as unread.
///
/// Scenario: `gh api graphql` reads its body from standard input, and a
/// here-string feeds it a JSON object of as many bytes as the bound, whose
/// query only reads: the one text counts as one more than the bound.
///
/// Expected behavior:
/// - the text holds as many bytes as the bound;
/// - the call is refused as one whose body the guard does not read.
#[test]
fn a_call_that_would_read_past_the_bound_is_unread() {
    let body = reading(MOST);
    let line = format!("gh api graphql --input - <<< '{body}'");

    assert_eq!(body.len(), 1_048_576);
    assert_eq!(answer(&line), Some(Refusal::UnreadBody));
}

/// The calls of a line share the bound: each text counts once for each
/// call that reads it.
///
/// Scenario: a here-document of 400,000 bytes and its line feed, a JSON
/// object whose query only reads, at the end of a line of two calls of
/// `gh api graphql` that read their body from standard input, and of a
/// line of three.
///
/// Expected behavior:
/// - two calls read 800,004 characters between them, and the line goes
///   ahead;
/// - the third would bring that to 1,200,006, and the line is refused as
///   unread.
#[test]
fn the_calls_of_a_line_share_the_bound() {
    let body = reading(400_000);
    let call = "gh api graphql --input -";
    let two = format!("{call}; {call} <<'EOF'\n{body}\nEOF");
    let three = format!("{call}; {call}; {call} <<'EOF'\n{body}\nEOF");

    assert_eq!(answer(&two), None);
    assert_eq!(answer(&three), Some(Refusal::UnreadBody));
}

/// A write to the reviews of a pull request that reads standard input
/// shares the bound with the calls before it.
///
/// Scenario: a here-document of 400,000 bytes and its line feed, a JSON
/// object that holds no event, at the end of a line in which a write to
/// the reviews reads its body from standard input after one call of
/// `gh api graphql` that does, and of a line in which it does so after
/// two.
///
/// Expected behavior:
/// - after one call, the write reads the text and goes ahead;
/// - after two, it would read past the bound, and the line is refused as
///   unread.
#[test]
fn a_write_to_the_reviews_shares_the_bound_with_the_calls_before_it() {
    let body = reading(400_000);
    let call = "gh api graphql --input -; ";
    let write = format!("gh api repos/o/r/pulls/41/reviews --input - <<'EOF'\n{body}\nEOF");
    let second = format!("{call}{write}");
    let third = format!("{call}{call}{write}");

    assert_eq!(answer(&second), None);
    assert_eq!(answer(&third), Some(Refusal::UnreadBody));
}

/// A call that cannot be one of the three acts reads nothing of what the
/// line feeds.
///
/// Scenario: a here-document of 540,000 bytes, a JSON object whose query
/// only reads, at the end of two lines; two calls that read it would pass
/// the bound. In the first line, four comments on an issue that read their
/// body from standard input stand before one call of `gh api graphql` that
/// does. In the second, four calls of `graphql` whose query only reads, on
/// the line, each with a variable read from standard input, stand before
/// that one call.
///
/// Expected behavior:
/// - the first line goes ahead: the one call of `graphql` alone has read;
/// - the second goes ahead: a variable is read only for a review.
#[test]
fn a_call_that_cannot_be_one_of_the_acts_reads_nothing_of_what_the_line_feeds() {
    let body = reading(540_000);
    let fed = |calls: &str| format!("{calls}gh api graphql --input - <<'EOF'\n{body}\nEOF");
    let comment = "gh api repos/o/r/issues/7/comments --input -; ";
    let paged = "gh api graphql -F after=@- -f query='query($after: String) { viewer { repositories(first: 1, after: $after) { nodes { name } } } }'; ";

    assert_eq!(answer(&fed(&comment.repeat(4))), None);
    assert_eq!(answer(&fed(&paged.repeat(4))), None);
}

/// An act that the line holds outranks the bound.
///
/// Scenario: a here-document of 540,000 bytes, a JSON object whose query
/// only reads, at the end of two lines of two calls of `gh api graphql`
/// that read their body from standard input: the second call would read
/// past the bound. In the first line the second call holds a query of its
/// own that only reads; in the second line, one that merges.
///
/// Expected behavior:
/// - the first line is refused as unread;
/// - the second is refused as a merge by hand.
#[test]
fn an_act_that_the_line_holds_outranks_the_bound() {
    let body = reading(540_000);
    let call = "gh api graphql --input -";
    let fed = |query: &str| format!("{call}; {call} -f query='{query}' <<'EOF'\n{body}\nEOF");
    let reads = fed("query { viewer { id } }");
    let merges =
        fed("mutation { mergePullRequest(input: {pullRequestId: \"PR_x\"}) { clientMutationId } }");

    assert_eq!(answer(&reads), Some(Refusal::UnreadBody));
    assert_eq!(answer(&merges), Some(Refusal::MergedByHand));
}
