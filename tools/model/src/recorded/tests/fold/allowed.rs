// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which orders the fold goes over: the one given, the own project first, and the projects in any order for a name that passes through a namespace package of several `__init__.py`.

use super::super::super::{Failing, Policy};
use super::{answered, fold, gives, held, words};

/// Under given roots the fold is what the one order given answers, whatever another order answers.
///
/// Scenario: Two places each hold a regular package `p`, and the first alone holds `p/x.py`; a file of a fourth root asks `import p.x`. With the first place first, Python loads its package and its module; with the second first, it loads that one's package and finds no `p.x`. The fold is taken with the roots given in each of the two orders.
///
/// Expected behavior:
/// - with the first place first, the edges to its package's file and to its module are certain, nothing is written, and one order is allowed and counts;
/// - with the second place first, the one edge is to that place's package's file, certain, and the statement writes the missing import `p.x`, on every order.
#[test]
fn under_given_roots_the_fold_is_what_the_one_order_given_answers() {
    let recorded = answered(
        "a b",
        "d",
        &[],
        &[
            ("a/p/__init__.py", ""),
            ("a/p/x.py", ""),
            ("b/p/__init__.py", ""),
            ("d/u.py", "import p.x"),
        ],
        &[(
            "d/u.py",
            &[
                ("a>b", "[u] a/p/__init__.py a/p/x.py"),
                ("b>a", "[u] b/p/__init__.py ! ModuleNotFoundError p.x"),
            ],
        )],
    );

    let first = fold(&recorded, "d/u.py", &Policy::Given(words("a b d")));
    let second = fold(&recorded, "d/u.py", &Policy::Given(words("b a d")));

    assert_eq!(
        first,
        Some(held(
            gives("u", "a/p/__init__.py a/p/x.py", "", "", ""),
            Failing::OnNone,
            1,
            1
        ))
    );
    assert_eq!(
        second,
        Some(held(
            gives("u", "b/p/__init__.py", "", "", "p.x"),
            Failing::OnEvery,
            1,
            1
        ))
    );
}

/// A regular package that the file's own project and another both hold is the own project's where the own project stands first, and either's where the projects stand in any order.
///
/// Scenario: Two places, each a project, each hold a regular package `p`; a file at the top of the first asks `import p`, and so does a file at the top of a third place, which holds nothing of `p`. Python loads the package of whichever of the two places stands first. The fold of each file is taken with the own project first, and that of the first with the projects in any order.
///
/// Expected behavior:
/// - with its own project first, the first place's file has a certain edge to its own place's package and none to the other's: two orders are allowed, those that have its place first;
/// - with the projects in any order, each package is a possible edge of that file, over six orders;
/// - the third place's file, whose own project holds no `p`, has each as a possible edge with its own project first too.
#[test]
fn a_regular_package_of_two_projects_is_the_own_project_s_where_that_one_stands_first() {
    let of_a: &[(&str, &str)] = &[
        ("a>b>c", "[ua] a/p/__init__.py"),
        ("a>c>b", "[ua] a/p/__init__.py"),
        ("b>a>c", "[ua] b/p/__init__.py"),
        ("b>c>a", "[ua] b/p/__init__.py"),
        ("c>a>b", "[ua] a/p/__init__.py"),
        ("c>b>a", "[ua] b/p/__init__.py"),
    ];
    let of_c: &[(&str, &str)] = &[
        ("c>a>b", "[uc] a/p/__init__.py"),
        ("c>b>a", "[uc] b/p/__init__.py"),
    ];
    let recorded = answered(
        "a b c",
        "",
        &[],
        &[
            ("a/p/__init__.py", ""),
            ("b/p/__init__.py", ""),
            ("a/ua.py", "import p"),
            ("c/uc.py", "import p"),
        ],
        &[("a/ua.py", of_a), ("c/uc.py", of_c)],
    );

    let own_first = fold(&recorded, "a/ua.py", &Policy::OwnFirst);
    let any_order = fold(&recorded, "a/ua.py", &Policy::AnyOrder);
    let of_neither = fold(&recorded, "c/uc.py", &Policy::OwnFirst);

    assert_eq!(
        own_first,
        Some(held(
            gives("ua", "a/p/__init__.py", "", "", ""),
            Failing::OnNone,
            2,
            2
        ))
    );
    let either = "a/p/__init__.py b/p/__init__.py";
    assert_eq!(
        any_order,
        Some(held(gives("ua", "", either, "", ""), Failing::OnNone, 6, 6))
    );
    assert_eq!(
        of_neither,
        Some(held(gives("uc", "", either, "", ""), Failing::OnNone, 2, 2))
    );
}

