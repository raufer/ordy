// SPDX-License-Identifier: MIT OR Apache-2.0
//! A row of bits, held equal to a set of numbers.

use std::collections::BTreeSet;

use fastrand::Rng;

use crate::id::Id;
use crate::select::row::Row;
use crate::{FileId, Head};

/// The places that a drawn row takes some of: on both sides of where each
/// number of 64 places ends.
const PLACES: [u32; 10] = [0, 1, 62, 63, 64, 65, 127, 128, 191, 300];

/// Returns the file at `place`.
fn file(place: u32) -> FileId<Head> {
    FileId::at(place)
}

/// Returns the row of `places`.
fn row(places: &BTreeSet<u32>) -> Row<FileId<Head>> {
    places.iter().copied().map(file).collect()
}

/// A row holds what is put in it, lists it in order, and joins as the sets of its places do.
///
/// Scenario: over the seeds 0 to 999, two sets of some of ten places, on both sides of where each number of 64 ends, are drawn, and a row made of each in a drawn order.
///
/// Expected behavior:
/// - a place is new to a row the first time that it is put there, and not again;
/// - the row holds each place of its set and no other, and lists them in order;
/// - the union, the intersection and the difference of the two rows are equal to the rows of those of the two sets, so that two rows of the same places are equal.
#[test]
fn a_row_holds_lists_and_joins_as_the_set_of_its_places() {
    for seed in 0..1000 {
        let mut rng = Rng::with_seed(seed);
        let mut draw = || -> BTreeSet<u32> { PLACES.into_iter().filter(|_| rng.bool()).collect() };
        let (one, two) = (draw(), draw());
        let mut places: Vec<u32> = one.iter().copied().collect();
        rng.shuffle(&mut places);

        let mut filled = Row::none();
        let new: Vec<bool> = places
            .iter()
            .chain(&places)
            .map(|place| filled.insert(file(*place)))
            .collect();

        let (first, again) = new.split_at(places.len());
        assert!(first.iter().all(|new| *new), "{seed}: {new:?}");
        assert!(again.iter().all(|new| !new), "{seed}: {new:?}");
        assert_eq!(filled, row(&one), "{seed}");
        for place in 0..400 {
            assert_eq!(filled.contains(file(place)), one.contains(&place), "{seed}");
        }
        let listed: Vec<u32> = filled.iter().map(FileId::index).collect();
        assert!(listed.iter().eq(&one), "{seed}: {listed:?}");
        assert_eq!(row(&one).union(&row(&two)), row(&(&one | &two)), "{seed}");
        assert_eq!(
            row(&one).intersection(&row(&two)),
            row(&(&one & &two)),
            "{seed}"
        );
        assert_eq!(
            row(&one).difference(&row(&two)),
            row(&(&one - &two)),
            "{seed}"
        );
    }
}
