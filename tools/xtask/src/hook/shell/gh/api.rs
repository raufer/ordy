// SPDX-License-Identifier: MIT OR Apache-2.0
//! `gh api`: a write to a path of GitHub's API that merges a pull request,
//! approves one or dismisses a review, and a query that names a mutation
//! that does.
//!
//! The call is read once. Its options are those of [`TABLE`], and one that
//! the table does not hold makes the call unread. It takes one path, and a
//! second word that is no option makes it unread. What follows `?` or `#`
//! is no part of a path; an escape of a character, `%6D`, is read as the
//! character, capitals as small letters, `..` as a step back, and a part
//! that holds one of [`PLACEHOLDERS`], which `gh` fills, as any part
//! ([`targets`]). The call is a write unless every method that it names is
//! `GET`, or it names none and gives no field and no `--input`: the manual
//! of `gh api` says that its method is `GET`, and `POST` once a parameter
//! is added, and a body from `--input` is read here as a write too.
//!
//! A query is read as a GraphQL document: what stands in its strings and
//! its comments names nothing ([`bare`]), and a mutation is named by its
//! whole name, so `addPullRequestReviewThreadReply` is no
//! `addPullRequestReview`. The document is the field `query`; where the
//! call reads its body from standard input, the `query` of each JSON
//! object that the line feeds; and where the field reads standard input,
//! each text that the line feeds. The line's every here-document and
//! here-string is taken for what the call may be fed, wherever on the
//! line it stands, since a group, a subshell or a shell around the call
//! hands it on. A review is an approval where a document gives the word
//! `APPROVE` outside its strings, or a variable's whole value is that
//! word.
//!
//! Where the call takes a query, a body or a review's event from a file,
//! or reads standard input and the line feeds it nothing that can be
//! read, and the call could then be one of the three acts, it is unread
//! ([`Refusal::UnreadBody`]). A call that cannot be one of them goes ahead
//! with a body from anywhere.

use serde_json::Value;

use crate::hook::shell::Refusal;
use crate::hook::shell::gh::{Options, Read, read};
use crate::stages::guides::words::names::holds;

/// The options of `gh api`.
const TABLE: Options = Options {
    flags: &[
        "-i",
        "--include",
        "--paginate",
        "--silent",
        "--slurp",
        "--verbose",
        "--help",
        "-h",
    ],
    valued: &[
        "--cache",
        "-F",
        "--field",
        "-H",
        "--header",
        "--hostname",
        "--input",
        "-q",
        "--jq",
        "-X",
        "--method",
        "-p",
        "--preview",
        "-f",
        "--raw-field",
        "-t",
        "--template",
    ],
};

/// The options that give the request a field whose value is sent as it is
/// written.
const RAW: [&str; 2] = ["-f", "--raw-field"];

/// The options that give the request a field whose value `gh` may read
/// from a file: `@` and a file's name, or `@-` for standard input.
const TYPED: [&str; 2] = ["-F", "--field"];

/// The options that name the request's method.
const METHODS: [&str; 2] = ["-X", "--method"];

/// The option that gives the request a body from a file.
const BODY: &str = "--input";

/// The file's name that stands for standard input.
const STANDARD_INPUT: &str = "-";

/// What `gh` fills in a path from the repository of the folder at hand.
const PLACEHOLDERS: [&str; 3] = ["{owner}", "{repo}", "{branch}"];

/// The mutations that merge a pull request, arm its merge, or add it to a
/// merge queue.
const MERGES: [&str; 3] = [
    "mergePullRequest",
    "enablePullRequestAutoMerge",
    "enqueuePullRequest",
];

/// The mutations that add or submit a review, which approves by its event.
const REVIEWS: [&str; 2] = ["addPullRequestReview", "submitPullRequestReview"];

/// The mutation that dismisses a review.
const DISMISSES: &str = "dismissPullRequestReview";

/// The event of a review that approves.
const APPROVE: &str = "APPROVE";

/// Names what a path of the API leads to, where the guard judges it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    /// The merge of a pull request, at once or in the background.
    Merge,
    /// The dismissals of one review.
    Dismissals,
    /// The reviews of a pull request, or the events of one review.
    Reviews,
    /// `graphql`: queries and mutations.
    Graphql,
}

/// Names where a value of the call comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source<'a> {
    /// The line itself: the text is the value.
    Line(&'a str),
    /// Standard input: what the line feeds.
    Fed,
    /// A file, which the guard does not read.
    File,
}

/// Holds what one call of `gh api` gives its request.
struct Call<'a> {
    /// Whether the request is a write.
    writes: bool,
    /// Each field, in order: its key, and where its value comes from.
    fields: Vec<(&'a str, Source<'a>)>,
    /// Where the body comes from, when `--input` gives one.
    body: Option<Source<'a>>,
    /// Every text that the line feeds on standard input.
    fed: &'a [&'a str],
}

