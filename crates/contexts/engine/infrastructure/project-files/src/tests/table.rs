// SPDX-License-Identifier: MIT OR Apache-2.0
//! The keys of a TOML file's table, as a configuration is read for them: in the order in which the file writes them.

use ports::Projects;

use crate::ProjectFiles;

/// Returns the keys that the file of `text` holds at `at`.
fn keys(text: &str, at: &[&str]) -> Result<Option<Vec<String>>, String> {
    ProjectFiles.keys(text.as_bytes(), at)
}

/// Returns `names` as owned keys.
fn held(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// The keys of a table are given in the order in which the file writes them, whatever the order of their names, and a table that stands nowhere is none.
///
/// Scenario: a file writes `zeta = 1`, then `alpha = 2`, then a table `[middle]` holding `b` and `a`; its top is asked, then `middle`, then `absent`, then `zeta`, a key whose value is no table; an empty file's top is asked; and a `pyproject.toml` that writes `[tool.ordy]` holding `"quoted key"` then `plain`, after `[tool.other]`, is asked at `tool` and `ordy`, and one with only `[tool.other]`.
///
/// Expected behavior:
/// - the top's keys are `zeta`, `alpha` and `middle`, as written, not as sorted;
/// - `middle`'s are `b` and `a`;
/// - `absent` and `zeta` hold no table, and are none;
/// - the empty file's top holds no key;
/// - `[tool.ordy]`'s keys are `quoted key`, its name as TOML gives it, and `plain`; the file with no such table gives none.
#[test]
fn the_keys_of_a_table_are_given_in_the_file_s_order() {
    let file = "zeta = 1\nalpha = 2\n[middle]\nb = 1\na = 2\n";
    let project = "[tool.other]\nx = 1\n[tool.ordy]\n\"quoted key\" = 1\nplain = true\n";

    let top = keys(file, &[]);

    assert_eq!(top, Ok(Some(held(&["zeta", "alpha", "middle"]))));
    assert_eq!(keys(file, &["middle"]), Ok(Some(held(&["b", "a"]))));
    assert_eq!(keys(file, &["absent"]), Ok(None));
    assert_eq!(keys(file, &["zeta"]), Ok(None));
    assert_eq!(keys("", &[]), Ok(Some(held(&[]))));
    assert_eq!(
        keys(project, &["tool", "ordy"]),
        Ok(Some(held(&["quoted key", "plain"])))
    );
    assert_eq!(keys("[tool.other]\nx = 1\n", &["tool", "ordy"]), Ok(None));
}

/// A file that is not UTF-8 or no TOML is refused with why, as a project's file is.
///
/// Scenario: the keys of the top are asked of bytes whose fourth byte is `0xff`, and of a file that writes `[open`.
///
/// Expected behavior:
/// - the first is not UTF-8 from its byte at offset 3;
/// - the second is no TOML, in the words of the reader of TOML.
#[test]
fn a_file_that_is_not_utf_8_or_no_toml_is_refused_with_why() {
    let bytes = ProjectFiles.keys(b"a =\xff", &[]);
    let open = keys("[open", &[]);

    assert_eq!(
        bytes,
        Err("the file is not UTF-8 from its byte at offset 3".to_owned())
    );
    assert!(
        open.as_ref()
            .is_err_and(|why| why.starts_with("the file is no TOML: ")),
        "{open:?}"
    );
}
