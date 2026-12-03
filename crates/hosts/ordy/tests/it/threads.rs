// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program on a repository read on as many threads as its variable asks for: the same line on each.

use std::path::Path;

use crate::profile::{fresh, placed, profiled, ran};

/// The program prints the same line however many threads its variable asks for, and whatever the variable holds.
///
/// Scenario: in a folder of its own, `git init` makes a repository of 120 files in four packages, each importing the next file and a module of the standard library, one that the grammar refuses, a project's file and a link to the first file of a package. The program is run as the user whose home the test made, asked `profile` of the repository: with no `ORDY_THREADS`, and with it set to `1`, `2`, `8`, `0` and `many`.
///
/// Expected behavior:
/// - the repository is made;
/// - each run exits `0` and prints a line that carries a profile of 122 source files, no test file, and one file through the link: the 120 of the packages, the one that the grammar refuses, and the link's;
/// - each prints the same line, byte for byte, as the run with no `ORDY_THREADS`.
#[test]
fn the_program_prints_the_same_line_however_many_threads_its_variable_asks_for() {
    let (top, home) = fresh("threads").unwrap();
    for file in 0..120 {
        let text = format!(
            "import os\nimport pkg{}.m{}\n",
            (file + 1) % 4,
            (file + 1) % 120
        );
        placed(&top, &format!("pkg{}/m{file}.py", file % 4), &text).unwrap();
    }
    placed(&top, "broken.py", "def (\n").unwrap();
    placed(&top, "pyproject.toml", "[project]\nname = \"many\"\n").unwrap();
    std::os::unix::fs::symlink("pkg0/m0.py", top.join("alias.py")).unwrap();
    let made = ran(
        "git",
        &["init", "--quiet"],
        &top,
        &[("HOME", home.as_path())],
    )
    .unwrap();
    let program = env!("CARGO_BIN_EXE_ordy");
    let profile = |threads: Option<&str>| {
        let mut variables = vec![("HOME", home.as_path())];
        variables.extend(threads.map(|threads| ("ORDY_THREADS", Path::new(threads))));
        ran(program, &["profile"], &top, &variables).unwrap()
    };

    let unset = profile(None);
    let set = ["1", "2", "8", "0", "many"].map(|threads| profile(Some(threads)));

    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    assert_eq!(unset.status.code(), Some(0));
    let read = profiled(&unset).unwrap();
    assert_eq!(
        (read.files.source, read.files.test, read.files.through_links),
        (122, 0, 1)
    );
    for printed in &set {
        assert_eq!(printed.status.code(), Some(0));
        assert_eq!(
            String::from_utf8_lossy(&printed.stdout),
            String::from_utf8_lossy(&unset.stdout)
        );
    }
}
