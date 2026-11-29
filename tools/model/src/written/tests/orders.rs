// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what is read in whose search order: a root that two projects give, each project's own copy of a name, a `from` statement read once in each of several projects, the certainty of 2.24, a file's module name, the way of a name that several files bear, and the names that extend a path, each against a statement of `docs/spec/graph.md` (1.10, 2.21, 2.24, 2.36, 2.37, 2.48, 2.49, 2.52 and 2.53).

use crate::graph::IMPORT_STATEMENT;
use crate::written::{Given, PARENT_PACKAGE, Way, module_name, read};

use super::namespace::{by_project, certain, gives, possible};
use super::reading::{module, name, sorted};

/// A root that two projects give is each one's own, where its own order of roots has it: a third project's file gets a possible edge to each project's first copy.
///
/// Scenario: the project `left` gives the roots `left` and `shared`, in that order, and the project `right` gives `shared` and `right`. `left` and `shared` each hold `tool.py`, and a regular package `pack`, of which the one in `shared` alone holds `deep.py`; `right` holds `other.py`. `third/main.py`, of a third project, holds `import tool` and `import pack.deep`. Python loads `left/tool.py` on the path of `left` and `shared/tool.py` on the path of `right`.
///
/// Expected behavior:
/// - `tool` has two readings for `third/main.py`: the first copy of `left`, and that of `right`, which stands under the root that both give;
/// - each `tool.py` gets a possible edge, and none a certain one;
/// - `import pack.deep` writes no missing import, since the reading in the copy of `right` gives the module, and every edge of it is possible.
#[test]
fn a_root_that_two_projects_give_is_each_one_s_own_at_its_own_place() {
    let main = "third/main.py";
    let (near, far) = ("left/pack/__init__.py", "shared/pack/__init__.py");
    let files = [
        near,
        "left/tool.py",
        "right/other.py",
        far,
        "shared/pack/deep.py",
        "shared/tool.py",
        main,
    ];
    let projects: [(&str, &[&str]); 3] = [
        ("left", &["left", "shared"]),
        ("right", &["shared", "right"]),
        ("third", &["third"]),
    ];
    let imports = [(main, module("tool")), (main, module("pack.deep"))];
    let codebase = by_project(&files, &projects, &imports, &[]);

    let copies = gives("tool", main, &codebase);
    let read = read(&codebase);

    assert_eq!(
        copies,
        [
            Given::File("left/tool.py".to_owned()),
            Given::File("shared/tool.py".to_owned()),
        ]
    );
    assert_eq!(
        read.edges,
        sorted(&[
            possible(main, "left/tool.py", IMPORT_STATEMENT),
            possible(main, "shared/tool.py", IMPORT_STATEMENT),
            possible(main, near, IMPORT_STATEMENT),
            possible(main, far, PARENT_PACKAGE),
            possible(main, "shared/pack/deep.py", IMPORT_STATEMENT),
        ])
    );
    assert_eq!(read.missing.into_iter().collect::<Vec<_>>(), []);
}

/// A root that two projects give is tried once in a file's search order, so a module that one portion under it holds is found once, and for certain.
///
/// Scenario: the project `left` gives the roots `shared` and `left`, and the project `right` gives `shared` alone. `shared` and `left` each hold a package `crate` whose `__init__.py` binds `__path__`, and `left/crate/tag.py` is the one module of the name. `left/app.py` holds `import crate.tag`.
///
/// Expected behavior:
/// - `crate.tag` has one reading for `left/app.py`, which gives the one file;
/// - `left/app.py` names it for certain, with a possible edge to each `__init__.py` on the way.
#[test]
fn a_root_that_two_projects_give_is_tried_once() {
    let (app, tag) = ("left/app.py", "left/crate/tag.py");
    let (near, far) = ("left/crate/__init__.py", "shared/crate/__init__.py");
    let files = [app, near, tag, "right/app.py", far];
    let projects: [(&str, &[&str]); 2] = [("left", &["shared", "left"]), ("right", &["shared"])];
    let imports = [(app, module("crate.tag"))];
    let binds = [(near, "__path__"), (far, "__path__")];
    let codebase = by_project(&files, &projects, &imports, &binds);

    let readings = gives("crate.tag", app, &codebase);
    let read = read(&codebase);

    assert_eq!(readings, [Given::File(tag.to_owned())]);
    assert_eq!(
        read.edges,
        sorted(&[
            possible(app, near, PARENT_PACKAGE),
            possible(app, far, PARENT_PACKAGE),
            certain(app, tag, IMPORT_STATEMENT),
        ])
    );
}

