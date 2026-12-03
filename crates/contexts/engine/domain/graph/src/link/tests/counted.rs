// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lookups held to asking few questions of the order on a tree whose orders no program could go over: a name that passes through a package of many `__init__.py` (2.36, 2.57 and 2.59 of `docs/spec/graph.md`).

use super::super::lookup::Lookup;
use super::super::order::{NOTHING, counted};
use super::super::walk::Lookups;
use super::super::{Codebase, IMPORT_STATEMENT, LazyMode, PARENT_PACKAGE, Written, link};
use super::{defines, from, loaded, may, module, says, stated, sure};
use crate::{Graph, Head, Kind};

/// A name that passes through a package of 112 `__init__.py` is read with a few hundred questions of the order, and no order is gone over.
///
/// Scenario: A codebase of 112 projects is made, each of one root that holds a package `air` whose `__init__.py` binds `__path__`. Three of them hold a package `air.providers` that binds it too, and the first of those its module `x`. A file of a fourth project holds `import air.providers.x`, with no root given. The first project also holds a regular package `air.providers.reg`, whose file binds `y` and holds `import air.providers.reg.y`, beside the module `y`; and a file of a fifth project holds `from air.providers.reg import y`, so that whether the package's file loads the module is asked of a way that came through every `__init__.py` above it. The questions that the lookups put of the order, one for each way and each holder that it is asked to take first, are counted: while the name is read with that file's own project first, up to the prefix at which it passes through a package of several `__init__.py`; while it is read with the projects in any order, the ways that are alike as one and then each apart; and while the whole codebase is linked.
///
/// Expected behavior:
/// - with the file's own project first the name passes at its first part, after 112 questions: one for each `__init__.py` of `air`;
/// - with the projects in any order it is read with 439 more: 112 for `air`, and three for each of the 109 ways whose `__init__.py` of `air` stands beside no `air.providers`;
/// - the ways are 330 where each is kept apart, one for each of the three `__init__.py` of both packages that may run first and three for each of the 109 others, and one where those that are alike are one, which gives the module;
/// - the file has a possible edge by a parent package to each of the 112 `__init__.py` of `air` and of the three of `air.providers`, and a certain edge by an import statement to the module;
/// - the file of the fifth project names the module `y` for certain, with the regular package's file on the way for certain;
/// - linking the whole codebase, each file's module name and every name that gives something among it, puts fewer than 30,000 questions, where the projects stand in more than 10 to the 182 orders: the one way that the ways to the regular package are made is asked on the orders that the name was read on, and not once more for each of the 330 things that those ways assume.
#[test]
fn a_name_through_a_package_of_many_init_files_is_read_with_few_questions_of_the_order() {
    let folder = |at: usize| format!("p{at:03}");
    let extending = || says(vec![], vec![defines("__path__", &[])]);
    let mut files = Vec::new();
    for at in 0..112 {
        files.push((format!("{}/air/__init__.py", folder(at)), extending()));
    }
    for at in 0..3 {
        let init = format!("{}/air/providers/__init__.py", folder(at));
        files.push((init, extending()));
    }
    files.push(("p000/air/providers/x.py".to_owned(), says(vec![], vec![])));
    let asks = says(vec![module("air.providers.x")], vec![]);
    files.push(("p005/u.py".to_owned(), asks));
    let regular = says(vec![module("air.providers.reg.y")], vec![defines("y", &[])]);
    files.push(("p000/air/providers/reg/__init__.py".to_owned(), regular));
    files.push((
        "p000/air/providers/reg/y.py".to_owned(),
        says(vec![], vec![]),
    ));
    let through = says(vec![from("air.providers.reg", "y")], vec![]);
    files.push(("p006/v.py".to_owned(), through));
    let folders: Vec<String> = (0..112).map(folder).collect();
    let roots: Vec<[&str; 1]> = folders.iter().map(|name| [name.as_str()]).collect();
    let projects: Vec<(&str, &[&str])> = folders
        .iter()
        .zip(&roots)
        .map(|(name, roots)| (name.as_str(), roots.as_slice()))
        .collect();
    let found = stated(&projects);
    let mut written = Vec::new();
    for (path, facts) in &files {
        written.push(Written {
            path,
            kind: Kind::Source,
            facts,
        });
    }
    let codebase = Codebase {
        files: written,
        found: &found,
        lazy: LazyMode::Normal,
    };
    let (index, orders) = Lookup::of(&codebase);
    let mut lookups = Lookups::new(&index, orders);
    counted::taken();

    let own_first = lookups.imported_own_first(5, NOTHING, "air.providers.x", None);
    let of_the_own_first = counted::taken();
    let as_one = lookups.look_up(None, NOTHING, "air.providers.x");
    let in_any_order = counted::taken();
    let apart = lookups.each_way(None, NOTHING, "air.providers.x");
    counted::taken();
    let snapshot = link(&codebase).unwrap().freeze().unwrap();
    let of_the_codebase = counted::taken();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    assert_eq!((own_first.is_none(), of_the_own_first), (true, 112));
    assert_eq!(in_any_order, 112 + 109 * 3);
    let x = index.first("p000/air/providers/x.py");
    let ways = lookups.ways(as_one);
    assert_eq!((lookups.ways(apart).len(), ways.len()), (330, 1));
    assert!(ways.iter().all(|way| way.gives() == x));
    let edges = loaded(&graph, "p005/u.py");
    let air = (0..112).map(|at| format!("{}/air/__init__.py", folder(at)));
    let providers = (0..3).map(|at| format!("{}/air/providers/__init__.py", folder(at)));
    let inits: Vec<String> = air.chain(providers).collect();
    let mut expected: Vec<_> = inits.iter().map(|init| may(init, PARENT_PACKAGE)).collect();
    expected.push(sure("p000/air/providers/x.py", IMPORT_STATEMENT));
    expected.sort_unstable();
    assert_eq!(edges, expected);
    let through = loaded(&graph, "p006/v.py");
    assert!(through.contains(&sure("p000/air/providers/reg/__init__.py", PARENT_PACKAGE)));
    assert!(through.contains(&sure("p000/air/providers/reg/y.py", IMPORT_STATEMENT)));
    assert!(of_the_codebase < 30_000, "{of_the_codebase}");
}

