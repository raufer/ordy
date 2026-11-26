// SPDX-License-Identifier: MIT OR Apache-2.0
//! A project's own facts, read from its packaging files: its roots and its external packages.
//!
//! Of what that line names, the crate holds today what a project's
//! `pyproject.toml` states of its roots, as 1.23 to 1.31 of
//! `docs/spec/graph.md` read it: [`ProjectFiles`] implements the trait
//! [`ports::Projects`]. `value.rs` reads a file's TOML into values of the
//! crate's own, and `layout.rs` reads what each build backend's keys state. It reads the bytes that it is given, and no file, variable or
//! program of its own.
//!
//! # Examples
//!
//! ```
//! use ordy_project_files::ProjectFiles;
//! use ports::{Empty, Projects, Reading};
//!
//! let file = b"[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"src\"]\n";
//!
//! let paths = vec!["members/product/src/__init__.py".to_owned()];
//!
//! let reading = ProjectFiles.reading("members/product", file, &paths);
//!
//! assert_eq!(reading, Reading::Roots(vec!["members/product".to_owned()], Empty::Dropped));
//! ```

mod files;
mod layout;
mod value;

#[cfg(test)]
mod tests;

pub use files::ProjectFiles;
