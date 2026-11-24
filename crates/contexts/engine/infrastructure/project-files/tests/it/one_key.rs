// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader held equal to the reference model on every file that one key makes, a test for each backend that the files name, so that no test grows with the list of backends.

use std::collections::BTreeMap;

use model::written::Value;

use crate::model::{KEYS, backends, beside, differing, file, text, values};

/// A file as the tests read it: its project's folder, its keys and values, and the paths beside it.
type Made = (String, BTreeMap<String, Value>, Vec<String>);

/// The backends that the tests of one key name, each by a test of its own, in the order of [`backends`]: none, a value that is no text, and each of these texts.
const NAMED: [&str; 9] = [
    "setuptools.build_meta",
    "setuptools.build_meta:__legacy__",
    "hatchling.build",
    "flit_core.buildapi",
    "uv_build",
    "poetry.core.masonry.api",
    "pdm.backend",
    "maturin",
    "hatchling.build ",
];

/// Returns every file that names `backend`, or none, and gives one of the nineteen keys one of the twenty-four values, for projects at the top and at `p`, each with each of the seven sets of paths beside it.
fn of_one_key(backend: Option<&Value>) -> Vec<Made> {
    let mut files = Vec::new();
    for folder in [".", "p"] {
        for keys in KEYS {
            for value in values() {
                for paths in beside(folder) {
                    let fields = file(backend, &[(keys, &value)]);
                    files.push((folder.to_owned(), fields, paths));
                }
            }
        }
    }
    files
}

/// Returns, of the files of one key that name the backend `named`, how many there are and those on which the reader's reading differs from the model's.
fn read_by_both(named: &str) -> (usize, Vec<String>) {
    let files = of_one_key(Some(&text(named)));
    (files.len(), differing(&files))
}

/// Each backend that the files name has a test of its own on the files of one key.
///
/// Scenario: the backends that the files name are listed, and compared with those that a test of one key names: none, a value that is no text, and the nine texts of `NAMED`.
///
/// Expected behavior:
/// - the backends are none, the value that is no text, and the nine texts, in that order.
#[test]
fn each_backend_that_the_files_name_has_a_test_of_its_own_on_the_files_of_one_key() {
    let mut tested: Vec<Option<Value>> = vec![None, Some(Value::Other)];
    tested.extend(NAMED.iter().map(|name| Some(text(name))));

    assert_eq!(backends(), tested);
}

/// The reader gives the model's reading of every file of one key that names no backend.
///
/// Scenario: for projects at the top and at `p`, every file that names no backend and gives one of the nineteen keys one of the twenty-four values is written as TOML, with each of seven sets of paths beside it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - 6,384 files are read;
/// - the reader's reading of each, its reason for a file that cannot be read set aside, is the model's.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_that_names_no_backend() {
    let files = of_one_key(None);

    assert_eq!(files.len(), 6_384);
    assert_eq!(differing(&files), Vec::<String>::new());
}

/// The reader gives the model's reading of every file of one key whose backend is no text.
///
/// Scenario: for projects at the top and at `p`, every file whose `build-backend` is a value of another kind than text and that gives one of the nineteen keys one of the twenty-four values is written as TOML, with each of seven sets of paths beside it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - 6,384 files are read;
/// - the reader's reading of each, its reason for a file that cannot be read set aside, is the model's.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_whose_backend_is_no_text() {
    let files = of_one_key(Some(&Value::Other));

    assert_eq!(files.len(), 6_384);
    assert_eq!(differing(&files), Vec::<String>::new());
}

/// The reader gives the model's reading of every file of one key of `setuptools.build_meta`.
///
/// Scenario: for projects at the top and at `p`, every file that names the backend `setuptools.build_meta` and gives one of the nineteen keys one of the twenty-four values is written as TOML, with each of seven sets of paths beside it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - 6,384 files are read, and the reader's reading of each, its reason for a file that cannot be read set aside, is the model's.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_setuptools() {
    assert_eq!(read_by_both("setuptools.build_meta"), (6_384, Vec::new()));
}

