// SPDX-License-Identifier: MIT OR Apache-2.0
//! A query read as a GraphQL document by its grammar: where a block string
//! and a comment end; and what a call of `graphql` gives a review: a
//! variable's value, a list among the variables, each text that the line
//! feeds, and the event that dismisses.

use super::on_topic;
use crate::hook::shell::Refusal;

/// A query that submits a review with the event that the variable `$how`
/// holds.
const SUBMITS: &str = "mutation($how: PullRequestReviewEvent!) { submitPullRequestReview(input: {pullRequestReviewId: \"PRR_x\", event: $how}) { clientMutationId } }";

/// Returns `gh api graphql` with `query` as its one field.
fn asking(query: &str) -> String {
    format!("gh api graphql -f query='{query}'")
}

/// In a block string a backslash means something only before three
/// quotes, which then do not end the string.
///
/// Scenario: a comment whose text is a block string that holds two
/// backslashes and then three quotes, more text, and the three quotes that
/// end it; after it, in the first query, a mutation that merges, and in
/// the second nothing more, the name of that mutation standing in the
/// text itself after the escaped quotes.
///
/// Expected behavior:
/// - the first query is refused as a merge by hand: the string ends at
///   its second three quotes, and the mutation stands outside it;
/// - the second goes ahead: the name stands inside the string.
#[test]
fn a_backslash_in_a_block_string_means_something_only_before_three_quotes() {
    let outside = asking(
        "mutation { addComment(input: {subjectId: \"PR_x\", body: \"\"\"a\\\\\"\"\" b \"\"\"}) { clientMutationId } mergePullRequest(input: {pullRequestId: \"PR_x\"}) { clientMutationId } }",
    );
    let inside = asking(
        "mutation { addComment(input: {subjectId: \"PR_x\", body: \"\"\"a\\\\\"\"\" mergePullRequest \"\"\"}) { clientMutationId } }",
    );

    assert_eq!(on_topic(&outside), Some(Refusal::MergedByHand));
    assert_eq!(on_topic(&inside), None);
}

/// A block string ends at its three quotes: what stands right after them
/// is read, and no character sooner or later.
///
/// Scenario: a comment whose text is a block string, and right after the
/// comment a mutation that queues a merge; the same with an empty block
/// string, six quotes in a row; and a block string that is followed at
/// once by a plain string, which holds the name of a mutation that merges.
///
/// Expected behavior:
/// - after the block string, and after the empty one, the mutation is
///   read, and each query is refused as a merge by hand;
/// - the name inside the plain string names nothing, and that query goes
///   ahead.
#[test]
fn what_stands_right_after_a_block_string_is_read() {
    for text in ["\"\"\"a note\"\"\"", "\"\"\"\"\"\""] {
        let line = asking(&format!(
            "mutation {{ addComment(input: {{subjectId: \"PR_x\", body: {text}}}) {{ clientMutationId }} enqueuePullRequest(input: {{pullRequestId: \"PR_y\"}}) {{ clientMutationId }} }}"
        ));
        assert_eq!(on_topic(&line), Some(Refusal::MergedByHand), "{line}");
    }
    let adjacent = asking(
        "mutation { addLabelsToLabelable(input: {labelableId: \"\"\"PR_x\"\"\"\"mergePullRequest\", labelIds: []}) { clientMutationId } }",
    );
    assert_eq!(on_topic(&adjacent), None, "{adjacent}");
}

/// A comment ends at a carriage return that stands alone, as at a line
/// feed, and so does a string that its line leaves open.
///
/// Scenario: a document of two operations, the first a read with a comment
/// behind it, then a carriage return and a mutation that merges; the same
/// with a string left open before the carriage return in the place of the
/// comment; and a read whose comment names that mutation and ends at a
/// carriage return.
///
/// Expected behavior:
/// - the mutation after the comment, and the one after the open string,
///   are refused as a merge by hand;
/// - the read whose comment only names the mutation goes ahead.
#[test]
fn a_comment_ends_at_a_carriage_return_that_stands_alone() {
    let merge =
        "mutation B { mergePullRequest(input: {pullRequestId: \"PR_x\"}) { clientMutationId } }";
    let commented = format!("query A {{ viewer {{ login }} }} # the read first\r {merge}");
    let open = format!("query A {{ viewer(note: \"left open) {{ login }} }}\r {merge}");
    for document in [commented, open] {
        let line = format!("gh api graphql -f operationName=B -f query='{document}'");
        assert_eq!(on_topic(&line), Some(Refusal::MergedByHand), "{line:?}");
    }
    let named = asking("query { # mergePullRequest is a mutation\r viewer { login } }");
    assert_eq!(on_topic(&named), None, "{named:?}");
}

/// A variable's value is compared with the blanks around it taken off,
/// on the line and where it is read from standard input.
///
/// Scenario: a query that submits a review with the event of a variable.
/// The variable is read from standard input, which a here-document feeds
/// the approving word with blanks before it, a blank and a line feed
/// after it; it is given on the line with a blank before the word; and it
/// is fed, and then given, a longer word and a sentence that hold the
/// approving word.
///
/// Expected behavior:
/// - with the word and blanks around it, fed or on the line, the call is
///   refused as an approval by hand;
/// - with a longer word or a sentence, it goes ahead.
#[test]
fn a_value_of_a_variable_is_compared_without_the_blanks_around_it() {
    let fed =
        |text: &str| format!("gh api graphql -F how=@- -f query='{SUBMITS}' <<'EOF'\n{text}\nEOF");
    let given = |text: &str| format!("gh api graphql -f how='{text}' -f query='{SUBMITS}'");

    for line in [fed("  APPROVE "), given(" APPROVE")] {
        assert_eq!(on_topic(&line), Some(Refusal::ApprovedByHand), "{line}");
    }
    for line in [fed("APPROVED"), given("I would APPROVE")] {
        assert_eq!(on_topic(&line), None, "{line}");
    }
}

