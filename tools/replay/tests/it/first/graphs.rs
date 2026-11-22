// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graphs of a first layer, each by its name: its files, its certain and its possible edges, each with its when and its mechanism, and its units.

use std::collections::{BTreeMap, BTreeSet};

use model::{Certainty, Edge, Graph, Unit, When};

use super::fields::{At, Fields, Value, list, table, texts};

/// The label of an edge's mechanism where the layer gives none: an import
/// statement.
const IMPORT_STATEMENT: &str = "import statement";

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

/// Returns the graph of the table `value`: `files`, the lists of edges
/// `certain` and `possible`, and `units`, each of its keys a unit's name; or
/// a fault where they make no graph. An edge is two paths, then its when as
/// its hop word (`at import`, `later` or `for types only`), then its
/// mechanism's label; one given no when loads at import, and one given no
/// label is known by an import statement.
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
                        "An edge is a list of two paths, the file that loads and the file that it loads, then its when and its mechanism if given.",
                    ));
                }
            };
            let when = match when {
                "at import" => When::AtImport,
                "later" => When::Later,
                "for types only" => When::ForTypes,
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
    let mut units = Vec::new();
    if let Some(given) = fields.optional("units") {
        for (name, held) in table(at, given)? {
            units.push(Unit {
                name: name.get_ref().to_string(),
                files: texts(at, held)?,
            });
        }
    }
    fields.done()?;
    Graph::new(files, edges, units).map_err(|malformed| {
        at.fault(
            listed.span().start,
            &format!("The files, edges and units make no graph: {malformed:?}."),
        )
    })
}
