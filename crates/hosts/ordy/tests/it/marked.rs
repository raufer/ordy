// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program over a repository whose files import from Python's standard library and from elsewhere: each external package says which.

use formats::Package;

use crate::profile::{fresh, profiled, ran};
use crate::projects::repository;

/// The program marks each external package whose import root is of the standard library, by the name alone, and counts and orders the packages as it does unmarked.
///
/// Scenario: a repository that `git init` made, with no project's file. Its `app.py` holds three statements, `import os`, `import requests` and `from typing import Any`; its `jobs.py` holds `import os.path`. The program is asked `profile` of the repository.
///
/// Expected behavior:
/// - the repository is made, and the profile exits `0`;
/// - 4 statements name an external package;
/// - the packages are `os`, named by 2 statements and of the standard library; `requests`, named by 1 and not; and `typing`, named by 1 and of the standard library.
#[test]
fn the_program_marks_each_external_package_of_the_standard_library() {
    let (room, home) = fresh("marked").unwrap();
    let folder = room.join("shop");
    let files = [
        (
            "app.py",
            "import os\nimport requests\nfrom typing import Any\n",
        ),
        ("jobs.py", "import os.path\n"),
    ];
    let made = repository(&folder, &home, &files).unwrap();
    let words = [std::ffi::OsStr::new("profile"), folder.as_os_str()];
    let user = [("HOME", home.as_path())];

    let printed = ran(env!("CARGO_BIN_EXE_ordy"), &words, &home, &user).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(0));
    let profile = profiled(&printed).unwrap();
    let package = |name: &str, statements: u64, standard_library: bool| Package {
        name: name.to_owned(),
        statements,
        standard_library,
    };
    assert_eq!(profile.imports.external.statements, 4);
    assert_eq!(
        profile.imports.external.packages.items(),
        [
            package("os", 2, true),
            package("requests", 1, false),
            package("typing", 1, true),
        ]
    );
}

/// The program counts the packages of the standard library and the statements that name one, a statement that names two of them once.
///
/// Scenario: a repository that `git init` made, with no project's file. Its `app.py` holds four statements: `import os, sys`; `import os`; `import requests`; and `import json, requests`. The program is asked `profile` of the repository.
///
/// Expected behavior:
/// - the repository is made, and the profile exits `0`;
/// - 4 statements name an external package, and the packages are 4;
/// - 3 packages are of the standard library, `json`, `os` and `sys`;
/// - 3 statements name one of them: the first, the second and the fourth.
#[test]
fn the_program_counts_the_standard_library_s_packages_and_statements() {
    let (room, home) = fresh("counted").unwrap();
    let folder = room.join("shop");
    let files = [(
        "app.py",
        "import os, sys\nimport os\nimport requests\nimport json, requests\n",
    )];
    let made = repository(&folder, &home, &files).unwrap();
    let words = [std::ffi::OsStr::new("profile"), folder.as_os_str()];
    let user = [("HOME", home.as_path())];

    let printed = ran(env!("CARGO_BIN_EXE_ordy"), &words, &home, &user).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(0));
    let external = profiled(&printed).unwrap().imports.external;
    assert_eq!((external.statements, external.packages.total()), (4, 4));
    assert_eq!(external.standard_library.packages, 3);
    assert_eq!(external.standard_library.statements, 3);
}
