// SPDX-License-Identifier: MIT OR Apache-2.0
//! `TEST-016`: a test that the change removes, marks to be skipped, or
//! loosens is a finding, unless a commit of the branch carries a
//! `Test-Change` trailer that names that test.
//!
//! Every changed Rust file is read, in the base and in the change, through
//! [`facts`]. A test is matched by its name in its file. One that the base
//! holds and the change does not is removed: a test moved to another file or
//! renamed is a removal there and an addition elsewhere. Loosened is what a
//! machine can see of it: fewer oracles in a test that remains.
//!
//! A trailer names a test when its value's first word is the test's path,
//! `::`, and its name in the file, such as
//! `tools/xtask/src/finding.rs::tests::a_finding_exits_one`; the reason
//! follows.

use std::collections::BTreeMap;
use std::path::Path;

use crate::changed::Changed;
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure, relative};
use crate::known::branch::{TEST_CHANGE, Trailer, at_base};
use crate::known::facts::{self, Test};
use crate::stages::Tool;
use crate::system::{Invocation, System};

/// The id of a test removed, skipped or loosened without its trailer.
pub const LINT: &str = "TEST-016";

/// The folder under the target directory where the base's copies are kept,
/// for ast-grep to read.
pub const BASE_COPIES: &str = "xtask/known/base";

/// Returns whether a file at `path` holds tests that `TEST-016` reads.
#[must_use]
pub fn holds_tests(path: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|extension| extension == "rs")
}

/// Names how a test promises less in the change than in the base.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Weakening {
    /// The base holds it and the change does not.
    Removed,
    /// The change marks it to be skipped.
    Skipped,
    /// It holds fewer oracles.
    Loosened {
        /// The base's count.
        before: usize,
        /// The change's count.
        after: usize,
    },
}

/// Holds one test that promises less, and how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Weakened {
    /// The test's name in its file.
    pub test: String,
    /// Its line in the change; 1 when it is removed.
    pub line: u32,
    /// How it promises less.
    pub how: Weakening,
}

/// Returns each test of `base` that promises less in `head`, in the base's
/// order. Two tests of one name in a file are matched in their order.
#[must_use]
pub fn compare(base: &[Test], head: &[Test]) -> Vec<Weakened> {
    let mut by_name: BTreeMap<&str, Vec<&Test>> = BTreeMap::new();
    for test in head.iter().rev() {
        by_name.entry(&test.name).or_default().push(test);
    }
    let mut found = Vec::new();
    for was in base {
        let Some(now) = by_name.get_mut(was.name.as_str()).and_then(Vec::pop) else {
            found.push(weakened(was, 1, Weakening::Removed));
            continue;
        };
        if now.skipped && !was.skipped {
            found.push(weakened(now, now.line, Weakening::Skipped));
        }
        if now.oracles < was.oracles {
            let how = Weakening::Loosened {
                before: was.oracles,
                after: now.oracles,
            };
            found.push(weakened(now, now.line, how));
        }
    }
    found
}

fn weakened(test: &Test, line: u32, how: Weakening) -> Weakened {
    Weakened {
        test: test.name.clone(),
        line,
        how,
    }
}

/// Returns the finding for each test of the file at `path` that promises
/// less and that no `Test-Change` trailer names.
#[must_use]
pub fn findings(path: &str, weakened: &[Weakened], trailers: &[Trailer]) -> Vec<Finding> {
    weakened
        .iter()
        .filter(|weakened| !named(&format!("{path}::{}", weakened.test), trailers))
        .map(|weakened| {
            let test = &weakened.test;
            let what = match weakened.how {
                Weakening::Removed => {
                    format!("The change removes the test `{test}`, which the base holds")
                }
                Weakening::Skipped => {
                    format!("The change marks the test `{test}` to be skipped, so it may not run")
                }
                Weakening::Loosened { before, after } => format!(
                    "The test `{test}` holds {after} oracle(s) where the base holds {before}"
                ),
            };
            Finding::new(
                LINT,
                path,
                weakened.line,
                &format!("{what}, and no commit of the branch carries a `{TEST_CHANGE}` trailer that names it."),
                &format!(
                    "Keep the test and change the code, or add the trailer `{TEST_CHANGE}: {path}::{test} <reason>` to a commit of the branch."
                ),
            )
        })
        .collect()
}

/// Returns whether a `Test-Change` trailer names the test `id`.
fn named(id: &str, trailers: &[Trailer]) -> bool {
    trailers.iter().any(|trailer| {
        trailer.is(TEST_CHANGE) && trailer.value.split_whitespace().next() == Some(id)
    })
}