/// Judges `gh api`: the words after `gh`, and every text that the line
/// feeds on standard input.
pub(super) fn judge(words: &[&str], fed: &[&str]) -> Option<Refusal> {
    let read = read(words, &TABLE);
    if read.unplaced {
        return Some(Refusal::UnreadOption);
    }
    let own = read.rest.iter().position(|word| *word == "api");
    let paths = read.rest.iter().enumerate();
    let paths: Vec<&str> = paths
        .filter(|(at, _)| Some(*at) != own)
        .map(|(_, word)| *word)
        .collect();
    let [path] = paths.as_slice() else {
        return (paths.len() > 1).then_some(Refusal::UnreadWord);
    };
    let call = call(&read, fed);
    targets(path).into_iter().find_map(|target| match target {
        Target::Merge => call.writes.then_some(Refusal::MergedByHand),
        Target::Dismissals => call.writes.then_some(Refusal::DismissedByHand),
        Target::Reviews => call.writes.then(|| reviewed(&call))?,
        Target::Graphql => queried(&call),
    })
}

/// Returns what the words of a call give its request.
fn call<'a>(read: &Read<'a>, fed: &'a [&'a str]) -> Call<'a> {
    let source = |value: &'a str, typed: bool| match value.strip_prefix('@') {
        Some(STANDARD_INPUT) if typed => Source::Fed,
        Some(_) if typed => Source::File,
        Some(_) | None => Source::Line(value),
    };
    let mut fields = Vec::new();
    for (name, value) in &read.options {
        let typed = TYPED.contains(&name.as_str());
        if let Some(value) = value.filter(|_| typed || RAW.contains(&name.as_str())) {
            let (key, value) = value.split_once('=').unwrap_or((value, ""));
            fields.push((key, source(value, typed)));
        }
    }
    let body = read.values(&[BODY]).last().map(|file| match *file {
        STANDARD_INPUT => Source::Fed,
        _ => Source::File,
    });
    let methods = read.values(&METHODS);
    let writes = if methods.is_empty() {
        !fields.is_empty() || body.is_some()
    } else {
        methods
            .iter()
            .any(|method| !method.eq_ignore_ascii_case("GET"))
    };
    Call {
        writes,
        fields,
        body,
        fed,
    }
}

/// Returns what the path `word` may lead to, by its last parts. A part `.`
/// is passed over and a part `..` takes the part before it away; the last
/// part is read up to its first `.`, since the guard cannot tell how the
/// far side reads either; and a part that holds a placeholder may be any
/// part. `graphql` is the whole path, or the last part of an address.
fn targets(word: &str) -> Vec<Target> {
    let path = word.split(['?', '#']).next().unwrap_or(word);
    let plain = unescaped(path).to_ascii_lowercase();
    let mut parts: Vec<&str> = Vec::new();
    for part in plain.split('/') {
        match part {
            "" | "." => {}
            ".." => drop(parts.pop()),
            part => parts.push(part),
        }
    }
    if let Some(last) = parts.last_mut() {
        *last = last.split('.').next().unwrap_or(last);
    }
    let from_end = |back: usize| parts.len().checked_sub(back).and_then(|at| parts.get(at));
    let is = |back: usize, wanted: &str| {
        from_end(back).is_some_and(|part| {
            *part == wanted || PLACEHOLDERS.iter().any(|filled| part.contains(filled))
        })
    };
    let review = is(5, "pulls") && is(3, "reviews");
    let address = parts.first().is_some_and(|scheme| scheme.ends_with(':'));
    let mut found = Vec::new();
    if is(3, "pulls") && (is(1, "merge") || is(1, "merge-async")) {
        found.push(Target::Merge);
    }
    if review && is(1, "dismissals") {
        found.push(Target::Dismissals);
    }
    if (is(3, "pulls") && is(1, "reviews")) || (review && is(1, "events")) {
        found.push(Target::Reviews);
    }
    if parts.last() == Some(&"graphql") && (parts.len() == 1 || address) {
        found.push(Target::Graphql);
    }
    found
}

/// Returns `path` with each escape, `%` and two hexadecimal digits, read as
/// the character of that number.
fn unescaped(path: &str) -> String {
    let mut plain = String::new();
    let mut rest = path;
    while let Some((before, after)) = rest.split_once('%') {
        plain.push_str(before);
        let escaped = after
            .get(..2)
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        if let Some(byte) = escaped {
            plain.push(char::from(byte));
            rest = after.get(2..).unwrap_or_default();
        } else {
            plain.push('%');
            rest = after;
        }
    }
    plain.push_str(rest);
    plain
}

/// Whether the text is the approving event, with any white space around it.
fn approving(event: &str) -> bool {
    event.trim().eq_ignore_ascii_case(APPROVE)
}

