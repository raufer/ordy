// SPDX-License-Identifier: MIT OR Apache-2.0
//! The brute-force reading stands apart from the model: it is red on every fault that the model is made to carry, and its source reaches nothing that the model decides with.

use crate::laws::{Case, Implementation, Model, Outcome, Random, check};
use crate::rules::fault::{Fault, carrying};

use super::brute::lists_the_breaches_that_the_pages_define;
use super::plants::listed_by_the_model_itself;

/// A property that holds an implementation's lists to a second reading.
type Reading = fn(&dyn Implementation, &mut Random) -> Result<Case, String>;

/// The faults that the model can be made to carry.
const FAULTS: [Fault; 4] = [
    Fault::SwapsAcyclicMembers,
    Fault::DropsPossibleBreaches,
    Fault::ProvesOnTheStrictReading,
    Fault::OwesARisenCount,
];

/// The text of the brute-force reading, as the crate is built from it.
const BRUTE: &str = include_str!("brute.rs");

/// Returns the faults under which `reading`, run on the model over the seeds
/// 0 to 999, still passes.
fn passed_under(reading: Reading) -> Vec<Fault> {
    FAULTS
        .into_iter()
        .filter(|fault| {
            carrying(*fault, || check(0..1000, |random| reading(&Model, random))).passes()
        })
        .collect()
}

/// The brute-force reading is red on each fault that the model carries, and one that takes its lists from the model passes under every fault.
///
/// Scenario: the members are the four faults of `crate::rules::fault`: an acyclic pair named in the wrong order, a broken rule's possible breaches dropped, a certain breach proved on the strict reading, and a risen count owed. The model carries each in turn while the brute-force reading runs on it over the seeds 0 to 999; then the same for the planted reading that takes its lists from the model's own code.
///
/// Expected behavior:
/// - the brute-force reading passes under no fault: each is seen;
/// - the planted reading passes under all four, so that a reading that reaches the model is told from one that stands apart.
#[test]
fn the_brute_force_reading_is_red_on_every_fault_that_the_model_carries() {
    let brute = passed_under(lists_the_breaches_that_the_pages_define);
    let planted = passed_under(listed_by_the_model_itself);

    assert_eq!(brute, []);
    assert_eq!(planted, FAULTS);
}

/// The brute-force reading's source names no function of the model: from `rules`, `selector` and `graph` it takes types alone, and no other path into them.
///
/// Scenario: the text of `brute.rs`, as the crate is built from it, is read: each `use` of `crate::rules`, `crate::selector` and `crate::graph` is split into the names it takes, and the text is searched for any other path into the three.
///
/// Expected behavior:
/// - the file takes names from each of the three, and each name is a type, which opens with a capital letter;
/// - outside those `use` lines, no `rules::`, `selector::` or `graph::` stands in the file.
#[test]
fn the_brute_force_reading_names_no_function_of_the_model() {
    let mut taken: Vec<String> = Vec::new();
    let mut rest = String::new();
    let mut lines = BRUTE.lines();
    while let Some(line) = lines.next() {
        let Some(head) = [
            "use crate::rules::",
            "use crate::selector::",
            "use crate::graph::",
        ]
        .into_iter()
        .find(|head| line.starts_with(head)) else {
            rest.push_str(line);
            rest.push('\n');
            continue;
        };
        let mut statement = line.trim_start_matches(head).to_owned();
        while !statement.ends_with(';') {
            statement.push_str(lines.next().unwrap());
        }
        taken.extend(
            statement
                .trim_matches(|c| matches!(c, '{' | '}' | ';'))
                .split(',')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned),
        );
    }

    assert!(taken.len() >= 3, "{taken:?}");
    assert!(
        taken
            .iter()
            .all(|name| name.starts_with(|c: char| c.is_ascii_uppercase())),
        "{taken:?}"
    );
    assert!(
        !["rules::", "selector::", "graph::"]
            .iter()
            .any(|path| rest.contains(path))
    );
}

/// A law that says a case could fail where it met no premise is miscounted, and no pass: it exits `2`.
///
/// Scenario: the planted law that is the sign's law but says of each case that met no premise that it could fail is run on the model over the seeds 0 to 299.
///
/// Expected behavior:
/// - the run is miscounted at the first such case, exits `2`, and does not pass.
#[test]
fn a_law_that_counts_a_case_with_no_premise_as_able_to_fail_is_miscounted() {
    let outcome = check(0..300, |random| {
        super::plants::signs_miscounted(&Model, random)
    });

    assert!(matches!(outcome, Outcome::Miscounted { .. }), "{outcome:?}");
    assert_eq!((outcome.exit(), outcome.passes()), (2, false));
}
