// SPDX-License-Identifier: MIT OR Apache-2.0
//! The extension module that the Python package loads: it composes what Python may call, and holds no logic.
//!
//! Python finds it as `importa._native`, inside the import package. It is
//! built on Python's stable ABI from 3.11, so one build serves every later
//! version. It exposes one function so far, the version of the workspace it
//! was built from, which the Python package holds against its own.

use pyo3::prelude::*;

/// Returns the version of the workspace that the module was built from.
#[pyfunction]
const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Fills the module `importa._native` with what Python may call. It holds
/// no state that Python's lock would guard, so it declares that it does not
/// need it, and a free-threaded interpreter loads it without taking the lock
/// again.
#[pymodule(name = "_native", gil_used = false)]
fn native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(version, module)?)
}