/// A list among the variables of a body is read, item by item, however
/// deep it stands.
///
/// Scenario: a body of JSON that `graphql` reads from a here-document,
/// with a query that submits a review. Its variables hold a list of two
/// inputs of which the second has the approving event; then a list inside
/// a list whose one item is the approving word; then a list of two texts
/// of which one is a sentence with that word.
///
/// Expected behavior:
/// - with the approving event in the list, and in the list inside a
///   list, the call is refused as an approval by hand;
/// - with the sentence, it goes ahead.
#[test]
fn a_list_among_the_variables_of_a_body_is_read() {
    let body = |variables: &str| {
        let query = SUBMITS.replace('"', "\\\"");
        format!(
            "gh api graphql --input - <<'EOF'\n{{\"query\": \"{query}\", \"variables\": {variables}}}\nEOF"
        )
    };
    for variables in [
        "{\"each\": [{\"id\": \"PRR_x\", \"how\": \"COMMENT\"}, {\"id\": \"PRR_y\", \"how\": \"APPROVE\"}]}",
        "{\"how\": [[\"APPROVE\"]]}",
    ] {
        let line = body(variables);
        assert_eq!(on_topic(&line), Some(Refusal::ApprovedByHand), "{line}");
    }
    let sentence = body("{\"how\": [\"COMMENT\", \"I would APPROVE\"]}");
    assert_eq!(on_topic(&sentence), None, "{sentence}");
}

/// Each text that the line feeds is read for a query that the call takes
/// from standard input, the first and the last alike.
///
/// Scenario: a line of two commands, each fed a here-document: `gh api
/// graphql` with its query read from standard input, and `cat`. First the
/// call stands first, fed a mutation that arms a merge, and `cat` is fed a
/// read; then `cat` stands first with the read, and the call last with the
/// mutation; then `cat` stands first and is fed the mutation, the call's
/// own text being the read; then both texts are reads.
///
/// Expected behavior:
/// - with the mutation as the first text of the line or as the last, as
///   the call's own text or as the other command's, the call is refused as
///   a merge by hand;
/// - with two reads, it goes ahead.
#[test]
fn each_text_that_the_line_feeds_is_read_for_a_query_from_standard_input() {
    let arms = "mutation { enablePullRequestAutoMerge(input: {pullRequestId: \"PR_x\"}) { clientMutationId } }";
    let reads = "query { viewer { login } }";
    let call = "gh api graphql -F query=@-";
    let first = format!("{call} <<'Q'\n{arms}\nQ\ncat <<'N'\n{reads}\nN");
    let last = format!("cat <<'N'\n{reads}\nN\n{call} <<'Q'\n{arms}\nQ");
    let other = format!("cat <<'N'\n{arms}\nN\n{call} <<'Q'\n{reads}\nQ");
    let none = format!("cat <<'N'\n{reads}\nN\n{call} <<'Q'\n{reads}\nQ");

    for line in [first, last, other] {
        assert_eq!(on_topic(&line), Some(Refusal::MergedByHand), "{line}");
    }
    assert_eq!(on_topic(&none), None, "{none}");
}

/// A mutation that adds or submits a review with the event that dismisses
/// is refused as a dismissal.
///
/// Scenario: the mutation that submits a review with the event `DISMISS`
/// in the query; the one that adds a review with it as a variable's value
/// on the line; a body of JSON that a here-document feeds, with it among
/// the variables; a variable read from standard input, fed the word with
/// a blank before it; and a query that gives the approving event while a
/// variable holds the dismissing one. Then what dismisses nothing: a
/// review that comments, whose text holds the word; a reply on a thread
/// with the word as a variable's value; and a review with a longer word
/// as its variable.
///
/// Expected behavior:
/// - each of the first five is refused as a dismissal by hand;
/// - each of the last three goes ahead.
#[test]
fn a_review_given_the_event_that_dismisses_is_refused_as_a_dismissal() {
    let adds = "mutation($how: PullRequestReviewEvent!) { addPullRequestReview(input: {pullRequestId: \"PR_x\", event: $how}) { clientMutationId } }";
    let body = SUBMITS.replace('"', "\\\"");
    for line in [
        asking(
            "mutation { submitPullRequestReview(input: {pullRequestReviewId: \"PRR_x\", event: DISMISS, body: \"over\"}) { clientMutationId } }",
        ),
        format!("gh api graphql -f how=DISMISS -f query='{adds}'"),
        format!(
            "gh api graphql --input - <<'EOF'\n{{\"query\": \"{body}\", \"variables\": {{\"how\": \"DISMISS\"}}}}\nEOF"
        ),
        format!("gh api graphql -F how=@- -f query='{SUBMITS}' <<< ' DISMISS'"),
        format!(
            "gh api graphql -f how=DISMISS -f query='{}'",
            SUBMITS.replace("$how}", "APPROVE}")
        ),
    ] {
        assert_eq!(on_topic(&line), Some(Refusal::DismissedByHand), "{line}");
    }
    for line in [
        asking("mutation { addPullRequestReview(input: {pullRequestId: \"PR_x\", event: COMMENT, body: \"I would not DISMISS it\"}) { clientMutationId } }"),
        "gh api graphql -f b=DISMISS -f query='mutation($b: String!) { addPullRequestReviewThreadReply(input: {pullRequestReviewThreadId: \"T_x\", body: $b}) { comment { id } } }'".to_owned(),
        format!("gh api graphql -f how=DISMISSED -f query='{adds}'"),
    ] {
        assert_eq!(on_topic(&line), None, "{line}");
    }
}
