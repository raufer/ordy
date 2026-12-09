// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the names of a graph are held to at the freeze: the dotted names that give something closed under their parents, an import root one part that gives nothing, and a missing import's name one that names nothing.

use crate::Fails;
use crate::{BuildError, Builder, Kind, Loads};

/// Returns a builder of the file `a.py`, whose module name is `a`, and of
/// the package with no file `ns`.
fn named() -> Builder {
    let mut builder = Builder::default();
    builder.file("a.py", Kind::Source);
    builder.module("a.py", "a");
    builder.package("ns");
    builder
}

/// A dotted name whose parent gives nothing is refused, and one whose every prefix gives something is not.
///
/// Scenario: the members are 4 graphs of one file `a.py`, whose module name is `a`, with the package with no file `ns`. The first is told that `kit.tool` gives the file, and nothing of `kit`; the second that `ns.x.y` is a package with no file, and nothing of `ns.x`; the third that `kit` is a package with no file and that `kit.tool` gives the file; the fourth that `ns.x` and `ns.x.y` are packages with no file.
///
/// Expected behavior:
/// - the first is refused as `Unparented`, with `kit.tool`, and the second with `ns.x.y`;
/// - the third and the fourth freeze.
#[test]
fn a_dotted_name_whose_parent_gives_nothing_is_refused() {
    let told = |names: &[(&str, Option<&str>)]| {
        let mut builder = named();
        for (name, path) in names {
            match path {
                Some(path) => builder.gives(name, path),
                None => builder.package(name),
            }
        }
        builder.freeze().err()
    };
    let unparented = |module: &str| {
        Some(BuildError::Unparented {
            module: module.to_owned(),
        })
    };

    assert_eq!(told(&[("kit.tool", Some("a.py"))]), unparented("kit.tool"));
    assert_eq!(told(&[("ns.x.y", None)]), unparented("ns.x.y"));
    assert_eq!(told(&[("kit", None), ("kit.tool", Some("a.py"))]), None);
    assert_eq!(told(&[("ns.x.y", None), ("ns.x", None)]), None);
}

/// An external package named by the empty text, by one part that gives something or by several parts whose first gives nothing is refused.
///
/// Scenario: the members are 8 graphs of one file `a.py`, whose module name is `a`, with the package with no file `ns`, each with one edge from the file into an external package named: the empty text; `requests.adapters`, whose first part gives nothing; `a`, which gives the file; `ns`, which gives a package with no file; `requests`; `ns.event` and `a.b.c`, each under a first part that gives something; and `ns..x`, with an empty part.
///
/// Expected behavior:
/// - each of the first four, and the last, is refused as `ImportRoot`, with the text given;
/// - the graphs whose packages are `requests`, `ns.event` and `a.b.c` freeze.
#[test]
fn an_external_package_named_by_what_is_no_import_root_is_refused() {
    let entering = |package: &str| {
        let mut builder = named();
        builder.external("a.py", package, Loads::AtImport, None);
        builder.freeze().err()
    };

    for package in ["", "requests.adapters", "a", "ns", "ns..x"] {
        let refused = BuildError::ImportRoot {
            package: package.to_owned(),
        };
        assert_eq!(entering(package), Some(refused), "{package}");
    }
    for package in ["requests", "ns.event", "a.b.c"] {
        assert_eq!(entering(package), None, "{package}");
    }
}

/// An external package named by a dotted name of several parts that gives something is refused, and one named by a name that only begins with such a name is not.
///
/// Scenario: the members are 4 graphs of one file `a.py`, whose module name is `a`, with the packages with no file `ns` and `ns.held` and the dotted name `ns.held.file`, which gives the file, each with one edge from the file into an external package named: `ns.held`, which gives a package with no file; `ns.held.file`, which gives the file; `ns.held.gone`, which gives nothing under a name that gives something; and `ns.heldover`.
///
/// Expected behavior:
/// - each of the first two is refused as `ImportRoot`, with the name given;
/// - the other two freeze.
#[test]
fn an_external_package_named_by_several_parts_that_give_something_is_refused() {
    let entering = |package: &str| {
        let mut builder = named();
        builder.package("ns.held");
        builder.gives("ns.held.file", "a.py");
        builder.external("a.py", package, Loads::AtImport, None);
        builder.freeze().err()
    };

    for package in ["ns.held", "ns.held.file"] {
        let refused = BuildError::ImportRoot {
            package: package.to_owned(),
        };
        assert_eq!(entering(package), Some(refused), "{package}");
    }
    for package in ["ns.held.gone", "ns.heldover"] {
        assert_eq!(entering(package), None, "{package}");
    }
}

/// A missing import whose name is none is refused, and a name from the top under a part that gives something, or a name as it is written, is not.
///
/// Scenario: the members are 13 graphs of one file `a.py`, whose module name is `a`, with the package with no file `ns`, each with one missing import of the file. Five names are none: the empty name; `ns..x` and `.ns..x`, with an empty part; `ns.`, which ends with a dot; and `requests.get`, whose first part gives nothing. Eight are missing imports: `a.gone` and `ns.gone.deep`, from the top; `a` and `ns`, which give something, as a name does that another file's own project holds and this file's does not; and `.`, `...`, `.x` and `..ns.x`, each as it is written.
///
/// Expected behavior:
/// - each of the five is refused as `MissingName`, with the file's path and the name;
/// - each of the eight freezes.
#[test]
fn a_missing_import_whose_name_is_none_is_refused() {
    let missing = |name: &str| {
        let mut builder = named();
        builder.missing("a.py", name, Loads::AtImport, None, Fails::default());
        builder.freeze().err()
    };

    for name in ["", "ns..x", ".ns..x", "ns.", "requests.get"] {
        let refused = BuildError::MissingName {
            path: "a.py".to_owned(),
            name: name.to_owned(),
        };
        assert_eq!(missing(name), Some(refused), "{name}");
    }
    for name in [
        "a.gone",
        "ns.gone.deep",
        "a",
        "ns",
        ".",
        "...",
        ".x",
        "..ns.x",
    ] {
        assert_eq!(missing(name), None, "{name}");
    }
}
