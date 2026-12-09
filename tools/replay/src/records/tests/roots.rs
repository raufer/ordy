// SPDX-License-Identifier: MIT OR Apache-2.0
//! A name read as its module under a codebase's roots: the deepest root that gives a path a name, the names that no root names, the roots as they are given, and the reading held to the reference model's.

use model::written::{Codebase, Found, TOP, module_name, writable};

use super::super::module::{KEYWORDS, writable as own};
use super::super::{Roots, module};

/// Returns the roots `folders`, as the command line would give them.
fn roots(folders: &[&str]) -> Roots {
    let folders: Vec<String> = folders.iter().map(|folder| (*folder).to_owned()).collect();
    Roots::given(&folders).unwrap()
}

/// A path is read as its name under the deepest root that holds it and gives it a name, a stub as its source would be, and a dotted name as itself.
///
/// Scenario: the members are thirteen names read under the roots `.` and `services/api`, in that order and in the other: a file under the deeper root; a package's `__init__.py` under it; the deeper root's own `__init__.py`, which has no name under its own root; a file under the top alone; a file under a folder whose name the deeper root's only opens, `services/api2`; a unit under the deeper root; the unit that is the deeper root's folder; a stub under the deeper root; a `__main__.py`; a unit whose last part is `__init__`; a dotted name; and, under the roots `.` and `my-repo/src`, a file under the deeper root, whose folders above it no import statement can write, and the unit `my-repo`.
///
/// Expected behavior:
/// - each of the first eleven names the module beside it, whichever order the two roots are given in: the name under the deeper root where it gives one, and the name under the top otherwise;
/// - under `my-repo/src` the file is `pkg.a`, and the unit `my-repo`, which the top alone holds, names no module.
#[test]
fn a_path_is_read_as_its_name_under_the_deepest_root_that_gives_it_one() {
    let members = [
        ("services/api/billing/client.py", "billing.client"),
        ("services/api/billing/__init__.py", "billing"),
        ("services/api/__init__.py", "services.api"),
        ("billing/client.py", "billing.client"),
        ("services/api2/client.py", "services.api2.client"),
        ("services/api/billing", "billing"),
        ("services/api", "services.api"),
        ("services/api/billing/client.pyi", "billing.client"),
        ("services/api/billing/__main__.py", "billing.__main__"),
        ("services/api/billing/__init__", "billing.__init__"),
        ("billing.client", "billing.client"),
    ];
    let orders = [roots(&[".", "services/api"]), roots(&["services/api", "."])];
    let outer = roots(&[".", "my-repo/src"]);

    for (name, named) in members {
        for given in &orders {
            assert_eq!(module(name, given), Ok(named.to_owned()), "{name}");
        }
    }
    assert_eq!(
        module("my-repo/src/pkg/a.py", &outer),
        Ok("pkg.a".to_owned())
    );
    assert_eq!(
        module("my-repo", &outer),
        Err(
            "a part that no import statement can write, being no identifier of Python or being one of its keywords, is no part of a module's name"
        )
    );
}

/// A path that no root holds, or that every root that holds it gives no name, names no module, and why is said.
///
/// Scenario: the members are five names read under the one root `services/api`, the top being no root: a file outside the root; a file under `services/api2`, which the root's name only opens; the root's own `__init__.py`; the root's own folder as a unit; and a file under the root with a folder that is a keyword.
///
/// Expected behavior:
/// - the first two and the fourth are refused as paths that no root holds;
/// - the root's own `__init__.py` is refused as one that stands in a root itself;
/// - the file under a keyword's folder is refused for a part that no import statement can write.
#[test]
fn a_path_that_no_root_names_names_no_module_and_why_is_said() {
    let api = roots(&["services/api"]);
    let outside = "no root of the codebase holds the path";
    let members = [
        ("billing/client.py", outside),
        ("services/api2/client.py", outside),
        (
            "services/api/__init__.py",
            "an `__init__.py` that stands in a root itself has no name under that root",
        ),
        ("services/api", outside),
        (
            "services/api/import/a.py",
            "a part that no import statement can write, being no identifier of Python or being one of its keywords, is no part of a module's name",
        ),
    ];

    for (name, why) in members {
        assert_eq!(module(name, &api), Err(why), "{name}");
    }
}

/// The roots are folders from the top, each given once, and the top alone where none is given.
///
/// Scenario: the members are the roots given as no folder, as `.` alone, and as `services/api` and `.`; then six lists that are refused: a folder with an empty part, `services//api`; one that ends in `/`; an empty folder; a part `..`; a part `.` in a longer path; and one folder given twice.
///
/// Expected behavior:
/// - no folder given is the top alone, as `.` is, and the two folders are read as given: a file under `services/api` is named from there;
/// - each of the five misshapen folders is refused as no path of a folder from the top, and the folder given twice as given twice, each named.
#[test]
fn the_roots_are_folders_from_the_top_each_given_once_and_the_top_alone_where_none_is_given() {
    let given = |folders: &[&str]| {
        let folders: Vec<String> = folders.iter().map(|folder| (*folder).to_owned()).collect();
        Roots::given(&folders)
    };
    let misshapen = [
        "services//api",
        "services/api/",
        "",
        "../services",
        "services/./api",
    ];

    assert_eq!(given(&[]), Ok(Roots::top()));
    assert_eq!(given(&["."]), Ok(Roots::top()));
    assert_eq!(
        given(&["services/api", "."]).map(|two| module("services/api/a.py", &two)),
        Ok(Ok("a".to_owned()))
    );
    for folder in misshapen {
        assert_eq!(
            given(&[".", folder]),
            Err(format!(
                "The root `{folder}` is not the path of a folder from the codebase's top, nor `.` for the top itself."
            )),
            "{folder}"
        );
    }
    assert_eq!(
        given(&["services/api", ".", "services/api"]),
        Err("The root `services/api` is given twice.".to_owned())
    );
}

