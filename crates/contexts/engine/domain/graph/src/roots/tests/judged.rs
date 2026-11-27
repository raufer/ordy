// SPDX-License-Identifier: MIT OR Apache-2.0
//! The path judged for a stated root, by hand: a root judged by a path under it, by the path of one file, by several paths, and a project each of whose roots is dropped so.

use super::root;
use crate::{Dropped, Found, Project, Root, Rooted, Source, StatedRoot, States, roots};

/// Returns the root `root` as a file states it, with `judged` as the path judged for it.
fn by(root: &str, judged: &str) -> StatedRoot {
    StatedRoot {
        root: root.to_owned(),
        judged: judged.to_owned(),
    }
}

/// What the top's project gives where it is the one project: how it is rooted, the roots dropped, and the codebase's roots.
type Top = (Rooted, Vec<Dropped>, Vec<Root>);

/// Returns what the top's project gives where its file states `stated` in a codebase of `files`.
fn top_of(files: &[&str], stated: Vec<StatedRoot>) -> Top {
    let top = Project {
        folder: ".",
        states: States::Roots(stated),
    };
    let found = roots(files, &[], &[top]).unwrap();
    let (dropped, listed) = (found.dropped(), found.roots());
    match found {
        Found::Projects(mut projects) if projects.len() == 1 => {
            (projects.remove(0).1, dropped, listed)
        }
        other @ (Found::Projects(_) | Found::Given(_)) => panic!("{other:?}"),
    }
}

/// Returns the root `root` of the top's project, dropped with `judged` as the path judged for it.
fn dropped(root: &str, judged: &str) -> Dropped {
    Dropped {
        project: ".".to_owned(),
        root: root.to_owned(),
        judged: judged.to_owned(),
    }
}

/// Returns the root `folder`, stated by the top's file.
fn stated(folder: &str) -> Root {
    root(folder, Source::Stated("pyproject.toml".to_owned()))
}

/// A root judged by a path under it is a root where a file stands under that path, and is dropped where none does, though a file stands under the root itself.
///
/// Scenario: a codebase holds `data/tool.py` and `lib/shop/cart.py`. The top's file states `data`, judged by `data/assets`, under which no file stands, and then `lib`, judged by `lib/shop`.
///
/// Expected behavior:
/// - the project is rooted at `lib`, stated, and drops `data` with `data/assets` as the path judged;
/// - the root dropped is `data`, of the top, judged by `data/assets`;
/// - the roots are `lib` alone, stated by `pyproject.toml`: `data` is none, though `data/tool.py` stands under it.
#[test]
fn a_root_judged_by_a_path_under_it_is_dropped_where_that_path_holds_no_file() {
    let files = ["data/tool.py", "lib/shop/cart.py"];
    let states = vec![by("data", "data/assets"), by("lib", "lib/shop")];

    let (rooted, lost, listed) = top_of(&files, states);

    assert_eq!(
        rooted,
        Rooted::Stated {
            root: "lib".to_owned(),
            more: Vec::new(),
            dropped: vec![by("data", "data/assets")],
        }
    );
    assert_eq!(lost, [dropped("data", "data/assets")]);
    assert_eq!(listed, [stated("lib")]);
}

/// A path judged that is one file holds a file where the codebase holds that file; a root that is judged by itself holds one only where a file stands under it.
///
/// Scenario: a codebase holds `lib/one.py` and `app.py`. Three files of the top are read: one states `lib`, judged by `lib/one.py`; one states `lib`, judged by `lib/two.py`, which is not there; and one states `app.py`, judged by itself, the path of a file under which nothing stands.
///
/// Expected behavior:
/// - the first is rooted at `lib`, stated, and drops nothing;
/// - the second is rooted at the top, inferred, and drops `lib`, judged by `lib/two.py`;
/// - the third is rooted at the top, inferred, and drops `app.py`: a root is a folder, and the path of a file holds none.
#[test]
fn a_path_judged_that_is_one_file_holds_a_file_where_the_codebase_holds_it() {
    let files = ["lib/one.py", "app.py"];

    let held = top_of(&files, vec![by("lib", "lib/one.py")]);
    let absent = top_of(&files, vec![by("lib", "lib/two.py")]);
    let a_file = top_of(&files, vec![StatedRoot::itself("app.py")]);

    let stated_at = |root: &str| Rooted::Stated {
        root: root.to_owned(),
        more: Vec::new(),
        dropped: Vec::new(),
    };
    let inferred = |lost: StatedRoot| Rooted::Inferred {
        root: ".".to_owned(),
        dropped: vec![lost],
    };
    let the_top = || vec![root(".", Source::Inferred)];
    assert_eq!(held, (stated_at("lib"), Vec::new(), vec![stated("lib")]));
    assert_eq!(
        absent,
        (
            inferred(by("lib", "lib/two.py")),
            vec![dropped("lib", "lib/two.py")],
            the_top()
        )
    );
    assert_eq!(
        a_file,
        (
            inferred(StatedRoot::itself("app.py")),
            vec![dropped("app.py", "app.py")],
            the_top()
        )
    );
}

/// A root stated with several paths judged is a root where any of them holds a file, once, and is dropped once for each where none does.
///
/// Scenario: a codebase holds `lib/b/x.py` and `src/other.py`. The top's file states `lib`, judged by `lib/a`; `src`, judged by `src/a`; `lib`, judged by `lib/b`; and `src`, judged by `src/b`. Under `lib/b` alone a file stands.
///
/// Expected behavior:
/// - the project is rooted at `lib`, once, though `lib/a` holds no file: `lib/b` does;
/// - `src` is dropped twice, judged by `src/a` and then by `src/b`, in the order stated, though `src/other.py` stands under it;
/// - the roots are `lib` alone.
#[test]
fn a_root_with_several_paths_judged_is_a_root_where_any_of_them_holds_a_file() {
    let files = ["lib/b/x.py", "src/other.py"];
    let states = vec![
        by("lib", "lib/a"),
        by("src", "src/a"),
        by("lib", "lib/b"),
        by("src", "src/b"),
    ];

    let (rooted, lost, listed) = top_of(&files, states);

    assert_eq!(
        rooted,
        Rooted::Stated {
            root: "lib".to_owned(),
            more: Vec::new(),
            dropped: vec![by("src", "src/a"), by("src", "src/b")],
        }
    );
    assert_eq!(lost, [dropped("src", "src/a"), dropped("src", "src/b")]);
    assert_eq!(listed, [stated("lib")]);
}

/// A project each of whose stated roots is dropped by the path judged for it is rooted where its root is inferred, which may be the folder dropped, and is not passed over.
///
/// Scenario: a codebase holds `src/app.py`. The top's file states `src`, judged by `src/gone`, under which no file stands.
///
/// Expected behavior:
/// - the project is rooted at `src`, inferred and not passed over, and drops `src`, judged by `src/gone`;
/// - the one root is `src`, inferred.
#[test]
fn a_project_whose_one_root_is_dropped_by_its_path_judged_is_rooted_where_inferred() {
    let files = ["src/app.py"];

    let (rooted, lost, listed) = top_of(&files, vec![by("src", "src/gone")]);

    assert_eq!(
        rooted,
        Rooted::Inferred {
            root: "src".to_owned(),
            dropped: vec![by("src", "src/gone")],
        }
    );
    assert_eq!(lost, [dropped("src", "src/gone")]);
    assert_eq!(listed, [root("src", Source::Inferred)]);
}
