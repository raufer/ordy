// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program over the files of a repository's projects: each project's `pyproject.toml` read for the roots that it states, a form that is not read named, and a file that states a root holding no file, or that cannot be read, refusing the codebase.

use std::path::Path;
use std::process::Output;

use formats::{Listed, Outcome};

use crate::profile::{fresh, placed, profiled, ran};

/// Makes a repository at `folder` that holds each of `files`, none recorded, as the user whose home is `home`; returns whether `git` made it.
pub(crate) fn repository(
    folder: &Path,
    home: &Path,
    files: &[(&str, &str)],
) -> std::io::Result<bool> {
    for (name, text) in files {
        placed(folder, name, text)?;
    }
    let made = ran("git", &["init", "--quiet"], folder, &[("HOME", home)])?;
    Ok(made.status.success())
}

/// A refusal as a test reads it: its reason, its details, and the status of the process.
type Refused = (String, Vec<(String, String)>, Option<i32>);

/// The first repository's files: a project of hatchling whose package is `src` itself, two of its modules that import each other, and a project of a backend that is not read.
const STATED: [(&str, &str); 5] = [
    (
        "pyproject.toml",
        "[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"src\"]\n",
    ),
    ("src/__init__.py", ""),
    ("src/a.py", "import src.b\n"),
    ("src/b.py", "import src.a\n"),
    (
        "tools/pyproject.toml",
        "[build-system]\nbuild-backend = \"maturin\"\n",
    ),
];

/// The second repository's files: a project of `uv_build` whose root `lib` holds no file.
pub(crate) const ROOTLESS: [(&str, &str); 2] = [
    (
        "pyproject.toml",
        "[build-system]\nbuild-backend = \"uv_build\"\n[tool.uv.build-backend]\nmodule-root = \"lib\"\n",
    ),
    ("app.py", ""),
];

/// Returns the reason that the line of `printed` refuses with, and its exit, or what it printed when it carries no refusal.
fn refused(printed: &Output) -> Result<Refused, String> {
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let output = formats::Output::read(&line).map_err(|_| line.clone())?;
    match output.outcome() {
        Outcome::Refusal { refusal, .. } => Ok((
            refusal.reason().to_owned(),
            refusal
                .details()
                .iter()
                .map(|(key, value)| (key.clone(), value.as_str().unwrap_or_default().to_owned()))
                .collect(),
            printed.status.code(),
        )),
        Outcome::Result { .. } => Err(line),
    }
}

/// The program reads each project's file for its roots: the folders that it states are roots, a form that is not read is named, and a file that states a root holding no file, or that cannot be read, refuses the codebase.
///
/// Scenario: three repositories that `git init` made. The first holds a project of hatchling whose `packages` names `src`, the package itself, whose `src/a.py` imports `src.b` and `src/b.py` imports `src.a`; and the project `tools`, whose backend is `maturin`. The second's project is of `uv_build` and names the `module-root` `lib`, which holds no file. The third's `pyproject.toml` is no TOML. The program is asked `profile` of each by its path.
///
/// Expected behavior:
/// - the three repositories are made;
/// - the first exits `0`: its one cycle holds `src/a.py` and `src/b.py`, under the root that its file states, and the one statement of roots not read is `tools/pyproject.toml`;
/// - the second is refused `unknown_root`, with the folder as it was asked, the root `lib` and its source `pyproject.toml`, and exits `3`;
/// - the third is refused `unreadable_project`, with the project `pyproject.toml`, and exits `6`.
#[test]
fn the_program_reads_each_project_s_file_for_its_roots() {
    let (room, home) = fresh("projects").unwrap();
    let (stated, rootless, broken) = (
        room.join("stated"),
        room.join("rootless"),
        room.join("broken"),
    );
    let made = [
        repository(&stated, &home, &STATED).unwrap(),
        repository(&rootless, &home, &ROOTLESS).unwrap(),
        repository(
            &broken,
            &home,
            &[("pyproject.toml", "[project\n"), ("app.py", "")],
        )
        .unwrap(),
    ];
    let ask = |folder: &Path| {
        let words = ["profile", folder.to_str().unwrap()];
        ran(
            env!("CARGO_BIN_EXE_ordy"),
            &words,
            &home,
            &[("HOME", home.as_path())],
        )
        .unwrap()
    };

    let read = ask(&stated);
    let unknown = refused(&ask(&rootless));
    let unread = refused(&ask(&broken));

    assert_eq!(made, [true, true, true]);
    assert_eq!(read.status.code(), Some(0));
    let profile = profiled(&read).unwrap();
    let largest = profile.cycles.largest.as_ref().map(Listed::files);
    let cycle = ["src/a.py".to_owned(), "src/b.py".to_owned()];
    assert_eq!((profile.cycles.count, largest), (1, Some(&cycle[..])));
    assert_eq!(
        profile.unread.stated_roots.files(),
        ["tools/pyproject.toml"]
    );
    let pairs = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    };
    assert_eq!(
        unknown,
        Ok((
            "unknown_root".to_owned(),
            pairs(&[
                ("folder", rootless.to_str().unwrap()),
                ("root", "lib"),
                ("source", "pyproject.toml")
            ]),
            Some(3)
        ))
    );
    let (reason, details, exit) = unread.unwrap();
    assert_eq!((reason.as_str(), exit), ("unreadable_project", Some(6)));
    assert_eq!(
        details[1],
        ("project".to_owned(), "pyproject.toml".to_owned())
    );
}