/// The copy of each other project is the first that the project's own order gives, wherever its roots stand in the importing file's order.
///
/// Scenario: the project `left` gives the roots `shared` and `left`, and the project `right` gives `right` and then `shared`, so that `shared` stands before `right` in the codebase's order and after it in the order of `right`. `shared` and `right` each hold `gear.py`. `third/main.py`, of a third project, holds `import gear`. Python loads `shared/gear.py` on the path of `left`, and `right/gear.py` on the path of `right`.
///
/// Expected behavior:
/// - `gear` has two readings for `third/main.py`: the copy of `left`, under the root that both give, and the first copy of `right`, under its own first root;
/// - each gets a possible edge, and none a certain one.
#[test]
fn each_project_s_copy_is_the_first_in_its_own_order() {
    let main = "third/main.py";
    let files = ["left/app.py", "right/gear.py", "shared/gear.py", main];
    let projects: [(&str, &[&str]); 3] = [
        ("left", &["shared", "left"]),
        ("right", &["right", "shared"]),
        ("third", &["third"]),
    ];
    let imports = [(main, module("gear"))];
    let codebase = by_project(&files, &projects, &imports, &[]);

    let copies = gives("gear", main, &codebase);
    let read = read(&codebase);

    assert_eq!(
        copies,
        [
            Given::File("shared/gear.py".to_owned()),
            Given::File("right/gear.py".to_owned()),
        ]
    );
    assert_eq!(
        read.edges,
        sorted(&[
            possible(main, "right/gear.py", IMPORT_STATEMENT),
            possible(main, "shared/gear.py", IMPORT_STATEMENT),
        ])
    );
}

/// `from a import c`, read once in each of two projects, names in each reading what that reading's own package gives: the module where that project holds it, and that project's `__init__.py` where it holds none.
///
/// Scenario: the projects `ra` and `rb` each hold a regular package `kit`; `ra` alone holds `kit/item.py`. `rc/main.py`, of a third project, holds `from kit import item`. Python loads `ra/kit/item.py` on a path that puts `ra` first; on one that puts `rb` first it runs `rb/kit/__init__.py` and takes the name from it.
///
/// Expected behavior:
/// - the reading in `ra` names `ra/kit/item.py`, with `ra/kit/__init__.py` on the way;
/// - the reading in `rb` names `rb/kit/__init__.py`, and no edge by an import statement goes to `ra/kit/__init__.py`;
/// - each edge is possible.
#[test]
fn a_from_statement_read_in_two_projects_names_each_reading_s_own_package() {
    let main = "rc/main.py";
    let files = [
        "ra/kit/__init__.py",
        "ra/kit/item.py",
        "rb/kit/__init__.py",
        main,
    ];
    let projects: [(&str, &[&str]); 3] = [("ra", &["ra"]), ("rb", &["rb"]), ("rc", &["rc"])];
    let imports = [(main, name("kit", "item"))];

    let read = read(&by_project(&files, &projects, &imports, &[]));

    assert_eq!(
        read.edges,
        sorted(&[
            possible(main, "ra/kit/__init__.py", PARENT_PACKAGE),
            possible(main, "ra/kit/item.py", IMPORT_STATEMENT),
            possible(main, "rb/kit/__init__.py", IMPORT_STATEMENT),
        ])
    );
}

/// Whether a package's file may make the name that `from a import c` imports is asked of the package that the importing file's own search order gives.
///
/// Scenario: the projects `ra` and `rb` each hold a regular package `kit` with `item.py`, and a `main.py` that holds `from kit import item`; the codebase gives `item` as bound by `ra/kit/__init__.py` alone. Python, on the path of `ra`, takes the name that its `__init__.py` binds and may never load the module; on the path of `rb` it loads `rb/kit/item.py`.
///
/// Expected behavior:
/// - the edge of `ra/main.py` to `ra/kit/item.py` is possible;
/// - the edge of `rb/main.py` to `rb/kit/item.py` is certain.
#[test]
fn what_a_package_s_file_may_make_is_asked_in_the_importing_file_s_own_search_order() {
    let files = [
        "ra/kit/__init__.py",
        "ra/kit/item.py",
        "ra/main.py",
        "rb/kit/__init__.py",
        "rb/kit/item.py",
        "rb/main.py",
    ];
    let projects: [(&str, &[&str]); 2] = [("ra", &["ra"]), ("rb", &["rb"])];
    let imports = [
        ("ra/main.py", name("kit", "item")),
        ("rb/main.py", name("kit", "item")),
    ];
    let binds = [("ra/kit/__init__.py", "item")];

    let read = read(&by_project(&files, &projects, &imports, &binds));

    assert_eq!(
        read.edges,
        sorted(&[
            certain("ra/main.py", "ra/kit/__init__.py", PARENT_PACKAGE),
            possible("ra/main.py", "ra/kit/item.py", IMPORT_STATEMENT),
            certain("rb/main.py", "rb/kit/__init__.py", PARENT_PACKAGE),
            certain("rb/main.py", "rb/kit/item.py", IMPORT_STATEMENT),
        ])
    );
}

