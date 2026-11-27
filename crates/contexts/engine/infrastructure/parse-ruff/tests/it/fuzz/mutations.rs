// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mutations of real sources, 100 of each that seed 3 draws in the order of
//! the sources: a test for each source, so that no test reads them all.

use facts::ParseStatus;

use super::drawn::{Census, SOURCES, assert_answered, mutations};

/// How many tests read the sources: the test of place `p` reads each source
/// whose place leaves `p` when divided by it, so that a source added is
/// mutated by a test before it has one of its own.
const TESTS: usize = 4;

/// Asserts of each source whose place is `place`, or a multiple of
/// [`TESTS`] past it, that it is valid as written and holds an import, and
/// that its mutations are each answered, some valid and some refused, with
/// more imports than there are mutations.
fn assert_each_source_from(place: usize) {
    let drawn = mutations();
    for (source, mutated) in SOURCES.iter().zip(&drawn).skip(place).step_by(TESTS) {
        let written = assert_answered(source.as_bytes());
        assert_eq!(written.header.parse, ParseStatus::Valid);
        assert_ne!(written.imports, []);
        let mut census = Census::default();
        for mutation in mutated {
            census.count(&assert_answered(mutation));
        }
        assert!(
            census.valid > 0 && census.invalid > 0,
            "{} {}",
            census.valid,
            census.invalid
        );
        assert!(census.imports > mutated.len(), "{}", census.imports);
    }
}

/// The sources that are mutated are four, each read by a test of its own at its place.
///
/// Scenario: the sources and the mutations that seed 3 draws are counted.
///
/// Expected behavior:
/// - there are four sources: a source added is mutated by the test of the place that it leaves when divided by four, and this test fails until it has a test of its own;
/// - seed 3 draws 100 mutations of each.
#[test]
fn the_mutated_sources_are_four() {
    assert_eq!(SOURCES.len(), 4);
    let drawn: Vec<usize> = mutations().iter().map(Vec::len).collect();
    assert_eq!(drawn, [100; 4]);
}

/// No mutation of the benchmark's public sample makes the extractor panic, and most of a mutated source is still read.
///
/// Scenario: the source at place 0 of the sources, the benchmark's public sample, is mutated 100 times as seed 3 draws them after the mutations of the sources before it, one mutation each time: a run of bytes removed, a line written twice, two lines exchanged, a piece of Python put in, one byte set to a drawn value, or the text cut short. With it the test mutates each source four places further on, of which there is none.
///
/// Expected behavior:
/// - the source as it is written is valid, and holds an import;
/// - the extractor answers every mutated input, the same twice, with facts that encode and read back as written;
/// - some mutated inputs are valid and some are refused by the grammar;
/// - the answers hold more imports than there are inputs.
#[test]
fn no_mutation_of_the_benchmark_s_public_sample_makes_the_extractor_panic() {
    assert_each_source_from(0);
}

/// No mutation of the golden source that loads plugins makes the extractor panic, and most of a mutated source is still read.
///
/// Scenario: the source at place 1 of the sources, the golden source that loads plugins, is mutated 100 times as seed 3 draws them after the mutations of the sources before it, one mutation each time: a run of bytes removed, a line written twice, two lines exchanged, a piece of Python put in, one byte set to a drawn value, or the text cut short. With it the test mutates each source four places further on, of which there is none.
///
/// Expected behavior:
/// - the source as it is written is valid, and holds an import;
/// - the extractor answers every mutated input, the same twice, with facts that encode and read back as written;
/// - some mutated inputs are valid and some are refused by the grammar;
/// - the answers hold more imports than there are inputs.
#[test]
fn no_mutation_of_the_golden_source_that_loads_plugins_makes_the_extractor_panic() {
    assert_each_source_from(1);
}

/// No mutation of the golden source of an application's settings makes the extractor panic, and most of a mutated source is still read.
///
/// Scenario: the source at place 2 of the sources, the golden source of an application's settings, is mutated 100 times as seed 3 draws them after the mutations of the sources before it, one mutation each time: a run of bytes removed, a line written twice, two lines exchanged, a piece of Python put in, one byte set to a drawn value, or the text cut short. With it the test mutates each source four places further on, of which there is none.
///
/// Expected behavior:
/// - the source as it is written is valid, and holds an import;
/// - the extractor answers every mutated input, the same twice, with facts that encode and read back as written;
/// - some mutated inputs are valid and some are refused by the grammar;
/// - the answers hold more imports than there are inputs.
#[test]
fn no_mutation_of_the_golden_source_of_settings_makes_the_extractor_panic() {
    assert_each_source_from(2);
}

/// No mutation of the golden source of a package's top makes the extractor panic, and most of a mutated source is still read.
///
/// Scenario: the source at place 3 of the sources, the golden source of a package's top, is mutated 100 times as seed 3 draws them after the mutations of the sources before it, one mutation each time: a run of bytes removed, a line written twice, two lines exchanged, a piece of Python put in, one byte set to a drawn value, or the text cut short. With it the test mutates each source four places further on, of which there is none.
///
/// Expected behavior:
/// - the source as it is written is valid, and holds an import;
/// - the extractor answers every mutated input, the same twice, with facts that encode and read back as written;
/// - some mutated inputs are valid and some are refused by the grammar;
/// - the answers hold more imports than there are inputs.
#[test]
fn no_mutation_of_the_golden_source_of_a_package_s_top_makes_the_extractor_panic() {
    assert_each_source_from(3);
}