/// Reads the tests of each changed file that holds tests, in the base at
/// `from` and in the change, and returns what `TEST-016` finds.
#[must_use]
pub fn judge(
    context: &Context,
    system: &dyn System,
    from: Option<&str>,
    changed: &[&Changed],
    trailers: &[Trailer],
) -> Outcome {
    let paths: Vec<&str> = changed
        .iter()
        .map(|changed| changed.path.as_str())
        .collect();
    let base = match from {
        Some(from) => match at_base(system, &context.root, from, &paths) {
            Ok(base) => base,
            Err(failed) => return Outcome::failed(failed),
        },
        None => Vec::new(),
    };
    if base.is_empty() {
        return Outcome::default();
    }
    let copies = context.target.join(BASE_COPIES);
    let mut args: Vec<String> = Vec::new();
    for (path, text) in &base {
        let copy = copies.join(path);
        if let Err(why) = system.write(&copy, text) {
            return Outcome::failed(ToolFailure::new(
                "xtask",
                &format!("The base's copy of `{path}` cannot be written: {why}"),
                &format!(
                    "Make `{}` writable, and run `cargo xtask verify` again.",
                    copies.display()
                ),
            ));
        }
        args.push(copy.to_string_lossy().into_owned());
    }
    args.extend(
        changed
            .iter()
            .filter(|changed| !changed.deleted)
            .map(|changed| changed.path.clone()),
    );
    let read = match scan(context, system, &args) {
        Ok(read) => read,
        Err(failed) => return failed,
    };
    let mut found = Vec::new();
    for (path, _) in &base {
        let side = |file: &Path| read.get(&file.to_string_lossy().into_owned()).cloned();
        let was = side(&copies.join(path)).unwrap_or_default();
        let now = side(Path::new(path)).unwrap_or_default();
        found.extend(findings(path, &compare(&was, &now), trailers));
    }
    Outcome::found(found)
}