/// Whether `from a import c` names the module `a.c` is asked in the importing file's own search order: a file that the statement names as the package's stays certain, though another file's order gives it as the module.
///
/// Scenario: the project `outer` gives the root `outer`, and a project inside it, at `outer/a`, gives the root `outer/a`. `outer/a` is a regular package, and so is `outer/a/a`, whose `__init__.py` the codebase gives as binding `a`. `outer/a/main.py`, a file of the inner project, holds `from a import a`: in its own order `a` gives `outer/a/a/__init__.py` and `a.a` gives nothing, where the order of `outer` gives that same file as `a.a`.
///
/// Expected behavior:
/// - `outer/a/main.py` names the package's file, `outer/a/a/__init__.py`, for certain.
#[test]
fn whether_a_from_statement_names_the_module_is_asked_in_the_importing_file_s_own_order() {
    let (main, init) = ("outer/a/main.py", "outer/a/a/__init__.py");
    let files = ["outer/a/__init__.py", init, main, "outer/other.py"];
    let projects: [(&str, &[&str]); 2] = [("outer", &["outer"]), ("outer/a", &["outer/a"])];
    let imports = [(main, name("a", "a"))];

    let read = read(&by_project(&files, &projects, &imports, &[(init, "a")]));

    assert_eq!(read.edges, [certain(main, init, IMPORT_STATEMENT)]);
}

/// A file's module name is looked up in the file's own search order, so a module that its own project's package holds bears its name though an earlier project's package of that name holds none.
///
/// Scenario: the projects `ra` and `rb`, in that order, each hold a regular package `kit`; `rb` alone holds `kit/only.py`.
///
/// Expected behavior:
/// - `rb/kit/only.py` bears the module name `kit.only`;
/// - each `__init__.py` bears `kit`.
#[test]
fn a_file_s_module_name_is_looked_up_in_its_own_search_order() {
    let files = ["ra/kit/__init__.py", "rb/kit/__init__.py", "rb/kit/only.py"];
    let projects: [(&str, &[&str]); 2] = [("ra", &["ra"]), ("rb", &["rb"])];
    let codebase = by_project(&files, &projects, &[], &[]);

    let named = files.map(|file| module_name(file, &codebase));

    assert_eq!(
        named,
        [
            Some("kit".to_owned()),
            Some("kit".to_owned()),
            Some("kit.only".to_owned()),
        ]
    );
}

/// The way of a name that several files bear is judged from each bearer's own search order: where the name is a namespace package for one of them, it is kept as a namespace package's.
///
/// Scenario: the projects `ra` and `rb` each hold a package `crate`; the `__init__.py` of `rb` binds `__path__`, and that of `ra` binds nothing. So for a file of `ra` the name is its own regular package, and for a file of `rb` it is a namespace package over both folders.
///
/// Expected behavior:
/// - the reading keeps `crate` with its two files, in the order of their paths;
/// - its way is that of the `__init__.py` files of a namespace package.
#[test]
fn the_way_of_a_name_is_judged_from_each_bearer_s_own_search_order() {
    let (plain, extending) = ("ra/crate/__init__.py", "rb/crate/__init__.py");
    let projects: [(&str, &[&str]); 2] = [("ra", &["ra"]), ("rb", &["rb"])];
    let codebase = by_project(
        &[plain, extending],
        &projects,
        &[],
        &[(extending, "__path__")],
    );

    let read = read(&codebase);

    let kept: Vec<_> = read
        .borne
        .iter()
        .map(|(name, borne)| (name.as_str(), borne.way, borne.files.clone()))
        .collect();
    assert_eq!(
        kept,
        [(
            "crate",
            Way::NamespacePackage,
            vec![plain.to_owned(), extending.to_owned()]
        )]
    );
}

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

/// A package under a root that two projects give is taken once for a file of a third project: the name gives it alone, for certain.
///
/// Scenario: the projects `left` and `right` each give the one root `shared`, which holds a regular package `kit` with `bolt.py`; no other root holds a `kit`. `third/run.py`, of a third project, holds `import kit.bolt`. Python loads `shared/kit/__init__.py` and `shared/kit/bolt.py` on any path that holds `shared`.
///
/// Expected behavior:
/// - `kit.bolt` has one reading for `third/run.py`, which gives `shared/kit/bolt.py`;
/// - `third/run.py` names it for certain, with `shared/kit/__init__.py` on the way for certain.
#[test]
fn a_package_under_a_root_that_two_projects_give_is_taken_once_by_a_third() {
    let (run, init, bolt) = (
        "third/run.py",
        "shared/kit/__init__.py",
        "shared/kit/bolt.py",
    );
    let projects: [(&str, &[&str]); 3] = [
        ("left", &["shared"]),
        ("right", &["shared"]),
        ("third", &["third"]),
    ];
    let imports = [(run, module("kit.bolt"))];
    let codebase = by_project(&[init, bolt, run], &projects, &imports, &[]);

    let readings = gives("kit.bolt", run, &codebase);
    let read = read(&codebase);

    assert_eq!(readings, [Given::File(bolt.to_owned())]);
    assert_eq!(
        read.edges,
        sorted(&[
            certain(run, init, PARENT_PACKAGE),
            certain(run, bolt, IMPORT_STATEMENT),
        ])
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
