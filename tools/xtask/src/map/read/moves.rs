// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which sections of the map stay where a section is out of its place: a longest run of them, in the text's order, whose ranks rise.

/// Returns, for each of `ranks` in the text's order, whether its section
/// stays: it is one of a longest run whose ranks rise, of several such runs
/// the one that keeps the earliest sections.
pub(super) fn kept<T: Ord>(ranks: &[&T]) -> Vec<bool> {
    let mut longest: Vec<usize> = vec![1; ranks.len()];
    for (index, rank) in ranks.iter().enumerate().rev() {
        let from_here = longest
            .iter()
            .zip(ranks)
            .skip(index + 1)
            .filter(|(_, later)| *later > rank)
            .map(|(length, _)| length + 1)
            .max()
            .unwrap_or(1);
        if let Some(slot) = longest.get_mut(index) {
            *slot = from_here;
        }
    }
    // The first section of each length, from the longest down, is the next
    // that stays: a later one of that length could not rank below it, since
    // the two would then start a longer run.
    let mut wanted = longest.iter().copied().max().unwrap_or(0);
    longest
        .iter()
        .map(|length| {
            let keep = wanted > 0 && *length == wanted;
            if keep {
                wanted -= 1;
            }
            keep
        })
        .collect()
}
