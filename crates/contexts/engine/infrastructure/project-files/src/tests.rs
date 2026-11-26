// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a file is invalid, as the reader says it.

use ports::{Empty, Projects, Reading};

use crate::ProjectFiles;

/// Returns why the file of `text`, of the project at `p`, is invalid, or what it states otherwise.
fn why(text: &[u8]) -> Result<String, Reading> {
    match ProjectFiles.reading("p", text, &[]) {
        Reading::Invalid(why) => Ok(why),
        reading @ (Reading::Roots(..) | Reading::Nothing | Reading::NotRead) => Err(reading),
    }
}

/// An invalid file says why, in the reader's words: its bytes, its TOML, the key of another kind, or the folder that it names.
///
/// Scenario: the files of a project at `p` are read: bytes whose fourth byte is `0xff`; a table that is not closed; a backend that is a number; a `module-root` of `uv_build` that is a date and one that is a list; a `packages` of poetry-core whose `from` is a boolean; a `module-root` of `../../x`, above the tree's top, and of `/x`.
///
/// Expected behavior:
/// - the first is not UTF-8 from its byte at offset 3;
/// - the second is no TOML, in the words of the reader of TOML;
/// - the backend, the two `module-root`s and the `from` each hold a value of another kind than is read, named by its keys;
/// - `../../x` is above the tree's top, and `/x` is named from the system's root.
#[test]
fn an_invalid_file_says_why() {
    let uv = |root: &str| {
        format!(
            "[build-system]\nbuild-backend = \"uv_build\"\n[tool.uv.build-backend]\nmodule-root = {root}\n"
        )
    };

    let not_utf_8 = why(b"[a]\xff");
    let not_toml = why(b"[project\n");
    let backend = why(b"[build-system]\nbuild-backend = 3\n");
    let date = why(uv("2024-01-01").as_bytes());
    let listed = why(uv("[\"src\"]").as_bytes());
    let from = why(b"[build-system]\nbuild-backend = \"poetry.core.masonry.api\"\n[tool.poetry]\npackages = [{include = \"x\", from = true}]\n");
    let above = why(uv("\"../../x\"").as_bytes());
    let rooted = why(uv("\"/x\"").as_bytes());

    assert_eq!(
        not_utf_8,
        Ok("the file is not UTF-8 from its byte at offset 3".to_owned())
    );
    assert!(
        not_toml
            .as_ref()
            .is_ok_and(|why| why.starts_with("the file is no TOML: ")),
        "{not_toml:?}"
    );
    let kind = |keys: &str| {
        Ok(format!(
            "`{keys}` holds a value of another kind than is read"
        ))
    };
    assert_eq!(backend, kind("build-system.build-backend"));
    assert_eq!(date, kind("tool.uv.build-backend.module-root"));
    assert_eq!(listed, kind("tool.uv.build-backend.module-root"));
    assert_eq!(from, kind("tool.poetry.packages.from"));
    assert_eq!(
        above,
        Ok("the folder `../../x` is above the tree's top".to_owned())
    );
    assert_eq!(
        rooted,
        Ok("the folder `/x` is named from the system's root".to_owned())
    );
}

/// An invalid file for a table on the way, or for what hatchling refuses, says why in the reader's words.
///
/// Scenario: the files of a project at the tree's top are read, beside a module `x.py`: a `build-system` that is a text; a file of hatchling whose `tool.hatch` is a number; one whose wheel's `packages` names the empty text; and one whose wheel's `packages` names `..`, above the top.
///
/// Expected behavior:
/// - `build-system` and `tool.hatch` each hold a value of another kind than is read, named by its keys;
/// - the wheel's `packages` holds an empty text, which hatchling refuses;
/// - the folder `..` is above the tree's top.
#[test]
fn an_invalid_file_for_a_table_on_the_way_or_for_hatchling_says_why() {
    let paths = vec!["x.py".to_owned()];
    let why = |text: &str| match ProjectFiles.reading(".", text.as_bytes(), &paths) {
        Reading::Invalid(why) => Ok(why),
        reading @ (Reading::Roots(..) | Reading::Nothing | Reading::NotRead) => Err(reading),
    };
    let hatch = |tail: &str| format!("[build-system]\nbuild-backend = \"hatchling.build\"\n{tail}");

    let system = why("build-system = \"setuptools\"\n");
    let tool = why(&hatch("[tool]\nhatch = 1\n"));
    let empty = why(&hatch(
        "[tool.hatch.build.targets.wheel]\npackages = [\"\"]\n",
    ));
    let top = why(&hatch(
        "[tool.hatch.build.targets.wheel]\npackages = [\"..\"]\n",
    ));

    let kind = |keys: &str| {
        Ok(format!(
            "`{keys}` holds a value of another kind than is read"
        ))
    };
    assert_eq!(system, kind("build-system"));
    assert_eq!(tool, kind("tool.hatch"));
    assert_eq!(
        empty,
        Ok("`tool.hatch.build.targets.wheel.packages` holds an empty text, which hatchling refuses".to_owned())
    );
    assert_eq!(
        top,
        Ok("the folder `..` is above the tree's top".to_owned())
    );
}

/// A package of hatchling is read by the files under it whose name ends in `.py` and holds at least one character before it: one that holds a file named `.py` alone states no folder.
///
/// Scenario: a project at the tree's top of hatchling whose wheel's `packages` names `pkg` is read twice: beside `pkg/.py` and `pyproject.toml` alone, and beside `pkg/a.py` and `pyproject.toml`.
///
/// Expected behavior:
/// - beside `pkg/.py` alone, the file is of a form that is not read: none of the packages that it names holds a file of the codebase;
/// - beside `pkg/a.py`, it states the top, by a key whose build skips a folder under which no file stands.
#[test]
fn a_package_of_hatchling_that_holds_a_file_named_py_alone_states_no_folder() {
    let file = b"[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"pkg\"]\n";
    let beside = |module: &str| vec![module.to_owned(), "pyproject.toml".to_owned()];

    let alone = ProjectFiles.reading(".", file, &beside("pkg/.py"));
    let named = ProjectFiles.reading(".", file, &beside("pkg/a.py"));

    assert_eq!(alone, Reading::NotRead);
    assert_eq!(named, Reading::Roots(vec![".".to_owned()], Empty::Dropped));
}
