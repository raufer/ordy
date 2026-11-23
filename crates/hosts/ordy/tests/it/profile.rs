// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program over a working tree: `ordy profile` of a repository that `git` made, read by the engine that the program composes.
//!
//! Each test makes its repository in a folder of its own under cargo's
//! folder for a test's files, as a user whose home the test made beside
//! it; `git` and the program run with no variable of the caller's but
//! `PATH`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use formats::{Listed, Outcome, Profile};

/// The files of the shop, each with its text: a project's `pyproject.toml`; a package whose `invoice.py` and `ledger.py` import each other; `app.py`, which imports a module that the package does not hold; a test, which imports `app`; and a file that the grammar refuses.
const SHOP: [(&str, &str); 7] = [
    ("pyproject.toml", "[project]\nname = \"shop\"\n"),
    ("billing/__init__.py", ""),
    ("billing/invoice.py", "import billing.ledger\n"),
    ("billing/ledger.py", "import billing.invoice\n"),
    ("app.py", "import billing.missing\n"),
    ("tests/test_app.py", "import app\n"),
    ("broken.py", "def (\n"),
];

/// Returns a folder named `name` under cargo's folder for this crate's test files, and a home beside it, each made empty.
fn fresh(name: &str) -> std::io::Result<(PathBuf, PathBuf)> {
    let room = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let (folder, home) = (room.join(name), room.join(format!("{name}.home")));
    for made in [&folder, &home] {
        if made.exists() {
            std::fs::remove_dir_all(made)?;
        }
        std::fs::create_dir_all(made)?;
    }
    Ok((folder, home))
}

/// Runs `program` with `words` in `folder`, as the user whose home is `home`, with no other variable but the caller's `PATH` and none of the machine's configuration of `git`.
fn ran(program: &str, words: &[&str], folder: &Path, home: &Path) -> std::io::Result<Output> {
    Command::new(program)
        .args(words)
        .current_dir(folder)
        .env_clear()
        .env("HOME", home)
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdin(Stdio::null())
        .output()
}

/// Returns the profile that `printed` carries as its one line, or what it printed when it carries none.
fn profiled(printed: &Output) -> Result<Profile, String> {
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let output = formats::Output::read(&line).map_err(|_| line.clone())?;
    match output.outcome() {
        Outcome::Result { result, .. } => Profile::read(result).map_err(|_| line),
        Outcome::Refusal { .. } => Err(line),
    }
}

/// The program profiles the working tree of a repository, asked of its top by its path or as the folder that the program runs in.
///
/// Scenario: in a folder of its own, `git init` makes a repository that holds the shop's seven files, none of them recorded, and a link `venv` to a folder that is not there. The program is run as the user whose home the test made: in the home, and asked `profile` of the shop's folder by its whole path; then in the shop's folder, and asked `profile` with no folder.
///
/// Expected behavior:
/// - the repository is made;
/// - each run exits `0` and prints one line, ended by its line feed, that carries a profile;
/// - the two profiles are the same;
/// - the profile is of the files as they stand, and holds 5 source files and 1 test file;
/// - its one cycle holds `billing/invoice.py` and `billing/ledger.py`;
/// - the file not admitted is `broken.py`, no file is capped, and one import is missing;
/// - the link `venv` is left out, and nothing else;
/// - the one statement of roots that was not read is `pyproject.toml`.
#[test]
fn the_program_profiles_the_working_tree_of_a_repository() {
    let (shop, home) = fresh("profile-shop").unwrap();
    for (path, text) in SHOP {
        let file = shop.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    std::os::unix::fs::symlink("/nowhere/env", shop.join("venv")).unwrap();
    let made = ran("git", &["init", "--quiet"], &shop, &home).unwrap();
    let program = env!("CARGO_BIN_EXE_ordy");

    let by_path = ran(program, &["profile", shop.to_str().unwrap()], &home, &home).unwrap();
    let here = ran(program, &["profile"], &shop, &home).unwrap();

    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    for printed in [&by_path, &here] {
        assert_eq!(printed.status.code(), Some(0));
        let line = String::from_utf8_lossy(&printed.stdout);
        assert_eq!(line.find('\n'), Some(line.len() - 1), "{line}");
    }
    let profile = profiled(&by_path).unwrap();
    assert_eq!(profiled(&here), Ok(profile.clone()));
    assert_eq!(profile.revision, formats::Revision::Working);
    assert_eq!((profile.files.source, profile.files.test), (5, 1));
    let largest = profile.cycles.largest.as_ref().map(Listed::files);
    let cycle = [
        "billing/invoice.py".to_owned(),
        "billing/ledger.py".to_owned(),
    ];
    assert_eq!((profile.cycles.count, largest), (1, Some(&cycle[..])));
    assert_eq!(profile.unread.not_admitted.files(), ["broken.py"]);
    assert_eq!(profile.unread.capped.total(), 0);
    assert_eq!(profile.unread.missing_imports, 1);
    let left_out = &profile.unread.left_out;
    assert_eq!(left_out.links.files(), ["venv"]);
    assert_eq!((left_out.nested.total(), left_out.not_text.total()), (0, 0));
    assert_eq!(profile.unread.stated_roots.files(), ["pyproject.toml"]);
}
