// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule over a part's language is asked as it is measured: three times
//! of each file, and it fires where two of the three answers fire.
//!
//! One answer of such a rule moves by several points between two askings
//! of one file, and an honest file may stand near the floor: one answer
//! alone would fire on honest work. The rules asked so are those that the
//! measurement asks so ([`thrice`]): a rule of whole files that sends a
//! document and has no labelled case.
//!
//! The first asking is the round that every rule is in. [`settle`] asks
//! each such rule again, until it has been asked [`TIMES`] times, and puts
//! one answer in the place of the first: the one that stands [`QUORUM`]
//! from the top, which is past the floor exactly when that many of them
//! are. Each asking keeps its own answer. A file with an answer past the
//! floor has a note that gives them all.
//!
//! Where the far side falls silent, or a tool fails, before a rule has
//! been asked every time, the rule has no answer for its files: fewer
//! answers judge nothing.

use crate::semantic::ask::{Answers, Asker, Question, Recall};
use crate::semantic::calibrate::{QUORUM, TIMES};
use crate::semantic::cases::Case;
use crate::semantic::cases::held::thrice;
use crate::semantic::perch::{Ruled, percent};
use crate::semantic::rules::Rule;

/// Holds where one answer to settle stands: among the first round's, and
/// among those of the questions that are asked again.
struct Place {
    /// The index of the file's question in the first round.
    question: usize,
    /// The index of the rule among that question's.
    put: usize,
    /// The index of the file's question among those asked again.
    again: usize,
    /// The index of the rule among that question's.
    turn: usize,
}

/// Asks again each rule of `questions` that is asked [`TIMES`] times, and
/// returns `first`, the answers of the first round, with each such rule's
/// answer settled from them all, and with what the further rounds cost and
/// how they failed. A note for each file with an answer past its rule's
/// floor is added to `notes`. `cases` is every labelled case.
#[must_use]
pub fn settle(
    asker: &Asker<'_>,
    questions: &[Question<'_>],
    cases: &[Case],
    mut first: Answers,
    notes: &mut Vec<String>,
) -> Answers {
    let (again, places) = again(questions, cases, &first);
    if places.is_empty() {
        return first;
    }
    let mut whole = first.unanswered.is_none() && first.failures.is_empty();
    let mut rounds = Vec::new();
    for turn in 1..TIMES {
        if !whole {
            break;
        }
        let turn = u8::try_from(turn).unwrap_or(u8::MAX);
        let more = asker.answer(&again, Recall::Again(turn));
        first.scans += more.scans;
        first.recalled += more.recalled;
        first.requests += more.requests;
        first.cost += more.cost;
        first.failures.extend(more.failures.iter().cloned());
        if first.unanswered.is_none() {
            first.unanswered.clone_from(&more.unanswered);
        }
        whole = more.unanswered.is_none() && more.failures.is_empty();
        rounds.push(more);
    }
    for place in &places {
        let file = questions.get(place.question);
        let rule = file.and_then(|file| Some(file.puts.get(place.put)?.rule));
        let slot = first.ruled.get_mut(place.question);
        let (Some(slot), Some(file), Some(rule)) =
            (slot.and_then(|slot| slot.get_mut(place.put)), file, rule)
        else {
            continue;
        };
        // Until every asking is in, the rule has no answer for the file.
        let mut given: Vec<Ruled> = slot.take().into_iter().collect();
        let further = |round: &Answers| round.ruled.get(place.again)?.get(place.turn)?.clone();
        given.extend(rounds.iter().filter_map(further));
        if whole && given.len() == TIMES {
            let (settled, note) = middle(&file.path, rule, &given);
            *slot = Some(settled);
            notes.extend(note);
        }
    }
    first
}

/// Returns the questions to ask again, each file with the rules of it that
/// are asked [`TIMES`] times and that `first` holds an answer of, and the
/// place of each such answer.
fn again<'r>(
    questions: &[Question<'r>],
    cases: &[Case],
    first: &Answers,
) -> (Vec<Question<'r>>, Vec<Place>) {
    let mut again = Vec::new();
    let mut places = Vec::new();
    for (question, file) in questions.iter().enumerate() {
        let answered = |put: usize| {
            let ruled = first.ruled.get(question).and_then(|ruled| ruled.get(put));
            ruled.is_some_and(Option::is_some)
        };
        let puts: Vec<usize> = (0..file.puts.len())
            .filter(|put| {
                let put_to = file.puts.get(*put);
                put_to.is_some_and(|put_to| thrice(put_to.rule, cases)) && answered(*put)
            })
            .collect();
        if puts.is_empty() {
            continue;
        }
        for (turn, put) in puts.iter().enumerate() {
            places.push(Place {
                question,
                put: *put,
                again: again.len(),
                turn,
            });
        }
        again.push(Question {
            path: file.path.clone(),
            text: file.text.clone(),
            puts: (puts.iter())
                .filter_map(|put| file.puts.get(*put).cloned())
                .collect(),
        });
    }
    (again, places)
}

/// Returns the one answer of `rule` for the file at `path` that stands for
/// those `given`, one for each asking, and the note that gives them all
/// when one of them is past the rule's floor.
fn middle(path: &str, rule: &Rule, given: &[Ruled]) -> (Ruled, Option<String>) {
    let answers = given.iter().map(|ruled| ruled.answers.first());
    let sure: Vec<u32> = answers
        .clone()
        .map(|answer| answer.map_or(0, |answer| answer.sure))
        .collect();
    let mut ordered = sure.clone();
    ordered.sort_unstable_by(|left, right| right.cmp(left));
    // The answer that stands the quorum from the top fires exactly when
    // that many of them do.
    let settled = ordered.get(QUORUM.saturating_sub(1)).copied().unwrap_or(0);
    let floor = rule.floor * 100;
    let stands = (answers.flatten()).find(|answer| answer.sure == settled && settled > 0);
    let ruled = Ruled {
        rule: rule.id.clone(),
        read: given.first().map_or(0, |ruled| ruled.read),
        answers: stands.cloned().into_iter().collect(),
    };
    let note = sure.iter().any(|sure| *sure > floor).then(|| {
        let shown: Vec<String> = (sure.iter())
            .map(|sure| format!("{}%", percent(*sure)))
            .collect();
        format!(
            "`{}` `{path}` was asked {TIMES} times: {} against a floor of {}%, so it {}, by {QUORUM} of the {TIMES}.",
            rule.id,
            shown.join(", "),
            rule.floor,
            if settled > floor { "fires" } else { "stays quiet" }
        )
    });
    (ruled, note)
}
