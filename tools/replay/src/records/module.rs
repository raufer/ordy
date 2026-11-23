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
    let (stem, _) = stem(name);
    let stem = stem.strip_suffix("/__init__").unwrap_or(stem);
    stem.replace('/', ".")
}

/// Returns `name` without its ending `.py` or `.pyi`, and whether it had one: a name with the ending is a file's path.
fn stem(name: &str) -> (&str, bool) {
    name.strip_suffix(".py")
        .or_else(|| name.strip_suffix(".pyi"))
        .map_or((name, false), |stem| (stem, true))
}

/// Returns whether `name` is a file's path, one that ends `.py` or `.pyi`, and not a unit's name or a module's dotted name.
#[must_use]
pub fn is_file(name: &str) -> bool {
    stem(name).1
}

/// Returns why `name` is not read as one module, as 4.6 of `docs/spec/record.md` states, or none for a name that is.
///
/// A path's parts stand between its `/`: none is empty, none is `.` or
/// `..`, and none holds a `.` once the path's ending is dropped, so that
/// each `/` and no other character becomes a `.` of the module. A dotted
/// name, with no `/` and no ending, has no empty part.
#[must_use]
pub fn refused(name: &str) -> Option<&'static str> {
    let (stem, ending) = stem(name);
    if !name.contains('/') && !ending {
        return stem
            .split('.')
            .any(str::is_empty)
            .then_some("a dotted name with an empty part names no module");
    }
    stem.split('/').find_map(|part| match part {
        "" => Some("a path with an empty part names no file of the codebase from its top"),
        "." | ".." => Some("a path with a part `.` or `..` is not read from the codebase's top"),
        part if part.contains('.') => {
            Some("a part of a path that holds a `.` beside the path's ending is no part of a module's name")
        }
        _ => None,
    })
}
