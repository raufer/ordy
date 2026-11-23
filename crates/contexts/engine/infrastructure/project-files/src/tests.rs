// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a file cannot be read, as the reader says it.

use ports::{Projects, Reading};

use crate::ProjectFiles;

/// Returns why the file of `text`, of the project at `p`, cannot be read, or what it states otherwise.
fn why(text: &[u8]) -> Result<String, Reading> {
    match ProjectFiles.reading("p", text, &[]) {
        Reading::Unread(why) => Ok(why),
        reading @ (Reading::Roots(_) | Reading::Nothing | Reading::NotRead) => Err(reading),
    }
}

/// A file that cannot be read says why, in the reader's words: its bytes, its TOML, the key of another kind, or the folder that it names.
///
/// Scenario: the files of a project at `p` are read: bytes whose fourth byte is `0xff`; a table that is not closed; a backend that is a number; a `module-root` of `uv_build` that is a date and one that is a list; a `packages` of poetry-core whose `from` is a boolean; a `module-root` of `../../x`, above the tree's top, and of `/x`.
///
/// Expected behavior:
/// - the first is not UTF-8 from its byte at offset 3;
/// - the second is no TOML, in the words of the reader of TOML;
/// - the backend, the two `module-root`s and the `from` each hold a value of another kind than is read, named by its keys;
/// - `../../x` is above the tree's top, and `/x` is named from the system's root.
#[test]
fn a_file_that_cannot_be_read_says_why() {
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
