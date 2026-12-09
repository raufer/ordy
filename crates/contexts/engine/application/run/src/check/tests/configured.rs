// SPDX-License-Identifier: MIT OR Apache-2.0
//! The configuration of a check at the top alone, its refusals, and the next action that the top's contracts allow (3.2 to 3.6 and 4.5 of `docs/spec/check.md`).

use ports::MemoryProjects;

use super::{Checking, FOLDER, engine, history, judged};
use crate::check::{Configured, Judged, Unjudged};

/// A package of one file, beside which each test sets its configuration.
const CODE: [(&str, &str); 2] = [("shop/__init__.py", ""), ("shop/a.py", "x = 1\n")];

/// The bytes of a `pyproject.toml` with an empty `[tool.ordy]`.
const TABLE: &str = "[tool.ordy]\n";

/// The bytes of a `pyproject.toml` with no `[tool.ordy]`.
const PROJECT: &str = "[project]\nname = \"shop\"\n";

/// Returns the engine over `CODE` with `files` beside it in the working tree and both commits, whose projects' keys `projects` reads.
fn with(files: &[(&'static str, &'static str)], projects: MemoryProjects) -> Checking {
    let mut code = CODE.to_vec();
    code.extend_from_slice(files);
    engine(&code, history(&code, &code), projects)
}

/// Returns the reader of projects that reads `ordy.toml` of `own` bytes with `keys` at its top, and the `pyproject.toml`s of `TABLE` and of `PROJECT` with no key under `[tool.ordy]`, and none there.
fn projects(own: &str, keys: Result<Option<Vec<String>>, String>) -> MemoryProjects {
    MemoryProjects::new()
        .with_keys(own.as_bytes(), &[], keys)
        .with_keys(TABLE.as_bytes(), &["tool", "ordy"], Ok(Some(Vec::new())))
        .with_keys(PROJECT.as_bytes(), &["tool", "ordy"], Ok(None))
}

/// Returns the configuration that a check read.
fn read(judged: Result<Judged, Unjudged>) -> Result<Option<Configured>, Unjudged> {
    judged.map(|judged| judged.configuration)
}

/// The configuration is `ordy.toml` or the table `[tool.ordy]` of `pyproject.toml` at the top; an empty one is read and the default rules hold as with none.
///
/// Scenario: the top holds an empty `ordy.toml`; then a `pyproject.toml` with an empty `[tool.ordy]`; then one with no such table; then neither. The check is asked of each.
///
/// Expected behavior:
/// - `ordy.toml` is read, with no table, and `pyproject.toml` with the table `tool.ordy`;
/// - with no such table, and with neither file, no configuration is read;
/// - each judges the two default rules.
#[test]
fn the_configuration_is_one_file_at_the_top_and_an_empty_one_is_read() {
    let own = with(&[("ordy.toml", "")], projects("", Ok(Some(Vec::new()))));
    let table = with(&[("pyproject.toml", TABLE)], projects("", Ok(None)));
    let project = with(&[("pyproject.toml", PROJECT)], projects("", Ok(None)));
    let neither = with(&[], projects("", Ok(None)));

    let configured = |file: &str, table: Option<&str>| {
        Ok(Some(Configured {
            file: file.to_owned(),
            table: table.map(str::to_owned),
        }))
    };
    assert_eq!(read(judged(&own)), configured("ordy.toml", None));
    assert_eq!(
        read(judged(&table)),
        configured("pyproject.toml", Some("tool.ordy"))
    );
    assert_eq!(read(judged(&project)), Ok(None));
    assert_eq!(read(judged(&neither)), Ok(None));
    for engine in [own, table, project, neither] {
        assert_eq!(judged(&engine).unwrap().rules.len(), 2);
    }
}

/// Both files refuse the check `two_configurations`; a file that is no TOML refuses it `invalid_configuration`; a key refuses it `unknown_key`, the first in the file's order, at each level.
///
/// Scenario: the top holds `ordy.toml` and a `pyproject.toml` with `[tool.ordy]`; then an `ordy.toml` that is no TOML; then an `ordy.toml` whose keys are `rules` and `base`; then a `[tool.ordy]` whose key is `base` with no `ordy.toml`.
///
/// Expected behavior:
/// - the first is refused as two configurations of the folder;
/// - the second as an invalid configuration, `ordy.toml`, with the reader's words;
/// - the third as an unknown key `rules` of `ordy.toml`, and the fourth as `base` of `pyproject.toml`.
#[test]
fn two_files_a_file_that_is_no_toml_and_a_key_each_refuse_the_check() {
    let both = with(
        &[("ordy.toml", ""), ("pyproject.toml", TABLE)],
        projects("", Ok(Some(Vec::new()))),
    );
    let broken = with(
        &[("ordy.toml", "[")],
        projects("[", Err("expected a table".to_owned())),
    );
    let keyed = with(
        &[("ordy.toml", "rules = 1\nbase = 2\n")],
        projects(
            "rules = 1\nbase = 2\n",
            Ok(Some(vec!["rules".to_owned(), "base".to_owned()])),
        ),
    );
    let under = "[tool.ordy]\nbase = 1\n";
    let tabled = with(
        &[("pyproject.toml", under)],
        MemoryProjects::new().with_keys(
            under.as_bytes(),
            &["tool", "ordy"],
            Ok(Some(vec!["base".to_owned()])),
        ),
    );

    let unknown = |file: &str, key: &str| Unjudged::UnknownKey {
        file: file.to_owned(),
        key: key.to_owned(),
    };
    assert_eq!(
        read(judged(&both)),
        Err(Unjudged::TwoConfigurations {
            folder: FOLDER.to_owned(),
        })
    );
    assert_eq!(
        read(judged(&broken)),
        Err(Unjudged::InvalidConfiguration {
            file: "ordy.toml".to_owned(),
            why: "expected a table".to_owned(),
        })
    );
    assert_eq!(read(judged(&keyed)), Err(unknown("ordy.toml", "rules")));
    assert_eq!(
        read(judged(&tabled)),
        Err(unknown("pyproject.toml", "base"))
    );
}

/// The check says whether the top holds import-linter's contracts, so that its next action may offer the compatible reading.
///
/// Scenario: the top holds `.importlinter` with its contracts' section; then it holds none.
///
/// Expected behavior:
/// - the first says that the top holds contracts, and the second that it holds none.
#[test]
fn the_check_says_whether_the_top_holds_import_linter_s_contracts() {
    let contracts = "[importlinter]\nroot_package = shop\n";
    let held = with(&[(".importlinter", contracts)], projects("", Ok(None)));
    let none = with(&[], projects("", Ok(None)));

    assert!(judged(&held).unwrap().contracts);
    assert!(!judged(&none).unwrap().contracts);
}
