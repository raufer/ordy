// SPDX-License-Identifier: MIT OR Apache-2.0
//! `gh api`: a write to a path of GitHub's API that merges a pull request,
//! approves one or dismisses a review, and a query that names a mutation
//! that does.
//!
//! A path is read from every word that is no option and no value of a
//! field or of the method ([`FIELDS`], [`METHODS`]), so a value of any
//! other option is read as a path too; that refuses nothing unless the
//! value is itself such a path. What follows `?` or `#` is no part of a
//! path; an escape of a character, `%6D`, is read as the character,
//! capitals as small letters, and `..` as a step back ([`target`]). The
//! call is a write unless every method that it names is `GET`, or it names
//! none and gives no field and no `--input`: the help of `gh api` says that
//! its method is `GET`, and `POST` once a parameter is added, and a body
//! from `--input` is read here as a write too.
//!
//! A query is read where the line holds its text: in a field named `query`,
//! and in what the command is fed by a here-document or a here-string,
//! whose strings are read too where it is JSON. A mutation is named by its
//! whole name, so `addPullRequestReviewThreadReply` is no
//! `addPullRequestReview`. A review is an approval where a query holds the
//! word `APPROVE`, or a field's whole value is that word: a review whose
//! own text holds the word in capitals is refused with it.
//!
//! Not read: a query, a value or a body that `gh` takes from a file or
//! from another command's output (`-F query=@<file>`, `--input <file>`, a
//! pipe), and a path that the shell builds as it runs.

use serde_json::Value;

use crate::hook::shell::Refusal;
use crate::hook::shell::gh::read;

/// The options that give the request a field.
const FIELDS: [&str; 4] = ["-f", "--raw-field", "-F", "--field"];

/// The options that name the request's method.
const METHODS: [&str; 2] = ["-X", "--method"];

/// The option that gives the request a body from a file.
const BODY: &str = "--input";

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
    /// `graphql`: queries and mutations.
    Graphql,
    /// The merge of a pull request, at once or in the background.
    Merge,
    /// The reviews of a pull request, or the events of one review.
    Reviews,
    /// The dismissals of one review.
    Dismissals,
}

/// Judges `gh api`: the words after `gh`, and what the command is fed.
pub(super) fn judge(words: &[&str], fed: &[String]) -> Option<Refusal> {
    let valued: Vec<&str> = FIELDS.iter().chain(&METHODS).copied().collect();
    let read = read(words, &valued);
    let fields = read.values(&FIELDS);
    let methods = read.values(&METHODS);
    let writes = if methods.is_empty() {
        !fields.is_empty() || read.holds(&[BODY])
    } else {
        methods
            .iter()
            .any(|method| !method.eq_ignore_ascii_case("GET"))
    };
    read.rest.iter().find_map(|word| match target(word)? {
        Target::Graphql => mutates(&fields, fed),
        Target::Merge => writes.then_some(Refusal::MergedByHand),
        Target::Dismissals => writes.then_some(Refusal::DismissedByHand),
        Target::Reviews => (writes && approves(&fields, fed)).then_some(Refusal::ApprovedByHand),
    })
}

/// Returns what the path `word` leads to, by its last parts, or `None` for
/// a path that the guard does not judge. A part `.` is passed over and a
/// part `..` takes the part before it away, and the last part is read up
/// to its first `.`, since the guard cannot tell how the far side reads
/// either.
fn target(word: &str) -> Option<Target> {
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
    match parts.as_slice() {
        [.., "graphql"] => Some(Target::Graphql),
        [.., "pulls", _, "merge" | "merge-async"] => Some(Target::Merge),
        [.., "pulls", _, "reviews", _, "dismissals"] => Some(Target::Dismissals),
        [.., "pulls", _, "reviews"] | [.., "pulls", _, "reviews", _, "events"] => {
            Some(Target::Reviews)
        }
        _ => None,
    }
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

/// Returns the refusal that a call of `graphql` earns by the queries that
/// the line holds: in a field named `query`, and in what the command is
/// fed.
fn mutates(fields: &[&str], fed: &[String]) -> Option<Refusal> {
    let mut texts: Vec<String> = fields
        .iter()
        .filter_map(|field| field.strip_prefix("query="))
        .map(str::to_owned)
        .collect();
    for text in fed {
        texts.push(text.clone());
        if let Ok(body) = serde_json::from_str::<Value>(text) {
            strings(&body, &mut texts);
        }
    }
    let names = |name: &str| texts.iter().any(|text| holds(text, name));
    if MERGES.iter().any(|name| names(name)) {
        return Some(Refusal::MergedByHand);
    }
    if names(DISMISSES) {
        return Some(Refusal::DismissedByHand);
    }
    let approving = names(APPROVE)
        || fields.iter().any(|field| {
            field
                .split_once('=')
                .is_some_and(|(_, value)| value == APPROVE)
        });
    (approving && REVIEWS.iter().any(|name| names(name))).then_some(Refusal::ApprovedByHand)
}

/// Whether a write to the reviews of a pull request approves: a field
/// `event` is `APPROVE`, in any case of letters, or what the command is fed
/// is that word alone, or JSON that says so at its top.
fn approves(fields: &[&str], fed: &[String]) -> bool {
    let approving = |event: &str| event.eq_ignore_ascii_case(APPROVE);
    fields.iter().any(|field| {
        field
            .split_once('=')
            .is_some_and(|(key, value)| key == "event" && approving(value))
    }) || fed.iter().any(|text| {
        approving(text.trim())
            || serde_json::from_str::<Value>(text).is_ok_and(|body| {
                body.get("event")
                    .and_then(Value::as_str)
                    .is_some_and(approving)
            })
    })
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

/// Whether `text` holds `name` as a whole name: no letter, digit or `_`
/// stands directly before it or after it.
fn holds(text: &str, name: &str) -> bool {
    let of_a_name = |character: char| character.is_ascii_alphanumeric() || character == '_';
    text.match_indices(name).any(|(at, _)| {
        let before = text.get(..at).and_then(|head| head.chars().next_back());
        let after = text
            .get(at + name.len()..)
            .and_then(|tail| tail.chars().next());
        !before.is_some_and(of_a_name) && !after.is_some_and(of_a_name)
    })
}
