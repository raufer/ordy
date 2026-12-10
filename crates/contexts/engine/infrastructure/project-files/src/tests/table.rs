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
/// Scenario: a file writes `zeta = 1`, then `alpha = 2`, then a table `[middle]` holding `b` and `a`; its top is asked, then `middle`, then `absent`, then `zeta.inner`, under a key whose value is no table; an empty file's top is asked; and a `pyproject.toml` that writes `[tool.ordy]` holding `"quoted key"` then `plain`, after `[tool.other]`, is asked at `tool` and `ordy`, and one with only `[tool.other]`.
///
/// Expected behavior:
/// - the top's keys are `zeta`, `alpha` and `middle`, as written, not as sorted;
/// - `middle`'s are `b` and `a`;
/// - `absent` holds nothing, and `zeta.inner` stands under no table: each is none;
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
    assert_eq!(keys(file, &["zeta", "inner"]), Ok(None));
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

/// A value at the asked keys that is no table is refused, named by its shape, so that a configuration written in another shape is never read as none.
///
/// Scenario: `pyproject.toml`s that write `tool.ordy = 1`, `[[tool.ordy]]` holding `x = 1`, `tool.ordy = "on"` and `tool.ordy = []` are asked at `tool` and `ordy`; and a file that writes `zeta = 1` is asked at `zeta`.
///
/// Expected behavior:
/// - each is refused naming the keys and the shape: an integer, an array of tables, a string, an array; `zeta` an integer.
#[test]
fn a_value_at_the_asked_keys_that_is_no_table_is_refused_with_its_shape() {
    let at = ["tool", "ordy"];
    let refused = |keys: &str, shape: &str| Err(format!("`{keys}` is {shape}, not a table"));

    assert_eq!(
        keys("[tool]\nordy = 1\n", &at),
        refused("tool.ordy", "an integer")
    );
    assert_eq!(
        keys("[[tool.ordy]]\nx = 1\n", &at),
        refused("tool.ordy", "an array of tables")
    );
    assert_eq!(
        keys("tool.ordy = \"on\"\n", &at),
        refused("tool.ordy", "a string")
    );
    assert_eq!(
        keys("tool.ordy = []\n", &at),
        refused("tool.ordy", "an array")
    );
    assert_eq!(keys("zeta = 1\n", &["zeta"]), refused("zeta", "an integer"));
}