/// A name that passes through a namespace package of which two portions hold an `__init__.py` is read with the projects in any order, though the own project is taken to stand first.
///
/// Scenario: Two places, each a project, each hold a package `p` whose `__init__.py` extends its path; a file at the top of the first asks `import p`. Python runs the `__init__.py` of whichever place stands first. The fold is taken with the own project first.
///
/// Expected behavior:
/// - each `__init__.py` is a possible edge and none is certain, over both orders of the two places.
#[test]
fn a_name_through_a_namespace_package_of_two_init_files_is_read_in_any_order_of_the_projects() {
    let recorded = answered(
        "a b",
        "",
        &[],
        &[
            ("a/p/__init__.py", "path plain"),
            ("b/p/__init__.py", "path plain"),
            ("a/u.py", "import p"),
        ],
        &[(
            "a/u.py",
            &[
                ("a>b", "[u] a/p/__init__.py"),
                ("b>a", "[u] b/p/__init__.py"),
            ],
        )],
    );

    let folded = fold(&recorded, "a/u.py", &Policy::OwnFirst);

    let each = "a/p/__init__.py b/p/__init__.py";
    assert_eq!(
        folded,
        Some(held(gives("u", "", each, "", ""), Failing::OnNone, 2, 2))
    );
}

/// A namespace package of which one portion alone holds an `__init__.py`, and one that stands inside a regular package, leave the own project first.
///
/// Scenario: Two trees of two places, each a project, with a file at the top of the first place. In the one, the first place holds a package `p` whose `__init__.py` extends its path, and the second a folder `p` with a module and no `__init__.py`; the file asks `import p`, and Python runs the one `__init__.py` on either order. In the other, each place holds a regular package `r` and, inside it, a package `p` whose `__init__.py` extends its path; the file asks `import r.p`, and Python loads the two files of whichever place stands first. The fold of each is taken with the own project first.
///
/// Expected behavior:
/// - of the first tree, the one `__init__.py` is a certain edge, and one order is allowed, the one that has the own project first;
/// - of the second, the own place's two files are certain edges and the other place's get none, over that one order.
#[test]
fn one_init_file_alone_and_a_regular_package_above_leave_the_own_project_first() {
    let one_init = answered(
        "a b",
        "",
        &[],
        &[
            ("a/p/__init__.py", "path plain"),
            ("b/p/x.py", ""),
            ("a/u.py", "import p"),
        ],
        &[(
            "a/u.py",
            &[
                ("a>b", "[u] a/p/__init__.py"),
                ("b>a", "[u] a/p/__init__.py"),
            ],
        )],
    );
    let inside = answered(
        "a b",
        "",
        &[],
        &[
            ("a/r/__init__.py", ""),
            ("a/r/p/__init__.py", "path plain"),
            ("b/r/__init__.py", ""),
            ("b/r/p/__init__.py", "path plain"),
            ("a/u.py", "import r.p"),
        ],
        &[(
            "a/u.py",
            &[
                ("a>b", "[u] a/r/__init__.py a/r/p/__init__.py"),
                ("b>a", "[u] b/r/__init__.py b/r/p/__init__.py"),
            ],
        )],
    );

    let alone = fold(&one_init, "a/u.py", &Policy::OwnFirst);
    let above = fold(&inside, "a/u.py", &Policy::OwnFirst);

    assert_eq!(
        alone,
        Some(held(
            gives("u", "a/p/__init__.py", "", "", ""),
            Failing::OnNone,
            1,
            1
        ))
    );
    let own = "a/r/__init__.py a/r/p/__init__.py";
    assert_eq!(
        above,
        Some(held(gives("u", own, "", "", ""), Failing::OnNone, 1, 1))
    );
}
