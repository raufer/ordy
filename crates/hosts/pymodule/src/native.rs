// SPDX-License-Identifier: MIT OR Apache-2.0
//! The module `importa._native`: the one function that Python may call,
//! and the module that holds it.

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
