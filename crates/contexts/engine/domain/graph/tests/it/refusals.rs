// SPDX-License-Identifier: MIT OR Apache-2.0
//! A freeze held to refuse what the reference model refuses: drawn graphs with what makes no graph planted in them.

use fastrand::Rng;
use importa_graph::BuildError;

use crate::drawn::{Content, Drawn, LABELS, content};

/// Plants in `content` the fault at `which` of the four that the page
/// states, and returns the refusal that the page gives it, as the model
/// names it and as a freeze does: an edge to a path that is no file; a
/// unit that holds a path that is no file; the first file in two units
/// more; or two units of one name.
///
/// The model names the second unit that it meets, in the order given, that
/// holds a shared file; a freeze names the first two, in the order of
/// their names.
fn planted(content: &mut Content, which: usize) -> (model::Malformed, BuildError) {
    let text = |text: &str| text.to_owned();
    let first = content
        .files
        .first()
        .map_or_else(String::new, |(path, _)| path.clone());
    match which {
        0 => {
            content.edges.push(Drawn {
                from: first,
                to: text("nowhere.py"),
                certain: true,
                loads: 0,
                label: LABELS.first().copied().unwrap_or_default(),
            });
            let path = text("nowhere.py");
            (
                model::Malformed::Edge(path.clone()),
                BuildError::Edge { path },
            )
        }
        1 => {
            content
                .units
                .push((text("stray"), vec![text("nowhere.py")]));
            let (unit, path) = (text("stray"), text("nowhere.py"));
            (
                model::Malformed::Unit(unit.clone(), path.clone()),
                BuildError::Unit { unit, path },
            )
        }
        2 => {
            let held = content
                .units
                .iter()
                .any(|(_, files)| files.contains(&first));
            content.units.push((text("one more"), vec![first.clone()]));
            content.units.push((text("two more"), vec![first.clone()]));
            let mut holders = content
                .units
                .iter()
                .filter(|(_, files)| files.contains(&first));
            let mut names: Vec<String> = holders.by_ref().map(|(name, _)| name.clone()).collect();
            names.sort();
            let mut names = names.into_iter();
            let second = if held { "one more" } else { "two more" };
            (
                model::Malformed::Shared(first.clone(), text(second)),
                BuildError::Shared {
                    path: first,
                    unit: names.next().unwrap_or_default(),
                    other: names.next().unwrap_or_default(),
                },
            )
        }
        _ => {
            content.units.push((text("twice"), Vec::new()));
            content.units.push((text("twice"), Vec::new()));
            let unit = text("twice");
            (
                model::Malformed::Named(unit.clone()),
                BuildError::Named { unit },
            )
        }
    }
}

/// A freeze refuses a drawn graph where the model refuses it, and for the one fault planted as the page names it.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`; a third are left as drawn, a third are given one of the four faults that the page states, each in turn, and a third two of them. Each is given to the reference model as it is, and to a builder in a shuffled order.
///
/// Expected behavior:
/// - a graph left as drawn is one for the model and freezes;
/// - a graph with one fault is refused by the model and by the freeze, each with the refusal of that fault, its path and its names;
/// - a graph with two faults is refused by both.
#[test]
fn a_freeze_refuses_a_drawn_graph_where_the_model_refuses_it() {
    for seed in 0..300 {
        let mut rng = Rng::with_seed(seed);
        let mut content = content(&mut rng);
        let which = usize::try_from(seed / 3 % 4).unwrap();
        let faults = seed % 3;
        let expected = (faults > 0).then(|| planted(&mut content, which));
        if faults == 2 {
            planted(&mut content, (which + 1) % 4);
        }
        let order = content.order(&mut rng);

        let modelled = content.modelled().err();
        let frozen = content.frozen(&order, &mut rng).err();

        match (faults, expected) {
            (1, Some((by_the_model, by_the_freeze))) => {
                assert_eq!(modelled, Some(by_the_model), "seed {seed}");
                assert_eq!(frozen, Some(by_the_freeze), "seed {seed}");
            }
            (0, _) => assert_eq!((modelled, frozen), (None, None), "seed {seed}"),
            _ => assert!(modelled.is_some() && frozen.is_some(), "seed {seed}"),
        }
    }
}
