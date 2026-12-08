// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graph as grimp 3.20 holds it: a file for each module of grimp's table, a namespace package's among them, and the graph's import statements read onto those modules, as grimp reads each name that a statement names, each import certain, as grimp knows no other (3.5 to 3.7 of `docs/spec/compat.md`).

use std::num::NonZeroU32;

use graph::{Builder, Certainty, Graph, IMPORT_STATEMENT, Kind, Loads, Role, Snapshot};

use super::Table;
use super::resolve::{Reader, Target};

/// Returns the path that the module `name` is given in the graph of
/// `table`: a package's `__init__.py` where a module stands below it, and
/// its own file otherwise.
fn path<R: Role>(table: &Table<R>, name: &str) -> String {
    let folder = name.replace('.', "/");
    if table.parent(name) {
        format!("{folder}/__init__.py")
    } else {
        format!("{folder}.py")
    }
}

/// What the statements of one file give: its module, its path and the
/// table that gives the path of what it imports.
struct From<'table, R: Role> {
    /// grimp's modules.
    table: &'table Table<R>,
    /// The file's module.
    name: &'table str,
    /// The path of its module.
    path: String,
}

impl<R: Role> From<'_, R> {
    /// Gives `builder` the import of `target`, from the module, loading
    /// so, at `line`; none to the module itself. The import is certain
    /// where the graph's edge is possible: grimp takes a name that a
    /// statement names as imported, whatever the package above it binds.
    fn put(
        &self,
        builder: &mut Builder,
        target: Target,
        (loads, line): (Loads, Option<NonZeroU32>),
    ) {
        match target {
            Target::Module(name) if name != self.name => {
                let to = path(self.table, &name);
                let certain = Certainty::Certain;
                builder.edge(&self.path, &to, certain, loads, IMPORT_STATEMENT, line);
            }
            Target::External(package) => builder.external(&self.path, &package, loads, line),
            Target::Module(_) | Target::Nothing => {}
        }
    }
}

/// Returns the graph of grimp's modules that `reader` reads names on, read
/// from `graph`: each import statement of a file that grimp
/// reads, into a file, into an external package or written as a missing
/// import, read onto grimp's modules by the name that it reached, an edge
/// into a file as a name taken from its module, each edge certain; with
/// external packages where the reader reads them.
///
/// # Errors
///
/// Why the graph does not build, which a table read from a graph never
/// gives.
pub(crate) fn built<R: Role>(
    graph: &Graph<'_, R>,
    reader: &Reader<'_, R>,
) -> Result<Snapshot, String> {
    let table = reader.table;
    let mut builder = Builder::default();
    for (name, files) in &table.modules {
        let at = path(table, name);
        let kind = files
            .first()
            .and_then(|file| graph.kind(*file))
            .unwrap_or(Kind::Source);
        builder.file(&at, kind);
        builder.module(&at, name);
    }
    for root in reader.roots {
        let mut above = root.as_str();
        while let Some((up, _)) = above.rsplit_once('.') {
            if !table.holds(up) {
                builder.package(up);
            }
            above = up;
        }
    }
    let statement = graph.mechanism(IMPORT_STATEMENT);
    for (file, name) in &table.names {
        let from = From {
            table,
            name,
            path: path(table, name),
        };
        for edge in graph.edges_from(*file) {
            let Some(to) = graph
                .module(edge.to)
                .filter(|_| Some(edge.mechanism) == statement)
            else {
                continue;
            };
            let target = reader.taken_from(to);
            from.put(&mut builder, target, (edge.loads, graph.line(edge)));
        }
        for entering in graph.externals_from(*file) {
            let Some(package) = graph.external_name(entering.package) else {
                continue;
            };
            let line = graph.external_line(entering);
            let target = reader.resolved(package);
            from.put(&mut builder, target, (entering.loads, line));
        }
        for missing in graph.missing_from(*file) {
            let line = graph.missing_line(missing);
            let target = reader.resolved(missing.name);
            from.put(&mut builder, target, (missing.loads, line));
        }
    }
    builder
        .freeze()
        .map_err(|refused| format!("grimp's modules make no graph: {refused:?}"))
}
