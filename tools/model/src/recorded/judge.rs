// SPDX-License-Identifier: MIT OR Apache-2.0
//! A reading under given roots held to the recorded answers: for every tree, every order and every file asked, what the reading gives against what Python said, with each difference owed an entry of the list of bounds, and each entry a difference.

use std::collections::{BTreeMap, BTreeSet};

use super::bounds::{States, bound};
use super::expected::{Apart, Gives, apart, expected};
use super::text::{Answer, Recording};
use super::tree::Tree;

/// What holding a reading to a recording found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Judged {
    /// How many statements were judged: one for each tree, each order and
    /// each file asked.
    pub judged: usize,
    /// Each statement on which the reading and the list of bounds are at
    /// odds, said in one line: a difference that no bound names, a
    /// difference of another kind than its bound's, a bound on whose
    /// answer nothing differs, and a statement that has no reading or no
    /// answer.
    pub odds: Vec<String>,
    /// The place in the list of each bound that an answer met.
    pub met: BTreeSet<usize>,
}

/// Returns how a reading may stand apart from Python's answer where
/// `states` says why.
const fn allowed(states: States) -> Apart {
    match states {
        States::Makes => Apart::Made,
        States::Assigned | States::InitWord => Apart::Otherwise,
    }
}

/// Returns the answer among `answers`, those of one order, that a reading
/// which gives the file the module name `module` is held to: the one that
/// ran as that module, and else the first.
fn held_to<'answer>(
    answers: &[&'answer Answer],
    module: Option<&String>,
) -> Option<&'answer Answer> {
    let same = answers
        .iter()
        .find(|answer| answer.module.as_ref() == module);
    same.or(answers.first()).copied()
}

/// Holds `read` to `recording`: for each tree and each order of its
/// roots, `read` gives what each file asked gives under the roots given
/// in that order, and each is compared with what [`expected`] makes of
/// Python's answer. Where the path gives a file by several names, the
/// reading is held to the answer that ran as the module name that it
/// gives the file.
pub fn judge(
    recording: &Recording,
    mut read: impl FnMut(&Tree, &[String]) -> BTreeMap<String, Gives>,
) -> Judged {
    let mut judged = Judged::default();
    for recorded in &recording.trees {
        let tree = &recorded.tree;
        for order in tree.orders() {
            let gives = read(tree, &order);
            let spelled = tree.spelled(&order);
            for question in &recorded.questions {
                judged.judged = judged.judged.saturating_add(1);
                let on_order = question.answers.iter().filter(|(of, _)| *of == order);
                let answers: Vec<&Answer> = on_order.map(|(_, answer)| answer).collect();
                let file = &question.file;
                let read = gives.get(file);
                let module = read.and_then(|read| read.module.as_ref());
                let (Some(read), Some(answer)) = (read, held_to(&answers, module)) else {
                    let odd = format!(
                        "{} {file} on {spelled}: no reading, or no answer",
                        tree.name
                    );
                    judged.odds.push(odd);
                    continue;
                };
                let python = expected(tree, file, answer);
                let named = bound(&tree.name, file, &spelled);
                let differs = apart(&python, read);
                if differs == named.map(|(_, states)| allowed(states)) {
                    judged.met.extend(named.map(|(at, _)| at));
                } else {
                    judged.odds.push(format!(
                        "{} {file} on {spelled}: Python gives {python:?}, the reading {read:?}, apart {differs:?}, and the bound named is {named:?}",
                        tree.name
                    ));
                }
            }
        }
    }
    judged
}
