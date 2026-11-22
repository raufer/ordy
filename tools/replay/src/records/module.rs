// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one mapping of a name of a fingerprint to the module it names, as 4.4 of `docs/spec/record.md` states it.

/// Returns the module that `name`, a path or a unit's name of a fingerprint, names.
///
/// The ending `.py` or `.pyi` is dropped, and with it a last name
/// `__init__` that follows a folder; then each `/` is read as `.`. So
/// `billing/client.py`, `billing/client.pyi`, `billing/client/__init__.py`
/// and the unit `billing/client` each name `billing.client`. A name with no `/` and no ending `.py` is its own
/// module.
#[must_use]
pub fn module(name: &str) -> String {
    let stem = name
        .strip_suffix(".py")
        .or_else(|| name.strip_suffix(".pyi"))
        .unwrap_or(name);
    let stem = stem.strip_suffix("/__init__").unwrap_or(stem);
    stem.replace('/', ".")
}
