// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a file is invalid, as the reader says it.

use ports::{Beside, Projects, Reading, StatedRoot};

use crate::ProjectFiles;

/// Returns why the file of `text`, of the project at `p`, is invalid, or what it states otherwise.
fn why(text: &[u8]) -> Result<String, Reading> {
    match ProjectFiles.reading("p", text, &[], &[]) {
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

/// An invalid file for a table on the way, or for an empty text among hatchling's folders, says why in the reader's words.
///
/// Scenario: the files of a project at the tree's top are read, beside a module `x.py`: a `build-system` that is a text; a file of hatchling whose `tool.hatch` is a number; one whose wheel's `packages` names the empty text; and one whose wheel's `packages` names `..`, above the top.
///
/// Expected behavior:
/// - `build-system` and `tool.hatch` each hold a value of another kind than is read, named by its keys;
/// - the wheel's `packages` holds an empty text;
/// - the folder `..` is above the tree's top.
#[test]
fn an_invalid_file_for_a_table_on_the_way_or_for_hatchling_says_why() {
    let paths = vec!["x.py".to_owned()];
    let why = |text: &str| match ProjectFiles.reading(".", text.as_bytes(), &paths, &[]) {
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
        Ok("`tool.hatch.build.targets.wheel.packages` holds an empty text".to_owned())
    );
    assert_eq!(
        top,
        Ok("the folder `..` is above the tree's top".to_owned())
    );
}

/// A package of hatchling states the folder above it, with the package as the path judged for it, whatever stands at its path: the reader asks nothing of the tree for it.
///
/// Scenario: a project at the tree's top of hatchling whose wheel's `packages` names `pkg` and `data/assets` is read four times: in a tree of no file; beside `pkg/.py`, a file named `.py` alone; beside `pkg/a.py` and `data/assets/x.json`; and beside `data/tool.py`.
///
/// Expected behavior:
/// - each of the four states the top, judged by `pkg`, and then `data`, judged by `data/assets`: a package that holds no file of the codebase, and one that is not there, state the folder above them as a package that holds a module does, and the reader judges none.
#[test]
fn a_package_of_hatchling_states_the_folder_above_it_whatever_it_holds() {
    let file = b"[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"pkg\", \"data/assets\"]\n";
    let trees: [&[&str]; 4] = [
        &[],
        &["pkg/.py"],
        &["pkg/a.py", "data/assets/x.json"],
        &["data/tool.py"],
    ];

    let readings = trees.map(|files| {
        let paths: Vec<String> = files.iter().map(|path| (*path).to_owned()).collect();
        ProjectFiles.reading(".", file, &paths, &[])
    });

    let by = |root: &str, judged: &str| StatedRoot {
        root: root.to_owned(),
        judged: judged.to_owned(),
    };
    let stated = Reading::Roots(vec![by(".", "pkg"), by("data", "data/assets")]);
    assert_eq!(
        readings,
        [stated.clone(), stated.clone(), stated.clone(), stated]
    );
}

/// One of setuptools' own two files beside a project's file, as a file or as a link, makes a file of setuptools of a form that is not read, and changes no other backend's reading: a link is no file to them.
///
/// Scenario: three files at the tree's top are each read five times, with, beside the file: nothing; the file `setup.py`, which is then a path of the tree too; the link `setup.py`; the file `setup.cfg`, a path of the tree too; and the link `setup.cfg`. The files are one of setuptools whose `where` is `src`; one of hatchling whose `packages` names `tools`; and one of flit-core whose module is `setup`.
///
/// Expected behavior:
/// - setuptools' states `src`, judged by itself, with nothing beside it, and is of a form that is not read beside each of the four;
/// - hatchling's states the top, judged by `tools`, beside each of the five;
/// - flit-core's states the top beside the file `setup.py`, which is its module, and is of a form that is not read beside the four others, its module standing nowhere: the link `setup.py` is no file of the tree.
#[test]
fn setuptools_own_files_beside_a_project_s_file_change_its_reading_alone() {
    let setuptools = "[build-system]\nbuild-backend = \"setuptools.build_meta\"\n[tool.setuptools.packages.find]\nwhere = [\"src\"]\n";
    let hatchling = "[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"tools\"]\n";
    let flit = "[build-system]\nbuild-backend = \"flit_core.buildapi\"\n[tool.flit.module]\nname = \"setup\"\n";
    let file = |name: &str| (vec![name.to_owned()], vec![Beside::File(name.to_owned())]);
    let link = |name: &str| (Vec::new(), vec![Beside::Link(name.to_owned())]);
    let around = [
        (Vec::new(), Vec::new()),
        file("setup.py"),
        link("setup.py"),
        file("setup.cfg"),
        link("setup.cfg"),
    ];
    let read = |text: &str| -> Vec<Reading> {
        around
            .iter()
            .map(|(paths, beside)| ProjectFiles.reading(".", text.as_bytes(), paths, beside))
            .collect()
    };

    let (by_setuptools, by_hatchling, by_flit) = (read(setuptools), read(hatchling), read(flit));

    let stating = |folder: &str| Reading::Roots(vec![StatedRoot::itself(folder)]);
    let through = |root: &str, judged: &str| {
        Reading::Roots(vec![StatedRoot {
            root: root.to_owned(),
            judged: judged.to_owned(),
        }])
    };
    let not_read = || Reading::NotRead;
    assert_eq!(
        by_setuptools,
        [
            stating("src"),
            not_read(),
            not_read(),
            not_read(),
            not_read()
        ]
    );
    assert_eq!(by_hatchling, vec![through(".", "tools"); 5]);
    assert_eq!(
        by_flit,
        [not_read(), stating("."), not_read(), not_read(), not_read()]
    );
}
