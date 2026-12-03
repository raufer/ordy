// SPDX-License-Identifier: MIT OR Apache-2.0
//! The external packages of a working tree, each marked where its import root is of the standard library.

use ports::{
    MemoryCaches, MemoryFolders, MemoryParser, MemoryProjects, MemoryTree, Reading, Revision,
    StatedRoot, TreePath,
};

use super::importing;
use crate::build::Threads;
use crate::engine::{Asked, Building, Engine, Outside};

/// The engine marks each external package of a working tree whose import root is of the standard library, a package of the repository that stands under no root among them, and counts and orders them as it does unmarked.
///
/// Scenario: at `shop`, a project whose file states the root `src`. Under it, `src/app.py` imports `os`, `requests` and `code` in one statement, `src/jobs.py` imports `os`, and `src/old.py` imports `distutils` and `OS` in one statement. The repository also holds `lib/code/__init__.py`, a package `code` under no root, which no name of the codebase gives. The engine is asked the profile of `shop`.
///
/// Expected behavior:
/// - 3 statements name an external package;
/// - the packages are `os`, named by 2 statements and of the standard library; then, each named by 1, in the order of their names: `OS`, which is not, since its case differs; `code`, which is, though the repository holds a package of that name; `distutils`, which is; and `requests`, which is not.
#[test]
fn the_engine_marks_each_external_package_of_the_standard_library_and_keeps_their_order() {
    let files = [
        (
            "src/app.py",
            "import os, requests, code\n",
            importing(&["os", "requests", "code"]),
        ),
        ("src/jobs.py", "import os\n", importing(&["os"])),
        (
            "src/old.py",
            "import distutils, OS\n",
            importing(&["distutils", "OS"]),
        ),
        ("lib/code/__init__.py", "", importing(&[])),
    ];
    let mut tree = MemoryTree::new(Revision::Working)
        .with_file(TreePath::new("pyproject.toml").unwrap(), "[project]\n")
        .unwrap();
    let mut parser = MemoryParser::new(importing(&[]));
    for (path, bytes, facts) in files {
        tree = tree.with_file(TreePath::new(path).unwrap(), bytes).unwrap();
        parser = parser.with(bytes.as_bytes(), facts);
    }
    let outside = Outside {
        trees: MemoryFolders::new().with("shop", tree),
        parser,
        projects: MemoryProjects::new().with(
            b"[project]\n",
            Reading::Roots(vec![StatedRoot::itself("src")]),
        ),
        threads: Threads::ONE,
        caches: MemoryCaches::new(),
    };

    let profile = Building::new(outside).profile(&Asked::at("shop")).unwrap();

    let packages: Vec<(&str, u64, bool)> = profile
        .imports()
        .packages()
        .iter()
        .map(|package| {
            (
                package.name.as_str(),
                package.statements,
                package.standard_library,
            )
        })
        .collect();
    assert_eq!(profile.imports().external(), 3);
    assert_eq!(
        packages,
        [
            ("os", 2, true),
            ("OS", 1, false),
            ("code", 1, true),
            ("distutils", 1, true),
            ("requests", 1, false),
        ]
    );
}