/// A package that every project lists among its roots is walked once for them all, and not once for each project.
///
/// Scenario: A codebase of six projects is made beside the top. Each project `proj/pN` states three roots: its own `src`, which holds a package `appN` with a `main.py`, and the two shared folders `shared/s0` and `shared/s1`, each of which holds a package `company` whose `__init__.py` binds `__path__`, and under it ten packages `libN`, each with a module `m.py`. Each `main.py` holds `import company.lib0.m`. The whole codebase is linked, and the names that the walk of the names goes below are counted: one for each name that it keeps to read what stands under it.
///
/// Expected behavior:
/// - each `main.py` loads `shared/s0/company/lib0/m.py` for certain;
/// - the walk goes below fewer than 150 names: the 40 names under the shared package, met again under the one folder that each is on every order, are not walked again for each of the six projects, which would be more than 300.
#[test]
fn a_package_that_every_project_lists_is_walked_once_for_them_all() {
    let empty = || says(vec![], vec![]);
    let extending = || says(vec![], vec![defines("__path__", &[])]);
    let mut files = Vec::new();
    for shared in 0..2 {
        let company = format!("shared/s{shared}/company");
        files.push((format!("{company}/__init__.py"), extending()));
        for lib in 0..10 {
            let folder = format!("{company}/lib{}", shared * 10 + lib);
            files.push((format!("{folder}/__init__.py"), empty()));
            files.push((format!("{folder}/m.py"), empty()));
        }
    }
    for at in 0..6 {
        let app = format!("proj/p{at}/src/app{at}");
        let main = says(vec![module("company.lib0.m")], vec![]);
        files.push((format!("{app}/__init__.py"), empty()));
        files.push((format!("{app}/main.py"), main));
    }
    let folders: Vec<String> = (0..6).map(|at| format!("proj/p{at}")).collect();
    let sources: Vec<String> = folders
        .iter()
        .map(|folder| format!("{folder}/src"))
        .collect();
    let roots: Vec<[&str; 3]> = sources
        .iter()
        .map(|source| [source.as_str(), "shared/s0", "shared/s1"])
        .collect();
    let mut projects: Vec<(&str, &[&str])> = vec![(".", &["."])];
    let stating = folders.iter().zip(&roots);
    projects.extend(stating.map(|(folder, roots)| (folder.as_str(), roots.as_slice())));
    let found = stated(&projects);
    let mut written = Vec::new();
    for (path, facts) in &files {
        written.push(Written {
            path,
            kind: Kind::Source,
            facts,
        });
    }
    let codebase = Codebase {
        files: written,
        found: &found,
        lazy: LazyMode::Normal,
    };
    counted::walked();

    let snapshot = link(&codebase).unwrap().freeze().unwrap();
    let of_the_shared = counted::walked();

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    for at in 0..6 {
        let edges = loaded(&graph, &format!("proj/p{at}/src/app{at}/main.py"));
        let module = sure("shared/s0/company/lib0/m.py", IMPORT_STATEMENT);
        assert!(edges.contains(&module), "{at}");
    }
    assert!(of_the_shared < 150, "{of_the_shared}");
}
