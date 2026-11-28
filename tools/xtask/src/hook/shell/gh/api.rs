// SPDX-License-Identifier: MIT OR Apache-2.0
//! `gh api`: a write to a path of GitHub's API that merges a pull request,
//! approves one or dismisses a review, and a query that names a mutation
//! that does.
//!
//! The call is read once. Its options are those of [`TABLE`], and one that
//! the table does not hold makes the call unread. It takes one path, and a
//! second word that is no option makes it unread; [`path`] says how the
//! path is read, and that each parameter of its query part is read as a
//! field of the call is. The call is a write unless every method that it
//! names is `GET`, or it names none and gives no field and no `--input`:
//! the manual of `gh api` says that its method is `GET`, and `POST` once a
//! parameter is added, and a body from `--input` is read here as a write
//! too. `graphql` is judged whatever the method. Of two `--input` the last
//! is the body, as it is for `gh`.
//!
//! A query is read as a GraphQL document, by the grammar ([`bare`]): what
//! stands in its strings and its comments names nothing, and a mutation is
//! named by its whole name, so `addPullRequestReviewThreadReply` is no
//! `addPullRequestReview`. The document is the field `query`; where the
//! call reads its body from standard input, the `query` of each JSON
//! object that the line feeds; and where the field reads standard input,
//! each text that the line feeds. The line's every here-document and
//! here-string is taken for what the call may be fed, wherever on the
//! line it stands, since a group, a subshell or a shell around the call
//! hands it on. A review is an approval where a document gives the word
//! `APPROVE` outside its strings, or a variable's whole value is that
//! word with any blanks around it, and a dismissal where the word is
//! `DISMISS`.
//!
//! Where the call takes a query, a body or a review's event from a file,
//! or reads standard input and the line feeds it nothing that can be
//! read, and the call could then be one of the three acts, it is unread
//! ([`Refusal::UnreadBody`]); so is a call that would read more of what
//! the line feeds than the calls of one line are given
//! ([`Feeds::read`]). A call that cannot be one of them goes ahead with a
//! body from anywhere, and reads nothing of what the line feeds.

use serde_json::Value;

use crate::hook::shell::Refusal;
use crate::hook::shell::feeds::Feeds;
use crate::hook::shell::gh::document::{bare, strings};
use crate::hook::shell::gh::path::{self, Target};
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

/// The mutations that merge a pull request, arm its merge, or add it to a
/// merge queue.
const MERGES: [&str; 3] = [
    "mergePullRequest",
    "enablePullRequestAutoMerge",
    "enqueuePullRequest",
];

/// The mutations that add or submit a review, which approves or dismisses
/// by its event.
const REVIEWS: [&str; 2] = ["addPullRequestReview", "submitPullRequestReview"];

/// The mutation that dismisses a review.
const DISMISSES: &str = "dismissPullRequestReview";

/// The event of a review that approves.
const APPROVE: &str = "APPROVE";

/// The event with which a mutation that adds or submits a review dismisses
/// one.
const DISMISS: &str = "DISMISS";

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
    /// Each field, in order: its key, and where its value comes from. The
    /// parameters of the path's query part stand after the call's own.
    fields: Vec<(&'a str, Source<'a>)>,
    /// Where the body comes from, when `--input` gives one.
    body: Option<Source<'a>>,
    /// What the lines in hand feed on standard input.
    fed: &'a Feeds<'a>,
}

/// Judges `gh api`: the words after `gh`, and what the lines in hand feed
/// on standard input.
pub(super) fn judge(words: &[&str], fed: &Feeds) -> Option<Refusal> {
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
    let asked = path::asked(path);
    let call = call(&read, &asked, fed);
    path::targets(path)
        .into_iter()
        .find_map(|target| match target {
            Target::Merge => call.writes.then_some(Refusal::MergedByHand),
            Target::Dismissals => call.writes.then_some(Refusal::DismissedByHand),
            Target::Reviews => call.writes.then(|| reviewed(&call))?,
            Target::Graphql => queried(&call),
        })
}

/// Returns what the words of a call give its request, with `asked` as the
/// parameters of its path's query part.
fn call<'a>(read: &Read<'a>, asked: &'a [(String, String)], fed: &'a Feeds<'a>) -> Call<'a> {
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
    let parameters = asked.iter();
    fields.extend(parameters.map(|(key, value)| (key.as_str(), Source::Line(value.as_str()))));
    Call {
        writes,
        fields,
        body,
        fed,
    }
}

/// Whether the text is the approving event, with any white space around it.
fn approving(event: &str) -> bool {
    event.trim().eq_ignore_ascii_case(APPROVE)
}

