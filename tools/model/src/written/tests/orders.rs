// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the names that extend a path, and of a module beside a package of its name that extends its path, kept as a name that several projects hold (2.37 and 2.53 of `docs/spec/graph.md`).

use crate::written::{Given, Way, module_name, read};

use super::namespace::{by_project, gives};

/// An `__init__.py` extends its path only where the codebase gives `__path__` among the names that it binds at its top level: a class whose body assigns it, and an assignment under `if TYPE_CHECKING:`, give no such name.
///
/// Scenario: three roots are given, each with a package `crate` and a module of its own in it. The codebase gives the first `__init__.py` as binding `Holder` alone, as a file does whose class body assigns `__path__`; no name for the second, as for an assignment in the body of an `if TYPE_CHECKING:`; and `__path__` for the third. `crate.one`, `crate.two` and `crate.three` are looked up with each of the three roots first.
///
/// Expected behavior:
/// - with the first root or the second first, the package is regular: it gives its own module and neither of the others;
/// - with the third first, it is a namespace package and gives all three modules.
#[test]
fn only_a_name_given_as_bound_at_the_top_level_extends_a_path() {
    let files = [
        "r1/crate/__init__.py",
        "r1/crate/one.py",
        "r2/crate/__init__.py",
        "r2/crate/two.py",
        "r3/crate/__init__.py",
        "r3/crate/three.py",
    ];
    let binds = [
        ("r1/crate/__init__.py", "Holder"),
        ("r3/crate/__init__.py", "__path__"),
    ];
    let orders = [["r1", "r2", "r3"], ["r2", "r1", "r3"], ["r3", "r1", "r2"]];
    let given = |roots: &[&str; 3]| {
        let codebase = super::namespace::given(&files, roots, &[], &binds);
        ["crate.one", "crate.two", "crate.three"].map(|name| gives(name, "", &codebase))
    };

    let [first, second, third] = orders.map(|roots| given(&roots));

    let file = |path: &str| vec![Given::File(path.to_owned())];
    let nothing = vec![Given::Nothing];
    assert_eq!(
        first,
        [file("r1/crate/one.py"), nothing.clone(), nothing.clone()]
    );
    assert_eq!(second, [nothing.clone(), file("r2/crate/two.py"), nothing]);
    assert_eq!(
        third,
        [
            file("r1/crate/one.py"),
            file("r2/crate/two.py"),
            file("r3/crate/three.py"),
        ]
    );
}

/// A module of one project beside a package of another whose `__init__.py` extends its path is kept as a name that several projects hold: each file is given to its own project's files alone, and no lookup gives the two together.
///
/// Scenario: the project `pa` holds the module `q.py`, and the project `pb` holds the package `q`, whose `__init__.py` binds `__path__`. No file imports anything.
///
/// Expected behavior:
/// - each of the two files bears the module name `q`;
/// - the reading keeps `q` with the two files, in the order of their paths, as a name that several projects hold.
#[test]
fn a_module_beside_an_extending_package_of_another_project_is_kept_as_several_projects() {
    let (plain, extending) = ("pa/q.py", "pb/q/__init__.py");
    let projects: [(&str, &[&str]); 2] = [("pa", &["pa"]), ("pb", &["pb"])];
    let codebase = by_project(
        &[plain, extending],
        &projects,
        &[],
        &[(extending, "__path__")],
    );

    let read = read(&codebase);

    let name = Some("q".to_owned());
    assert_eq!(module_name(plain, &codebase), name);
    assert_eq!(module_name(extending, &codebase), name);
    let kept: Vec<_> = read
        .borne
        .iter()
        .map(|(name, borne)| (name.as_str(), borne.way, borne.files.clone()))
        .collect();
    assert_eq!(
        kept,
        [(
            "q",
            Way::SeveralProjects,
            vec![plain.to_owned(), extending.to_owned()]
        )]
    );
}
