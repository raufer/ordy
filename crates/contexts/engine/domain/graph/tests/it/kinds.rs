// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's kind read from its path, held equal to the reference model's on paths drawn from seeds.

use fastrand::Rng;
use model::graph;
use model::written;
use ordy_graph::{Kind, kind};

/// The folders that a drawn path passes: the one that makes a test file,
/// and near misses of it.
const FOLDERS: [&str; 10] = [
    "tests",
    "tests",
    "test",
    "testing",
    "Tests",
    "tests2",
    "mytests",
    "unittests",
    "src",
    "pkg",
];

/// The names that a drawn path ends with: each shape of a test's name,
/// and near misses of each.
const NAMES: [&str; 21] = [
    "conftest.py",
    "test_a.py",
    "a_test.py",
    "test_",
    "_test.py",
    "tests.py",
    "test.py",
    "Test_a.py",
    "a_Test.py",
    "Conftest.py",
    "conftest.pyi",
    "myconftest.py",
    ".conftest.py",
    "a_test.pyi",
    "conftest_utils.py",
    "core_testing.py",
    "core_test.py.py",
    "mytest.py",
    "__init__.py",
    "ledger.py",
    "rows.csv",
];

/// Returns a path drawn from `rng`: up to 3 of the folders, and then one
/// of the names.
fn path(rng: &mut Rng) -> String {
    let mut parts: Vec<&str> = (0..rng.usize(0..=3))
        .filter_map(|_| rng.choice(FOLDERS))
        .collect();
    parts.extend(rng.choice(NAMES));
    parts.join("/")
}

/// The kind read from a path is the reference model's.
///
/// Scenario: 4,000 paths are drawn from the seeds 0 to 3,999 by `path`: up to 3 folders, of which `tests`, six near misses of it and two other folders, and one of 21 names, of which each shape of a test's name and near misses of each. Each is given to the model and to `kind`.
///
/// Expected behavior:
/// - the kind is the model's, for each path;
/// - the draws hold at least 1,500 test files and 1,000 source files, and, among the test files, 500 that are one by a folder alone and 500 by their name alone.
#[test]
fn the_kind_read_from_a_path_is_the_model_s() {
    let mut census = [0_usize; 4];
    for seed in 0..4_000 {
        let path = path(&mut Rng::with_seed(seed));

        let found = kind(&path);

        let expected = match written::kind(&path) {
            graph::Kind::Source => Kind::Source,
            graph::Kind::Test => Kind::Test,
        };
        assert_eq!(found, expected, "seed {seed}: {path}");
        let name = path.rsplit('/').next().unwrap_or_default();
        let named = written::kind(name) == graph::Kind::Test;
        let test = found == Kind::Test;
        census[0] += usize::from(test);
        census[1] += usize::from(!test);
        census[2] += usize::from(test && !named);
        census[3] += usize::from(test && named && !path.contains("tests/"));
    }
    for (count, floor) in census.iter().zip([1_500, 1_000, 500, 500]) {
        assert!(*count >= floor, "{census:?}");
    }
}
