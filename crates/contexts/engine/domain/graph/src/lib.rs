// SPDX-License-Identifier: MIT OR Apache-2.0
//! How code loads: files, module names and the edges between them, how a name resolves, the frozen graph and its layout, two graphs aligned, and the sets and chains asked of a graph.
//!
//! A [`Builder`] takes a graph's content in any order: each file with its
//! path and its [`Kind`]; each edge from a file to a file with its manner,
//! which is its [`Certainty`], when its target [`Loads`] and the label of
//! its mechanism; each unit with its files; and the module name of a file.
//! [`Builder::freeze`] gives a [`Snapshot`]: one run of bytes, the same for
//! the same content whatever order it was given in, or a [`BuildError`]
//! for what makes no graph.
//!
//! A [`Graph`] reads a snapshot's bytes in place and never changes them:
//! [`Graph::of`] reads what a freeze gave, and [`Graph::open`] any bytes,
//! those of a file mapped into memory among them, after it has held them to
//! everything that reading relies on; bytes that are no snapshot are an
//! [`OpenError`]. A snapshot states the [`Version`] of its layout: a reader
//! reads its own major alone, and every minor of it.
//!
//! A graph is of one [`Role`], [`Base`] or [`Head`], and so is each
//! [`FileId`], [`MechanismId`] and [`UnitId`] that it gives, so that an id
//! of one role is never given to the graph of the other.
//!
//! # Examples
//!
//! ```
//! use importa_graph::{Builder, Certainty, Graph, Head, Kind, Loads};
//!
//! let mut builder = Builder::default();
//! builder.file("billing/ledger.py", Kind::Source);
//! builder.file("app.py", Kind::Source);
//! builder.module("billing/ledger.py", "billing.ledger");
//! builder.edge(
//!     "app.py",
//!     "billing/ledger.py",
//!     Certainty::Certain,
//!     Loads::AtImport,
//!     "import statement",
//! );
//! let snapshot = builder.freeze()?;
//!
//! let graph: Graph<'_, Head> = Graph::open(snapshot.as_bytes())?;
//! let app = graph.file("app.py").ok_or("the graph holds the file")?;
//! let loaded: Vec<_> = graph
//!     .edges_from(app)
//!     .filter_map(|edge| graph.path(edge.to))
//!     .collect();
//!
//! assert_eq!(loaded, ["billing/ledger.py"]);
//! assert_eq!(graph.resolve("billing.ledger.Entry"), graph.file("billing/ledger.py"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod build;
mod edge;
mod graph;
mod id;
mod kind;
mod snapshot;

pub use build::{BuildError, Builder};
pub use edge::{Certainty, Edge, Loads};
pub use graph::{Edges, Graph};
pub use id::{Base, FileId, Head, MechanismId, Role, UnitId};
pub use kind::Kind;
pub use snapshot::{Fault, OpenError, Section, Snapshot, VERSION, Version};
