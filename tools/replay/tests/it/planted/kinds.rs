// SPDX-License-Identifier: MIT OR Apache-2.0
//! A graph whose kinds are read from its paths: the test files that it states held to what the reference model reads from each path, and a list that differs refused at its line.

use model::Model;

use crate::case::checked;

use super::given::pages;

/// A case whose graph says that its kinds are read: four of its seven files
/// are test files, one by each name and one by its folder, and three are
/// source files, a file named `tests.py` and a file under a folder `test`
/// among them. Its `tests` stand on line 6 and its `kinds` on line 7.
const KINDS: &str = r#"# A graph whose kinds are read from its paths

```toml layer-1
[graphs.tree]
files = ["app/core.py", "app/core_test.py", "app/tests.py", "conftest.py", "test/util.py", "tests/helpers.py", "tests/unit/test_core.py"]
tests = ["app/core_test.py", "conftest.py", "tests/helpers.py", "tests/unit/test_core.py"]
kinds = "read"

[[selected]]
on = "tree"
selector = { kind = "test" }
files = ["app/core_test.py", "conftest.py", "tests/helpers.py", "tests/unit/test_core.py"]
```

```toml layer-2
waits_for = ["graph.md 2.6"]
tree = { "app/core.py" = "" }

[[commands]]
line = 'ordy query kind:test'
words = ["query", "kind:test"]
exit = 0
answer = "a sketch"
```

- **Sketch, [`graph.md`](graph.md) 2.6:** what the answer waits for.
"#;

/// Returns what checking `KINDS` on the model gives, with `from` replaced by `to`, once: what the case compared, or its failures.
fn kinds(from: &str, to: &str) -> Result<(usize, usize), Vec<String>> {
    assert!(KINDS.contains(from), "the case holds {from:?}");
    let case = KINDS.replacen(from, to, 1);
    checked("kinds.md", &case, &Model, &pages()).map(|(held, _)| (held.judged, held.selected))
}

/// A graph that says that its kinds are read states the test files that its paths give, and the set of the test files is those.
///
/// Scenario: a case gives seven files, states four of them as its test files, says `kinds = "read"`, and asks the set of the test files; it is checked on the model.
///
/// Expected behavior:
/// - the case holds, having compared no judgment and one set: the test files are the file whose name ends with `_test.py`, the `conftest.py`, the helper under `tests` and the file whose name begins with `test_`, and neither `app/tests.py` nor `test/util.py`.
#[test]
fn a_graph_whose_kinds_are_read_states_the_test_files_that_its_paths_give_in_a_case() {
    let held = kinds("kinds = \"read\"", "kinds = \"read\"");

    assert_eq!(held, Ok((0, 1)));
}

/// A graph that says that its kinds are read and states other test files than its paths give, or says another word, is refused at its line.
///
/// Scenario: the members are five changes of the case, one at a time: the helper under `tests` left out of its test files; `test/util.py`, a source file, put among them; the helper swapped for `app/tests.py`, a source file, so that as many are stated as the paths give; its `tests` left out whole; and its `kinds` given as `guessed`.
///
/// Expected behavior:
/// - each of the first four fails at the line of `kinds`, 7, or 6 where `tests` is left out, naming the four test files that the paths give and the files that the graph states, the swap among them though it states four;
/// - `guessed` fails at line 7 as no word that the key takes.
#[test]
fn a_graph_that_states_other_test_files_than_its_paths_give_is_refused_at_its_line() {
    let read = "{\"app/core_test.py\", \"conftest.py\", \"tests/helpers.py\", \"tests/unit/test_core.py\"}";
    let differs = |line: u32, stated: &str| {
        format!(
            "kinds.md:{line}: The paths give the test files {read}, and the graph states {stated}."
        )
    };
    let tests = "tests = [\"app/core_test.py\", \"conftest.py\", \"tests/helpers.py\", \"tests/unit/test_core.py\"]\n";
    let members = [
        (
            "\"conftest.py\", \"tests/helpers.py\", \"tests/unit/test_core.py\"]\nkinds",
            "\"conftest.py\", \"tests/unit/test_core.py\"]\nkinds",
            differs(
                7,
                "{\"app/core_test.py\", \"conftest.py\", \"tests/unit/test_core.py\"}",
            ),
        ),
        (
            "tests = [\"app/core_test.py\", ",
            "tests = [\"test/util.py\", \"app/core_test.py\", ",
            differs(
                7,
                "{\"app/core_test.py\", \"conftest.py\", \"test/util.py\", \"tests/helpers.py\", \"tests/unit/test_core.py\"}",
            ),
        ),
        (
            "\"conftest.py\", \"tests/helpers.py\", \"tests/unit/test_core.py\"]\nkinds",
            "\"conftest.py\", \"app/tests.py\", \"tests/unit/test_core.py\"]\nkinds",
            differs(
                7,
                "{\"app/core_test.py\", \"app/tests.py\", \"conftest.py\", \"tests/unit/test_core.py\"}",
            ),
        ),
        (tests, "", differs(6, "{}")),
        (
            "kinds = \"read\"",
            "kinds = \"guessed\"",
            "kinds.md:7: `guessed` is none of `read`.".to_owned(),
        ),
    ];

    let failures = members.each_ref().map(|(from, to, _)| kinds(from, to));

    for ((_, to, expected), failure) in members.iter().zip(failures) {
        assert_eq!(failure, Err(vec![expected.clone()]), "{to}");
    }
}
