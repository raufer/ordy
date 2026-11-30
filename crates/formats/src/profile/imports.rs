// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a profile's import statements name outside the codebase, and the module names that several of its files bear: the part as a reader holds it, its JSON value, and how it is read (section 10 of `docs/spec/profile.md`).

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

use super::held;
use super::listed::Bounded;
use super::parts::{bounded, text};
use super::read::{ProfileError, count, object, refuse};

/// An external package, by its import root, with how many statements name it and whether it is of the standard library (10.2 and 10.5 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// The import root.
    pub name: String,
    /// How many statements name it: one or more.
    pub statements: u64,
    /// Whether its import root is of the standard library, as whoever wrote the profile says.
    pub standard_library: bool,
}

impl Package {
    /// The key under which a package says whether it is of the standard library.
    pub const STANDARD_LIBRARY: &'static str = "standard_library";
}

/// How much of what the statements name outside the codebase is of the standard library (10.9 of `docs/spec/profile.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StandardLibrary {
    /// How many of the external packages are of the standard library: of every package, and not of those named alone.
    pub packages: u64,
    /// How many statements name an external package of the standard library, a statement that names several of them counted once.
    pub statements: u64,
}

/// What the codebase's statements name outside it (10.2 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct External {
    /// How many statements name an external package.
    pub statements: u64,
    /// How many of the packages are of the standard library, and how many statements name one.
    pub standard_library: StandardLibrary,
    /// The external packages, the one that the most statements name first, and those named by as many in the order of their names, whichever are of the standard library.
    pub packages: Bounded<Package>,
}

/// The codebase's missing imports, counted two ways (10.3 of `docs/spec/profile.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Missing {
    /// How many statements write a missing import.
    pub statements: u64,
    /// How many missing imports the codebase as read keeps, one for each file, name and hop word.
    pub names: u64,
}

/// The module names that several files of the codebase bear (10.10 of `docs/spec/profile.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Several {
    /// How many module names more than one file of the graph bears, each name once.
    pub names: u64,
}

/// What the codebase's import statements name that is no file of it, and the names that several of its files bear (section 10 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imports {
    /// The external packages that they name.
    pub external: External,
    /// The missing imports.
    pub missing: Missing,
    /// The module names that several files bear.
    pub several: Several,
}

impl Imports {
    /// Returns the part as a JSON value: `external`, `missing` and `several`.
    pub(crate) fn value(&self) -> Value {
        let packages = self.external.packages.value("names", |package| {
            json!({
                "name": package.name,
                "statements": package.statements,
                Package::STANDARD_LIBRARY: package.standard_library
            })
        });
        let library = self.external.standard_library;
        json!({
            "external": {
                "statements": self.external.statements,
                "packages": packages,
                Package::STANDARD_LIBRARY: {
                    "packages": library.packages,
                    "statements": library.statements
                }
            },
            "missing": { "statements": self.missing.statements, "names": self.missing.names },
            "several": { "names": self.several.names }
        })
    }
}

/// Returns what `fields` state of the statements' imports outside the codebase: the statements that name external packages and each package with its own count and whether it is of the standard library, the one that the most statements name first, the missing imports counted two ways, and how many module names several files bear.
pub(super) fn imports(fields: &Map<String, Value>) -> Result<Imports, ProfileError> {
    let external = object(fields, "external", "imports.external")?;
    let statements = count(external, "statements", "imports.external.statements")?;
    let packages = bounded(
        object(external, "packages", "imports.external.packages")?,
        "names",
        "imports.external.packages",
        |package| {
            let name = text(package, "name")?;
            let named = package.get("statements").and_then(Value::as_u64)?;
            let standard_library = package
                .get(Package::STANDARD_LIBRARY)
                .and_then(Value::as_bool)?;
            (1..=statements).contains(&named).then_some(Package {
                name,
                statements: named,
                standard_library,
            })
        },
    )?;
    let ordered = packages.items().windows(2).all(|pair| match pair {
        [before, after] => (after.statements, &before.name) < (before.statements, &after.name),
        _ => true,
    });
    let names: BTreeSet<&str> = packages
        .items()
        .iter()
        .map(|package| package.name.as_str())
        .collect();
    if !ordered || names.len() != packages.items().len() {
        return Err(refuse(
            "imports.external.packages",
            "packages each once, the one that the most statements name first and those named by as many in the order of their names, none named by more statements than `statements`",
        ));
    }
    let library = object(
        external,
        Package::STANDARD_LIBRARY,
        "imports.external.standard_library",
    )?;
    let standard_library = StandardLibrary {
        packages: count(
            library,
            "packages",
            "imports.external.standard_library.packages",
        )?,
        statements: count(
            library,
            "statements",
            "imports.external.standard_library.statements",
        )?,
    };
    let missing = object(fields, "missing", "imports.missing")?;
    let missing = Missing {
        statements: count(missing, "statements", "imports.missing.statements")?,
        names: count(missing, "names", "imports.missing.names")?,
    };
    let several = object(fields, "several", "imports.several")?;
    let several = Several {
        names: count(several, "names", "imports.several.names")?,
    };
    let imports = Imports {
        external: External {
            statements,
            standard_library,
            packages,
        },
        missing,
        several,
    };
    held::imports(&imports)?;
    Ok(imports)
}
