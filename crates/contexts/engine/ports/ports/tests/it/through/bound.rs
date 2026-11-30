// SPDX-License-Identifier: MIT OR Apache-2.0
//! The function held equal to the reference model on the trees drawn
//! near the bound, a path or a byte to either side of it, and on trees
//! whose links lead round (1.59 to 1.65 of `docs/spec/graph.md`).

use std::ops::Range;

use fastrand::Rng;
use ordy_ports::{Entry, read_through};

use super::{held, modelled_held, near, under_floors};

/// The least that 20 trees drawn near the bound in paths must hold: of
/// trees cut at the bound, of trees not cut, and, among those with a
/// nested tree in the folder that the links lead to, of trees that add
/// exactly 10,000 paths and of trees cut.
const STACKED_FLOORS: [usize; 4] = [5, 6, 2, 1];

/// The least that the 9 trees drawn near the bound in bytes must hold: of
/// trees cut at the bound, and of trees not cut.
const HEAVY_FLOORS: [usize; 2] = [1, 3];

/// The least that the 18 trees drawn with links that lead round must
/// hold: of trees cut at the bound, and of trees not cut.
const ROUND_FLOORS: [usize; 2] = [4, 4];

/// What the trees drawn near the bound give, over some seeds.
#[derive(Debug, Default)]
struct Near {
    /// The seeds whose tree the function reads otherwise than the model.
    differs: Vec<u64>,
    /// The seeds whose reading is cut otherwise than where the links
    /// would add more than the bound.
    miscut: Vec<u64>,
    /// How many readings are cut at the bound, and how many are not.
    cut: [usize; 2],
    /// Among the trees with a nested tree in the folder that the links
    /// lead to: how many add exactly 10,000 paths, and how many are cut.
    nested: [usize; 2],
}

/// Reads the tree `entries`, drawn from `seed`, by the function and, in
/// another order, by the model, and records in `near` whether the two
/// differ, whether the reading is cut otherwise than `passes` says, and
/// whether it is cut. Returns whether it is cut.
fn read_near(
    near: &mut Near,
    seed: u64,
    rng: &mut Rng,
    entries: &[Entry],
    passes: Option<bool>,
) -> bool {
    let expected = modelled_held(entries, rng);
    if held(read_through(entries)) != expected {
        near.differs.push(seed);
    }
    let is_cut = expected.as_ref().is_ok_and(|read| read.3);
    if passes.is_some_and(|passes| passes != is_cut) {
        near.miscut.push(seed);
    }
    let [cut, whole] = &mut near.cut;
    *cut += usize::from(is_cut);
    *whole += usize::from(!is_cut);
    is_cut
}

/// Returns what the trees that `near::stacked` draws from `seeds` give.
fn stacked_trees(seeds: Range<u64>) -> Near {
    let mut near = Near::default();
    for seed in seeds {
        let mut rng = Rng::with_seed(seed);
        let drawn = near::stacked(&mut rng);
        let passes = drawn.would_add > 10_000;
        let is_cut = read_near(&mut near, seed, &mut rng, &drawn.entries, Some(passes));
        let [at, past] = &mut near.nested;
        *at += usize::from(drawn.nested && drawn.would_add == 10_000);
        *past += usize::from(drawn.nested && is_cut);
    }
    near
}

/// The function holds each tree drawn near the bound in paths from the seeds 0 to 19 to the bound as the reference model does.
///
/// Scenario: 20 trees are drawn from the seeds 0 to 19 by `near::stacked`: a folder of 100 to 1,000 entries, a nested tree, a link to nothing and a link to a file among them at times, and as many links to it as add 10,000 paths, the bound; the folder at times holds one entry more or one fewer, and at times one link more leads to it. Each is given to the function and, in another order, to the model.
///
/// Expected behavior:
/// - for no seed does the function give otherwise than the model;
/// - for no seed is the reading cut at the bound otherwise than where the links would add more than 10,000 paths together;
/// - the trees drawn hold at least their floor of readings cut and of readings not cut, and, among the trees with a nested tree in the folder, of trees that add exactly 10,000 paths and of trees cut.
#[test]
fn the_function_holds_the_trees_near_the_bound_in_paths_of_the_seeds_0_to_19_as_the_model_does() {
    let near = stacked_trees(0..20);

    assert_eq!(near.differs, Vec::new());
    assert_eq!(near.miscut, Vec::new());
    let counts = [near.cut[0], near.cut[1], near.nested[0], near.nested[1]];
    assert_eq!(
        under_floors(&counts, &STACKED_FLOORS),
        Vec::new(),
        "{counts:?}"
    );
}