/// The files of a made-up codebase, under the roots `.` and `services/api`, in which no file's name gives another file.
const FILES: [&str; 12] = [
    "billing/__init__.py",
    "billing/client.py",
    "billing/ledger/__init__.py",
    "billing/ledger/post.py",
    "billing/__main__.py",
    "services/api/__init__.py",
    "services/api/shop/__init__.py",
    "services/api/shop/orders.py",
    "tools/my-tool/run.py",
    "scripts/class/a.py",
    "scripts/1st.py",
    "__init__.py",
];

/// The comparer reads each file's path as the reference model names the file, where no file's name gives another; and where a package hides a module, the comparer, which holds no codebase, reads the module's path all the same.
///
/// Scenario: the members are the twelve files of the made-up codebase of this module, under the roots `.` and `services/api`, each read by the comparer and named by the model; then a second codebase of `shop.py` beside `shop/__init__.py`, and the stub `billing/client.pyi` of the first.
///
/// Expected behavior:
/// - eight of the twelve have a module name, and four have none;
/// - for each of the twelve, the comparer's module is the model's module name, and the comparer refuses the file where the model gives it none;
/// - the model gives `shop.py` no module name, and the comparer reads it as `shop`;
/// - the model gives the stub no module name, and the comparer reads it as `billing.client`.
#[test]
fn the_comparer_reads_a_path_as_the_reference_model_names_its_file() {
    let codebase = |files: &[&str]| Codebase {
        files: files.iter().map(|file| (*file).to_owned()).collect(),
        found: Found::Given(vec![TOP.to_owned(), "services/api".to_owned()]),
        imports: Vec::new(),
        binds: Vec::new(),
        installs: Vec::new(),
    };
    let (first, hidden) = (codebase(&FILES), codebase(&["shop.py", "shop/__init__.py"]));
    let given = roots(&[".", "services/api"]);

    let named: Vec<Option<String>> = FILES.iter().map(|file| module_name(file, &first)).collect();

    assert_eq!(named.iter().flatten().count(), 8);
    for (file, name) in FILES.iter().zip(&named) {
        assert_eq!(module(file, &given).ok(), *name, "{file}");
    }
    assert_eq!(
        (module_name("shop.py", &hidden), module("shop.py", &given)),
        (None, Ok("shop".to_owned()))
    );
    assert_eq!(
        (
            module_name("billing/client.pyi", &first),
            module("billing/client.pyi", &given)
        ),
        (None, Ok("billing.client".to_owned()))
    );
}

/// The comparer's keywords are the reference model's, list for list, and Python's 35, written out.
///
/// Scenario: the comparer's list of keywords and the model's are each held to the 35 keywords of Python, written out here in the order of their letters, capitals first.
///
/// Expected behavior:
/// - the comparer's list is the 35 keywords, in that order;
/// - the model's list is the same list.
#[test]
fn the_comparer_s_keywords_are_the_reference_model_s_and_python_s_35() {
    let keywords = [
        "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class",
        "continue", "def", "del", "elif", "else", "except", "finally", "for", "from", "global",
        "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return",
        "try", "while", "with", "yield",
    ];

    assert_eq!(KEYWORDS.as_slice(), keywords.as_slice());
    assert_eq!(model::written::KEYWORDS.as_slice(), keywords.as_slice());
}

/// Returns each character that the comparer and the model take otherwise as the one character of a part, and each that they take otherwise after an `x`.
fn taken_otherwise() -> (Vec<char>, Vec<char>) {
    let (mut first, mut later) = (Vec::new(), Vec::new());
    for character in '\0'..=char::MAX {
        let mut one = [0_u8; 4];
        let alone: &str = character.encode_utf8(&mut one);
        if own(alone) != writable(alone) {
            first.push(character);
        }
        let mut two = [b'x', 0, 0, 0, 0];
        let length = 1 + character.encode_utf8(&mut two[1..]).len();
        let after = std::str::from_utf8(&two[..length]).unwrap();
        if own(after) != writable(after) {
            later.push(character);
        }
    }
    (first, later)
}

/// The comparer takes for a part that an import statement can write what the reference model takes, whatever character opens the part and whatever character follows.
///
/// Scenario: every character of Unicode is given to the comparer and to the model as a part of that one character, and as the second character of a part that opens with `x`; then nine parts are given to the comparer alone: `_`, `é`, `l·l` and `क्षेत्र`, which Python reads as identifiers; `a²`, `1a`, `a-b` and the empty part, which it does not; and the soft keyword `match`.
///
/// Expected behavior:
/// - no character is taken otherwise by the two as the first of a part, and none as a later one;
/// - the comparer takes `_`, `é`, `l·l`, `क्षेत्र` and `match`, and takes neither `a²`, `1a`, `a-b` nor the empty part.
#[test]
fn the_comparer_takes_for_a_part_of_a_name_what_the_reference_model_takes() {
    let taken = ["_", "é", "l·l", "क्षेत्र", "match"];
    let refused = ["a²", "1a", "a-b", ""];

    let (first, later) = taken_otherwise();

    assert_eq!((first, later), (Vec::new(), Vec::new()));
    for part in taken {
        assert!(own(part), "{part}");
    }
    for part in refused {
        assert!(!own(part), "{part}");
    }
}