/// Runs ast-grep with the rules of the facts over `files`, and returns the
/// tests of each, by the path it was given, made relative to the root when
/// ast-grep printed it absolute.
fn scan(
    context: &Context,
    system: &dyn System,
    files: &[String],
) -> Result<BTreeMap<String, Vec<Test>>, Outcome> {
    let version = context.pin("ast-grep").unwrap_or("its pinned version");
    let tool = Tool::new(
        "ast-grep",
        &format!("Install it with `cargo install --locked ast-grep --version {version}`."),
    );
    let mut args = vec!["scan", "--inline-rules", facts::RULES, "--json=stream"];
    args.extend(files.iter().map(String::as_str));
    let invocation = Invocation::new("ast-grep", &args, &context.root);
    let output = tool.launch(system, &invocation)?;
    let judged = tool.judge(&invocation, &output, Vec::new());
    if !judged.failures.is_empty() {
        return Err(judged);
    }
    Ok(facts::tests(&output.stdout)
        .into_iter()
        .map(|(file, tests)| {
            let given = if files.contains(&file) {
                file
            } else {
                relative(&file, &context.root)
            };
            (given, tests)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::{Weakened, Weakening, compare, findings, holds_tests};
    use crate::known::branch::Trailer;
    use crate::known::facts::Test;

    fn test(name: &str, line: u32, oracles: usize) -> Test {
        Test {
            name: name.to_owned(),
            line,
            oracles,
            skipped: false,
        }
    }

    fn skipped(name: &str, line: u32, oracles: usize) -> Test {
        Test {
            skipped: true,
            ..test(name, line, oracles)
        }
    }

    /// The files read are the Rust files, and no other.
    ///
    /// Scenario: a Rust source, a Rust file of tests, a manifest, a recorded
    /// case and a file with no extension.
    ///
    /// Expected behavior:
    /// - the two Rust files hold tests that `TEST-016` reads;
    /// - the three others do not.
    #[test]
    fn the_files_read_are_the_rust_files() {
        assert!(holds_tests("tools/xtask/src/finding.rs"));
        assert!(holds_tests("tools/xtask/tests/verify/contract.rs"));
        assert!(!holds_tests("tools/xtask/Cargo.toml"));
        assert!(!holds_tests("tools/xtask/tests/verify/cases/planted.txt"));
        assert!(!holds_tests("LICENSE-MIT"));
    }

    /// A test removed, skipped or asserting less is found, and one kept as
    /// it was is not.
    ///
    /// Scenario: the base holds five tests; the change keeps one, drops one,
    /// marks one to be skipped, takes two oracles from one, takes the one
    /// oracle from a test already skipped, and adds a skipped test.
    ///
    /// Expected behavior:
    /// - the dropped test is `Removed`, at line 1;
    /// - the marked test is `Skipped`, at its line in the change;
    /// - each test with fewer oracles is `Loosened`, with both counts;
    /// - the kept test and the added one are not found.
    #[test]
    fn a_test_removed_skipped_or_asserting_less_is_found_and_one_kept_is_not() {
        let base = [
            test("tests::kept", 3, 2),
            test("tests::gone", 9, 1),
            test("tests::ignored", 12, 1),
            test("tests::looser", 20, 3),
            skipped("tests::was_skipped", 30, 1),
        ];
        let head = [
            test("tests::kept", 3, 2),
            skipped("tests::ignored", 8, 1),
            test("tests::looser", 14, 1),
            skipped("tests::was_skipped", 22, 0),
            skipped("tests::added", 40, 0),
        ];

        assert_eq!(
            compare(&base, &head),
            [
                Weakened {
                    test: "tests::gone".to_owned(),
                    line: 1,
                    how: Weakening::Removed
                },
                Weakened {
                    test: "tests::ignored".to_owned(),
                    line: 8,
                    how: Weakening::Skipped
                },
                Weakened {
                    test: "tests::looser".to_owned(),
                    line: 14,
                    how: Weakening::Loosened {
                        before: 3,
                        after: 1
                    }
                },
                Weakened {
                    test: "tests::was_skipped".to_owned(),
                    line: 22,
                    how: Weakening::Loosened {
                        before: 1,
                        after: 0
                    }
                },
            ]
        );
    }

    /// Two tests of one name are matched in their order.
    ///
    /// Scenario: the base holds two tests named `works`, and the change one.
    ///
    /// Expected behavior:
    /// - exactly one test is found, and it is `Removed`.
    #[test]
    fn two_tests_of_one_name_are_matched_in_order_and_the_second_gone_is_found() {
        let base = [test("works", 3, 1), test("works", 9, 1)];
        let head = [test("works", 3, 1)];

        let found = compare(&base, &head);

        assert_eq!(found.len(), 1);
        assert_eq!(
            found.first().map(|found| &found.how),
            Some(&Weakening::Removed)
        );
    }

    /// A trailer names one test by its first word, and admits it alone.
    ///
    /// Scenario: two tests are removed, `tests::gone` and `tests::gone_too`,
    /// whose ids share a prefix; a trailer names one, then the other.
    ///
    /// Expected behavior:
    /// - with `tests::gone` named, the one finding is of `tests::gone_too`,
    ///   and its fix prints the trailer that would name it;
    /// - with `tests::gone_too` named, the one finding is of `tests::gone`.
    #[test]
    fn a_trailer_names_one_test_by_its_first_word_and_admits_it_alone() {
        let weakened = [
            Weakened {
                test: "tests::gone".to_owned(),
                line: 1,
                how: Weakening::Removed,
            },
            Weakened {
                test: "tests::gone_too".to_owned(),
                line: 1,
                how: Weakening::Removed,
            },
        ];
        let named = |value: &str| {
            let trailers = [Trailer {
                key: "Test-Change".to_owned(),
                value: value.to_owned(),
            }];
            findings("a.rs", &weakened, &trailers)
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<String>>()
        };

        assert_eq!(
            named("a.rs::tests::gone folded into `tests::kept`"),
            [
                "[TEST-016] a.rs:1: The change removes the test `tests::gone_too`, which the base holds, and no commit of the branch carries a `Test-Change` trailer that names it. — fix: Keep the test and change the code, or add the trailer `Test-Change: a.rs::tests::gone_too <reason>` to a commit of the branch."
            ]
        );
        assert_eq!(
            named("a.rs::tests::gone_too folded into `tests::kept`")
                .iter()
                .map(|line| line.contains("`tests::gone`"))
                .collect::<Vec<bool>>(),
            [true]
        );
    }

    /// A trailer answers for each kind of weakening when it names the test,
    /// and for none when it names another, or is the other trailer.
    ///
    /// Scenario: one test of `a.rs` is, in turn, removed, skipped and
    /// loosened; a commit carries a `Test-Change` trailer that names it, then
    /// one that names another test, then a `Known-Finding` trailer whose
    /// value opens with the test's id.
    ///
    /// Expected behavior:
    /// - for each kind, the trailer that names the test leaves no finding;
    /// - for each kind, the two others leave the one finding, at the test's
    ///   line.
    #[test]
    fn a_trailer_answers_for_each_kind_when_it_names_the_test_and_for_none_otherwise() {
        let kinds = [
            (Weakening::Removed, 1),
            (Weakening::Skipped, 7),
            (
                Weakening::Loosened {
                    before: 2,
                    after: 1,
                },
                7,
            ),
        ];
        let trailer = |key: &str, value: &str| Trailer {
            key: key.to_owned(),
            value: value.to_owned(),
        };

        for (how, line) in kinds {
            let weakened = [Weakened {
                test: "tests::one".to_owned(),
                line,
                how,
            }];
            let lines = |trailer: Trailer| {
                findings("a.rs", &weakened, &[trailer])
                    .iter()
                    .map(|found| found.line)
                    .collect::<Vec<u32>>()
            };

            assert_eq!(
                lines(trailer("Test-Change", "a.rs::tests::one moved")),
                [0_u32; 0]
            );
            assert_eq!(
                lines(trailer("Test-Change", "a.rs::tests::other moved")),
                [line]
            );
            assert_eq!(
                lines(trailer("Known-Finding", "a.rs::tests::one moved")),
                [line]
            );
        }
    }
}