/// The function holds each tree drawn near the bound in paths from the seeds 20 to 39 to the bound as the reference model does.
///
/// Scenario: 20 trees are drawn from the seeds 20 to 39 by `near::stacked`: a folder of 100 to 1,000 entries, a nested tree, a link to nothing and a link to a file among them at times, and as many links to it as add 10,000 paths, the bound; the folder at times holds one entry more or one fewer, and at times one link more leads to it. Each is given to the function and, in another order, to the model.
///
/// Expected behavior:
/// - for no seed does the function give otherwise than the model;
/// - for no seed is the reading cut at the bound otherwise than where the links would add more than 10,000 paths together;
/// - the trees drawn hold at least their floor of readings cut and of readings not cut, and, among the trees with a nested tree in the folder, of trees that add exactly 10,000 paths and of trees cut.
#[test]
fn the_function_holds_the_trees_near_the_bound_in_paths_of_the_seeds_20_to_39_as_the_model_does() {
    let near = stacked_trees(20..40);

    assert_eq!(near.differs, Vec::new());
    assert_eq!(near.miscut, Vec::new());
    let counts = [near.cut[0], near.cut[1], near.nested[0], near.nested[1]];
    assert_eq!(
        under_floors(&counts, &STACKED_FLOORS),
        Vec::new(),
        "{counts:?}"
    );
}

/// The function holds each tree drawn near the bound in bytes to the bound as the reference model does.
///
/// Scenario: 9 trees are drawn from the seeds 0 to 8 by `near::heavy`: a folder of 1,024 files and eight links to it, which add 1,048,576 bytes, the bound, one name at times a byte longer or shorter. Each is given to the function and, in another order, to the model.
///
/// Expected behavior:
/// - for no seed does the function give otherwise than the model;
/// - for no seed is the reading cut at the bound otherwise than where the links would add more than 1,048,576 bytes together;
/// - the trees drawn hold at least their floor of readings cut and of readings not cut.
#[test]
fn the_function_holds_each_tree_drawn_near_the_bound_in_bytes_as_the_model_does() {
    let mut near = Near::default();

    for seed in 0..9 {
        let mut rng = Rng::with_seed(seed);
        let (entries, would_add) = near::heavy(&mut rng);
        let _ = read_near(
            &mut near,
            seed,
            &mut rng,
            &entries,
            Some(would_add > 1_048_576),
        );
    }

    assert_eq!(near.differs, Vec::new());
    assert_eq!(near.miscut, Vec::new());
    assert_eq!(
        under_floors(&near.cut, &HEAVY_FLOORS),
        Vec::new(),
        "{:?}",
        near.cut
    );
}

/// The function holds each drawn tree whose links lead round to the bound as the reference model does.
///
/// Scenario: 18 trees are drawn from the seeds 9 to 26 by `near::round`: five to nine folders, the name of one opening those of others, that each hold a file, at times a nested tree, and a link to some of the others. Each is given to the function and, in another order, to the model.
///
/// Expected behavior:
/// - for no seed does the function give otherwise than the model;
/// - the trees drawn hold at least their floor of readings cut at the bound and of readings not cut.
#[test]
fn the_function_holds_each_drawn_tree_whose_links_lead_round_as_the_model_does() {
    let mut near = Near::default();

    for seed in 9..27 {
        let mut rng = Rng::with_seed(seed);
        let entries = near::round(&mut rng);
        let _ = read_near(&mut near, seed, &mut rng, &entries, None);
    }

    assert_eq!(near.differs, Vec::new());
    assert_eq!(
        under_floors(&near.cut, &ROUND_FLOORS),
        Vec::new(),
        "{:?}",
        near.cut
    );
}