/// The reader gives the model's reading of every file of one key of setuptools' legacy backend.
///
/// Scenario: for projects at the top and at `p`, every file that names the backend `setuptools.build_meta:__legacy__` and gives one of the nineteen keys one of the twenty-four values is written as TOML, with each of seven sets of paths beside it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - 6,384 files are read, and the reader's reading of each, its reason for a file that cannot be read set aside, is the model's.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_setuptools_legacy() {
    assert_eq!(
        read_by_both("setuptools.build_meta:__legacy__"),
        (6_384, Vec::new())
    );
}

/// The reader gives the model's reading of every file of one key of hatchling.
///
/// Scenario: for projects at the top and at `p`, every file that names the backend `hatchling.build` and gives one of the nineteen keys one of the twenty-four values is written as TOML, with each of seven sets of paths beside it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - 6,384 files are read, and the reader's reading of each, its reason for a file that cannot be read set aside, is the model's.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_hatchling() {
    assert_eq!(read_by_both("hatchling.build"), (6_384, Vec::new()));
}

/// The reader gives the model's reading of every file of one key of flit-core.
///
/// Scenario: for projects at the top and at `p`, every file that names the backend `flit_core.buildapi` and gives one of the nineteen keys one of the twenty-four values is written as TOML, with each of seven sets of paths beside it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - 6,384 files are read, and the reader's reading of each, its reason for a file that cannot be read set aside, is the model's.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_flit_core() {
    assert_eq!(read_by_both("flit_core.buildapi"), (6_384, Vec::new()));
}

/// The reader gives the model's reading of every file of one key of `uv_build`.
///
/// Scenario: for projects at the top and at `p`, every file that names the backend `uv_build` and gives one of the nineteen keys one of the twenty-four values is written as TOML, with each of seven sets of paths beside it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - 6,384 files are read, and the reader's reading of each, its reason for a file that cannot be read set aside, is the model's.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_uv_build() {
    assert_eq!(read_by_both("uv_build"), (6_384, Vec::new()));
}

/// The reader gives the model's reading of every file of one key of poetry-core.
///
/// Scenario: for projects at the top and at `p`, every file that names the backend `poetry.core.masonry.api` and gives one of the nineteen keys one of the twenty-four values is written as TOML, with each of seven sets of paths beside it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - 6,384 files are read, and the reader's reading of each, its reason for a file that cannot be read set aside, is the model's.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_poetry_core() {
    assert_eq!(read_by_both("poetry.core.masonry.api"), (6_384, Vec::new()));
}

/// The reader gives the model's reading of every file of one key of pdm-backend.
///
/// Scenario: for projects at the top and at `p`, every file that names the backend `pdm.backend` and gives one of the nineteen keys one of the twenty-four values is written as TOML, with each of seven sets of paths beside it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - 6,384 files are read, and the reader's reading of each, its reason for a file that cannot be read set aside, is the model's.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_pdm_backend() {
    assert_eq!(read_by_both("pdm.backend"), (6_384, Vec::new()));
}

/// The reader gives the model's reading of every file of one key of a backend that is not read.
///
/// Scenario: for projects at the top and at `p`, every file that names the backend `maturin` and gives one of the nineteen keys one of the twenty-four values is written as TOML, with each of seven sets of paths beside it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - 6,384 files are read, and the reader's reading of each, its reason for a file that cannot be read set aside, is the model's.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_a_backend_that_is_not_read() {
    assert_eq!(read_by_both("maturin"), (6_384, Vec::new()));
}

/// The reader gives the model's reading of every file of one key whose backend is hatchling's with a space after it.
///
/// Scenario: for projects at the top and at `p`, every file that names the backend `hatchling.build ` and its space and gives one of the nineteen keys one of the twenty-four values is written as TOML, with each of seven sets of paths beside it, and is read by the reader and by the model.
///
/// Expected behavior:
/// - 6,384 files are read, and the reader's reading of each, its reason for a file that cannot be read set aside, is the model's.
#[test]
fn the_reader_gives_the_model_s_reading_of_every_file_of_one_key_of_hatchling_with_a_space_after_it()
 {
    assert_eq!(read_by_both("hatchling.build "), (6_384, Vec::new()));
}