/// Judges a write to the reviews of a pull request by its event: an
/// approval where a field `event`, a text that such a field reads from
/// standard input, or a JSON object that the call reads as its body says
/// `APPROVE`; unread where the event comes from a file, from standard
/// input where the line feeds nothing that holds one, or from more than
/// the calls of a line are given to read. Every field `event` is read,
/// since the guard cannot tell which of them the far side takes.
fn reviewed(call: &Call) -> Option<Refusal> {
    let fields = call.fields.iter().filter(|(key, _)| *key == "event");
    let events: Vec<Source> = fields.map(|(_, source)| *source).collect();
    let on_line = |source: &Source| matches!(source, Source::Line(event) if approving(event));
    if events.iter().any(on_line) {
        return Some(Refusal::ApprovedByHand);
    }
    let field = events.contains(&Source::Fed);
    let body = call.body == Some(Source::Fed);
    let mut unread = events.contains(&Source::File) || call.body == Some(Source::File);
    if field || body {
        let Some(fed) = call.fed.read() else {
            return Some(Refusal::UnreadBody);
        };
        let bodies: Vec<Value> = objects(&fed).collect();
        let event = |body: &Value| body.get("event").and_then(Value::as_str).map(approving);
        let by_field = field && fed.iter().any(|text| approving(text));
        let by_body = body && bodies.iter().any(|body| event(body) == Some(true));
        if by_field || by_body {
            return Some(Refusal::ApprovedByHand);
        }
        unread |= (field && fed.is_empty()) || (body && bodies.is_empty());
    }
    unread.then_some(Refusal::UnreadBody)
}

/// Returns each text of `fed` that is a JSON object.
fn objects<'a>(fed: &'a [&'a str]) -> impl Iterator<Item = Value> + 'a {
    fed.iter()
        .filter_map(|text| serde_json::from_str::<Value>(text).ok())
        .filter(Value::is_object)
}

/// Holds what a call of `graphql` gives: its documents, bare, and the
/// values of its variables, with what of each the line does not hold.
#[derive(Default)]
struct Asked {
    /// Each document, its strings and comments taken out.
    documents: Vec<String>,
    /// Each value of a variable.
    values: Vec<String>,
    /// Whether a document comes from where the guard does not read it.
    unread: bool,
    /// Whether a variable's value does.
    unread_value: bool,
}

impl Asked {
    /// Whether a document names `name` as a whole word.
    fn names(&self, name: &str) -> bool {
        self.documents.iter().any(|document| holds(document, name))
    }

    /// Whether a review is given the event `event`: a document holds the
    /// word, or it is a variable's whole value with any blanks around it.
    fn gives(&self, event: &str) -> bool {
        self.names(event) || self.values.iter().any(|value| value.trim() == event)
    }

    /// Whether a document names a mutation that adds or submits a review.
    fn reviews(&self) -> bool {
        REVIEWS.iter().any(|name| self.names(name))
    }

    /// Takes each text of `fed` as a document, where a field `query` reads
    /// standard input.
    fn documents_from(&mut self, fed: &[&str]) {
        self.unread |= fed.is_empty();
        self.documents.extend(fed.iter().map(|text| bare(text)));
    }

    /// Takes each text of `fed` as a variable's value, where a field that
    /// is no `query` reads standard input.
    fn values_from(&mut self, fed: &[&str]) {
        self.unread_value |= fed.is_empty();
        self.values
            .extend(fed.iter().map(|text| (*text).to_owned()));
    }

    /// Takes the `query` and the variables of each text of `fed` that is a
    /// JSON object, where the call reads its body from standard input.
    fn bodies_from(&mut self, fed: &[&str]) {
        let before = self.documents.len();
        for body in objects(fed) {
            if let Some(query) = body.get("query").and_then(Value::as_str) {
                self.documents.push(bare(query));
                let variables = body.get("variables").unwrap_or(&Value::Null);
                strings(variables, &mut self.values);
            }
        }
        self.unread |= self.documents.len() == before;
    }

    /// Returns the refusal that the call earns by what it gives: an act
    /// that a document names first; then, where a document adds or submits
    /// a review, the event that dismisses before the one that approves;
    /// and unread where a document, or for a review a variable, comes from
    /// where the guard does not read it.
    fn judged(&self) -> Option<Refusal> {
        if MERGES.iter().any(|name| self.names(name)) {
            return Some(Refusal::MergedByHand);
        }
        if self.names(DISMISSES) {
            return Some(Refusal::DismissedByHand);
        }
        let mut unread = self.unread;
        if self.reviews() {
            if self.gives(DISMISS) {
                return Some(Refusal::DismissedByHand);
            }
            if self.gives(APPROVE) {
                return Some(Refusal::ApprovedByHand);
            }
            unread |= self.unread_value;
        }
        unread.then_some(Refusal::UnreadBody)
    }
}

/// Judges a call of `graphql` by the documents that the line holds for it,
/// and by its variables where a document adds or submits a review. What
/// the line feeds is read once for the call, and only where the call reads
/// a document from standard input, or a variable while a document that the
/// line holds adds or submits a review.
fn queried(call: &Call) -> Option<Refusal> {
    let mut asked = Asked::default();
    let (mut fed_query, mut fed_value) = (false, false);
    for (key, source) in &call.fields {
        match (*key == "query", source) {
            (true, Source::Line(text)) => asked.documents.push(bare(text)),
            (false, Source::Line(text)) => asked.values.push((*text).to_owned()),
            (true, Source::Fed) => fed_query = true,
            (false, Source::Fed) => fed_value = true,
            (true, Source::File) => asked.unread = true,
            (false, Source::File) => asked.unread_value = true,
        }
    }
    let body = call.body == Some(Source::Fed);
    asked.unread |= call.body == Some(Source::File);
    if fed_query || body || (fed_value && asked.reviews()) {
        let Some(fed) = call.fed.read() else {
            asked.unread = true;
            return asked.judged();
        };
        if fed_query {
            asked.documents_from(&fed);
        }
        if fed_value {
            asked.values_from(&fed);
        }
        if body {
            asked.bodies_from(&fed);
        }
    }
    asked.judged()
}
