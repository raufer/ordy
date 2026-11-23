// SPDX-License-Identifier: MIT OR Apache-2.0
//! How code loads: files, module names and the edges between them, how a name resolves, the frozen graph and its layout, two graphs aligned, and the sets and chains asked of a graph.
//!
//! Of what that line names, the crate holds today the builder, the
//! snapshot, the frozen graph, what a dotted name resolves to, the view of
//! a graph as it is followed, and the components of a view. It holds no
//! alignment of two graphs, and no reach, dependents or chain.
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
//! A [`View`] reads a graph as the certain graph or the possible one, and
//! follows its edges up to a [`Point`] and of the mechanisms that a
//! [`Followed`] names. Its [`Components`] are the largest sets of files
//! each of which reaches every other, in the order of their paths.
//!
//! A graph is of one [`Role`], [`Base`] or [`Head`], and so is each
//! [`FileId`], [`MechanismId`] and [`UnitId`] that it gives, so that an id
//! of one role is never given to the graph of the other.
//!
//! # Examples
//!
//! ```
//! use ordy_graph::{Builder, Certainty, Graph, Head, Kind, Loads};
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
//! let resolved = graph
//!     .resolve("billing.ledger.Entry")
//!     .ok_or("the name resolves")?;
//! let files: Vec<_> = resolved.files().filter_map(|file| graph.path(file)).collect();
//!
//! assert_eq!(loaded, ["billing/ledger.py"]);
//! assert_eq!((resolved.module(), resolved.dropped()), ("billing.ledger", 1));
//! assert_eq!(files, ["billing/ledger.py"]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod build;
mod edge;
mod graph;
mod id;
mod kind;
mod name;
mod snapshot;
mod view;

pub use build::{BuildError, Builder};
pub use edge::{Certainty, Edge, Loads};
pub use graph::{Edges, Graph, Resolved};
pub use id::{Base, FileId, Head, MechanismId, Role, UnitId};
pub use kind::Kind;
pub use snapshot::{Fault, OpenError, Section, Snapshot, VERSION, Version};
pub use view::{Components, Followed, Point, View};
