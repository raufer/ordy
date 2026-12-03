// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a path, a glob and a dotted name stand for, held equal to the reference model's answers on drawn texts, and answered at once for a glob of many stars (1.2, 1.8 to 1.14 of `docs/spec/selector.md`).

use fastrand::Rng;

use crate::select::path::{holds_package, is_named, names};

/// The parts that a drawn path takes: names, runs that hold `*`, and `**`.
const PARTS: [&str; 9] = ["a", "b", "ab", "a.py", "*", "a*", "*b*", "**", "*.py"];

/// The parts that a drawn dotted name takes.
const DOTTED: [&str; 3] = ["g", "gc", "c"];

/// Returns a text of none to four parts drawn from `parts`, joined by `with`.
fn drawn(rng: &mut Rng, parts: &[&str], with: &str) -> String {
    let count = rng.usize(0..=4);
    let parts: Vec<&str> = (0..count)
        .filter_map(|_| rng.choice(parts).copied())
        .collect();
    parts.join(with)
}

/// A path, a glob and a dotted name stand for what the model says they stand for.
///
/// Scenario: over the seeds 0 to 19,999, a glob and a path of none to four parts, and two dotted names, are drawn, and each question asked of the engine and of the model.
///
/// Expected behavior:
/// - whether the glob names the file at the path, and whether it stands for the whole of it, are the model's answers;
/// - whether one dotted name holds the package of the other is the model's answer;
/// - each answer is yes for one draw in twenty at least, and no for one in twenty at least.
#[test]
fn a_glob_stands_for_what_the_model_says_it_stands_for() {
    let mut said = [0_usize; 2];
    for seed in 0..20_000 {
        let mut rng = Rng::with_seed(seed);
        let glob = drawn(&mut rng, &PARTS, "/");
        let path = drawn(&mut rng, &PARTS[..4], "/");
        let (name, package) = (drawn(&mut rng, &DOTTED, "."), drawn(&mut rng, &DOTTED, "."));

        let answers = [
            names(&glob, &path),
            is_named(&glob, &path),
            holds_package(&name, &package),
        ];

        let model = [
            model::selector::path_names(&glob, &path),
            model::selector::is_named(&glob, &path),
            model::selector::holds_package(&name, &package),
        ];
        assert_eq!(
            answers, model,
            "{seed}: {glob:?} {path:?} {name:?} {package:?}"
        );
        for answer in answers {
            said[usize::from(answer)] += 1;
        }
    }

    assert!(said.iter().all(|count| *count >= 3000), "{said:?}");
}

/// A glob of many stars is answered at once, where trying each run for each star would take years.
///
/// Scenario: a part of 40 stars, each after an `a`, and then a `b`, is asked of a part of 80 letters `a`, and a path of 40 parts `**` and then `b` of one of 80 parts `a`.
///
/// Expected behavior:
/// - neither stands for the other, and each answer comes within the test's time.
#[test]
fn a_glob_of_many_stars_is_answered_at_once() {
    let part = format!("{}b", "a*".repeat(40));
    let long = "a".repeat(80);
    let path = format!("{}b", "**/".repeat(40));
    let deep = vec!["a"; 80].join("/");

    let one = is_named(&part, &long);
    let many = names(&path, &deep);

    assert!(!one);
    assert!(!many);
}