/// Judges a write to the reviews of a pull request by its event: an
/// approval where the field `event`, the one text that it reads from
/// standard input, or the JSON object that the call reads as its body says
/// `APPROVE`; unread where the event comes from a file, or from standard
/// input and the line feeds nothing that holds one.
fn reviewed(call: &Call) -> Option<Refusal> {
    let mut unread = false;
    let events = call.fields.iter().filter(|(key, _)| *key == "event");
    for (_, source) in events {
        match source {
            Source::Line(event) if approving(event) => return Some(Refusal::ApprovedByHand),
            Source::Fed if call.fed.iter().any(|text| approving(text)) => {
                return Some(Refusal::ApprovedByHand);
            }
            Source::Fed => unread |= call.fed.is_empty(),
            Source::File => unread = true,
            Source::Line(_) => {}
        }
    }
    match call.body {
        Some(Source::Fed) => {
            let bodies: Vec<Value> = objects(call.fed).collect();
            let event = |body: &Value| body.get("event").and_then(Value::as_str).map(approving);
            if bodies.iter().any(|body| event(body) == Some(true)) {
                return Some(Refusal::ApprovedByHand);
            }
            unread |= bodies.is_empty();
        }
        Some(Source::File) => unread = true,
        Some(Source::Line(_)) | None => {}
    }
    unread.then_some(Refusal::UnreadBody)
}

/// Returns each text of `fed` that is a JSON object.
fn objects<'a>(fed: &'a [&'a str]) -> impl Iterator<Item = Value> + 'a {
    fed.iter()
        .filter_map(|text| serde_json::from_str::<Value>(text).ok())
        .filter(Value::is_object)
}

/// Judges a call of `graphql` by the documents that the line holds for it,
/// and by its variables where a document adds or submits a review.
fn queried(call: &Call) -> Option<Refusal> {
    let mut documents: Vec<String> = Vec::new();
    let mut values: Vec<String> = Vec::new();
    let (mut unread, mut unread_value) = (false, false);
    for (key, source) in &call.fields {
        let texts: Vec<&str> = match source {
            Source::Line(text) => vec![text],
            Source::Fed => call.fed.to_vec(),
            Source::File => Vec::new(),
        };
        if *key == "query" {
            unread |= texts.is_empty();
            documents.extend(texts.into_iter().map(bare));
        } else {
            unread_value |= texts.is_empty();
            values.extend(texts.into_iter().map(str::to_owned));
        }
    }
    match call.body {
        Some(Source::Fed) => {
            let before = documents.len();
            for body in objects(call.fed) {
                if let Some(query) = body.get("query").and_then(Value::as_str) {
                    documents.push(bare(query));
                    strings(body.get("variables").unwrap_or(&Value::Null), &mut values);
                }
            }
            unread |= documents.len() == before;
        }
        Some(Source::File) => unread = true,
        Some(Source::Line(_)) | None => {}
    }
    let names = |name: &str| documents.iter().any(|document| holds(document, name));
    if MERGES.iter().any(|name| names(name)) {
        return Some(Refusal::MergedByHand);
    }
    if names(DISMISSES) {
        return Some(Refusal::DismissedByHand);
    }
    if REVIEWS.iter().any(|name| names(name)) {
        if names(APPROVE) || values.iter().any(|value| value.trim() == APPROVE) {
            return Some(Refusal::ApprovedByHand);
        }
        unread |= unread_value;
    }
    unread.then_some(Refusal::UnreadBody)
}

/// Returns a GraphQL document with a blank in the place of each of its
/// strings and comments: a comment runs from `#` to the line's end, a
/// string between two `"` on one line, and a block string between two
/// `"""`; a backslash in a string takes the character after it.
fn bare(document: &str) -> String {
    let characters: Vec<char> = document.chars().collect();
    let block = |at: usize| {
        let three = characters.get(at..at + 3);
        three.is_some_and(|three| three.iter().all(|quote| *quote == '"'))
    };
    let mut bare = String::new();
    let mut at = 0;
    while let Some(character) = characters.get(at).copied() {
        match character {
            '#' => {
                while characters.get(at).is_some_and(|inside| *inside != '\n') {
                    at += 1;
                }
                bare.push(' ');
            }
            '"' if block(at) => {
                at += 3;
                while at < characters.len() && !block(at) {
                    at += if characters.get(at) == Some(&'\\') {
                        2
                    } else {
                        1
                    };
                }
                at += 3;
                bare.push(' ');
            }
            '"' => {
                at += 1;
                while let Some(inside) = characters.get(at).copied() {
                    if inside == '"' || inside == '\n' {
                        break;
                    }
                    at += if inside == '\\' { 2 } else { 1 };
                }
                at += 1;
                bare.push(' ');
            }
            other => {
                bare.push(other);
                at += 1;
            }
        }
    }
    bare
}

/// Adds every string that the JSON value holds to `found`, its keys left
/// out.
fn strings(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::String(text) => found.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| strings(item, found)),
        Value::Object(members) => members.values().for_each(|member| strings(member, found)),
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}
