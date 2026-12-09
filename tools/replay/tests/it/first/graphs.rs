// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graphs of a first layer, each by its name: its files, its test files, held to what its paths give where it says so, its certain and its possible edges, each with its hop word and its mechanism, the edges read from its statements where it is given as written, and its units.

use std::collections::{BTreeMap, BTreeSet};

use model::graph::IMPORT_STATEMENT;
use model::written::kind;
use model::{Certainty, Edge, Graph, Kind, Loads, Unit};

use super::fields::{At, Fields, Value, list, table, texts, word};
use super::written::written;

/// The graphs of a first layer, by their names.
pub(crate) type Graphs = BTreeMap<String, Graph>;

/// The files and the units that some graph of a first layer holds, by which
/// a path or a unit of a selector is held to name something.
#[derive(Clone, Debug, Default)]
pub(crate) struct Known {
    /// Every file of every graph.
    pub(crate) files: BTreeSet<String>,
    /// The name of every unit of every graph.
    pub(crate) units: BTreeSet<String>,
}

/// Returns the files and the units that some graph of `graphs` holds.
pub(crate) fn known(graphs: &Graphs) -> Known {
    let mut known = Known::default();
    for graph in graphs.values() {
        known.files.extend(graph.files().iter().cloned());
        known
            .units
            .extend(graph.units().iter().map(|unit| unit.name.clone()));
    }
    known
}

/// Returns the graphs of the table `value`, each of its keys a graph's name.
pub(crate) fn graphs(at: At<'_>, value: &Value<'_>) -> Result<Graphs, String> {
    let mut graphs = Graphs::new();
    for (name, given) in table(at, value)? {
        graphs.insert(name.get_ref().to_string(), graph(at, given)?);
    }
    Ok(graphs)
}

/// Returns the test files that the graph of `files` states, the list at
/// `tests`, or none where it gives none; or a fault where it says `kinds =
/// "read"` and its paths give other test files than it states (1.21 of the
/// graph page).
fn test_files(
    at: At<'_>,
    fields: &mut Fields<'_, '_>,
    files: &[String],
) -> Result<Vec<String>, String> {
    let stated = fields
        .optional("tests")
        .map(|given| texts(at, given))
        .transpose()?
        .unwrap_or_default();
    let Some(kinds) = fields.optional("kinds") else {
        return Ok(stated);
    };
    word(at, kinds, &["read"])?;
    let read: BTreeSet<&String> = files
        .iter()
        .filter(|file| kind(file) == Kind::Test)
        .collect();
    let listed: BTreeSet<&String> = stated.iter().collect();
    if read != listed {
        return Err(at.fault(
            kinds.span().start,
            &format!("The paths give the test files {read:?}, and the graph states {listed:?}."),
        ));
    }
    Ok(stated)
}

/// Returns the graph of the table `value`: `files`, `tests`, the files of
/// them that are test files, every other a source file, the lists of edges
/// `certain` and `possible`, and `units`, each of its keys a unit's name; or
/// a fault where they make no graph. An edge is two paths, then its hop
/// word (`at import`, `later` or `for types only`), then its mechanism's
/// label; one given no hop word loads at import, and one given no label is
/// known by an import statement. A graph given as its codebase is written
/// gives `roots` and `written` too, as `written.rs` reads them, and its
/// edges are those read from its statements beside any that it lists, with
/// the missing imports that they write and the files' module names. A
/// graph that says `kinds = "read"` states the test files that its paths
/// give, and no other.
fn graph(at: At<'_>, value: &Value<'_>) -> Result<Graph, String> {
    let mut fields = Fields::new(at, table(at, value)?, value.span().start);
    let listed = fields.required("files")?;
    let files = texts(at, listed)?;
    let mut edges = Vec::new();
    for (key, certainty) in [
        ("certain", Certainty::Certain),
        ("possible", Certainty::Possible),
    ] {
        let Some(given) = fields.optional(key) else {
            continue;
        };
        for pair in list(at, given)? {
            let ends = texts(at, pair)?;
            let (from, to, when, mechanism) = match ends.as_slice() {
                [from, to] => (from, to, "at import", IMPORT_STATEMENT),
                [from, to, when] => (from, to, when.as_str(), IMPORT_STATEMENT),
                [from, to, when, mechanism] => (from, to, when.as_str(), mechanism.as_str()),
                _ => {
                    return Err(at.fault(
                        pair.span().start,
                        "An edge is a list of two paths, the file that loads and the file that it loads, then its hop word and its mechanism if given.",
                    ));
                }
            };
            let when = match when {
                "at import" => Loads::AtImport,
                "later" => Loads::Later,
                "for types only" => Loads::ForTypes,
                other => {
                    return Err(at.fault(
                        pair.span().start,
                        &format!("`{other}` is none of `at import`, `later`, `for types only`."),
                    ));
                }
            };
            edges.push(Edge::known(from, to, certainty, when, mechanism));
        }
    }
    let (read, missing, named) = written(at, &mut fields, &files)?;
    edges.extend(read);
    let mut units = Vec::new();
    if let Some(given) = fields.optional("units") {
        for (name, held) in table(at, given)? {
            units.push(Unit {
                name: name.get_ref().to_string(),
                files: texts(at, held)?,
            });
        }
    }
    let tests = test_files(at, &mut fields, &files)?;
    fields.done()?;
    Graph::new(files, edges, units)
        .and_then(|graph| graph.with_tests(tests))
        .and_then(|graph| graph.with_missing(missing, named))
        .map_err(|malformed| {
            at.fault(
                listed.span().start,
                &format!("The files, test files, edges and units make no graph: {malformed:?}."),
            )
        })
}
