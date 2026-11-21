// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule over a part's language is judged on a file by two of three
//! askings, as it is measured.
//!
//! One answer of such a rule moves by several points between two askings
//! of one file, and an honest file may stand near the floor: one answer
//! alone would fire on honest work. The rules judged so are those that the
//! measurement asks three times ([`thrice`]): a rule of whole files that
//! sends a document and has no labelled case.
//!
//! The verdict is taken as soon as [`QUORUM`] answers agree. The first
//! asking is the round that every rule is in. [`settle`] asks each such
//! rule once more; where the two answers agree, both past the floor or
//! both not, that is the verdict, whatever a third would say, and no third
//! is asked. Only where they differ is the file asked a third time, which
//! decides. So a file costs two requests where its answers agree, and
//! three where they differ. The measurement asks all three, since it shows
//! each.
//!
//! One answer is put in the place of the first: the one that stands
//! [`QUORUM`] from the top of those given, which is past the floor exactly
//! when that many of them are. Each asking keeps its own answer. A file
//! with an answer past the floor has a note that gives them all.
//!
//! Where the far side falls silent, or a tool fails, before a file's
//! verdict is decided, the rule has no answer for that file: fewer answers
//! judge nothing, and the silence is the run's.

use crate::semantic::ask::{Answers, Asker, Question, Recall};
use crate::semantic::calibrate::{QUORUM, TIMES};
use crate::semantic::cases::Case;
use crate::semantic::cases::held::thrice;
use crate::semantic::perch::{Ruled, percent};
use crate::semantic::rules::Rule;

/// Holds one rule of one file that is asked more than once, with the
/// answers given so far.
struct Place<'r> {
    /// The index of the file's question in the first round.
    question: usize,
    /// The index of the rule among that question's.
    put: usize,
    /// The rule.
    rule: &'r Rule,
    /// The answer of each asking, in the order asked.
    given: Vec<Ruled>,
}

impl Place<'_> {
    /// Returns whether the answers given decide the verdict: [`QUORUM`] of
    /// them fire, or so many are quiet that [`QUORUM`] of the [`TIMES`]
    /// cannot fire.
    fn decided(&self) -> bool {
        let sure = |ruled: &Ruled| ruled.answers.first().map_or(0, |answer| answer.sure);
        let fire = (self.given.iter())
            .filter(|ruled| sure(ruled) > self.rule.floor * 100)
            .count();
        fire >= QUORUM || self.given.len() - fire > TIMES - QUORUM
    }
}

/// Asks again each rule of `questions` that is judged by [`QUORUM`] of
/// [`TIMES`] askings, until its verdict is decided, and returns `first`,
/// the answers of the first round, with each such rule's answer settled
/// from those given, and with what the further rounds cost and how they
/// failed. A note for each file with an answer past its rule's floor is
/// added to `notes`. `cases` is every labelled case.
#[must_use]
pub fn settle(
    asker: &Asker<'_>,
    questions: &[Question<'_>],
    cases: &[Case],
    mut first: Answers,
    notes: &mut Vec<String>,
) -> Answers {
    let mut places = Vec::new();
    for (question, file) in questions.iter().enumerate() {
        for (put, asked) in file.puts.iter().enumerate() {
            let slot = first.ruled.get_mut(question);
            let answer = slot.and_then(|slot| slot.get_mut(put));
            // Until its verdict is decided, the rule has no answer here.
            let given = answer.filter(|_| thrice(asked.rule, cases));
            if let Some(given) = given.and_then(Option::take) {
                places.push(Place {
                    question,
                    put,
                    rule: asked.rule,
                    given: vec![given],
                });
            }
        }
    }
    for turn in 1..TIMES {
        let open: Vec<usize> = (0..places.len())
            .filter(|at| places.get(*at).is_some_and(|place| !place.decided()))
            .collect();
        if open.is_empty() || first.unanswered.is_some() || !first.failures.is_empty() {
            break;
        }
        let (again, stands) = round(questions, &places, &open);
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
        for (at, question, put) in stands {
            let answered = more.ruled.get(question).and_then(|ruled| ruled.get(put));
            if let (Some(place), Some(Some(ruled))) = (places.get_mut(at), answered) {
                place.given.push(ruled.clone());
            }
        }
    }
    for place in places.iter().filter(|place| place.decided()) {
        let slot = first.ruled.get_mut(place.question);
        let file = questions.get(place.question);
        if let (Some(slot), Some(file)) = (slot.and_then(|slot| slot.get_mut(place.put)), file) {
            let (settled, note) = middle(&file.path, place.rule, &place.given);
            *slot = Some(settled);
            notes.extend(note);
        }
    }
    first
}

/// Returns the questions of one further round: each file of the `places`
/// at `open` with its rules among them, and, for each such place, its
/// index, the index of its file among those questions, and the index of
/// its rule among that file's.
fn round<'r>(
    questions: &[Question<'r>],
    places: &[Place<'r>],
    open: &[usize],
) -> (Vec<Question<'r>>, Vec<(usize, usize, usize)>) {
    let mut again: Vec<(usize, Question<'r>)> = Vec::new();
    let mut stands = Vec::new();
    for at in open {
        let Some(place) = places.get(*at) else {
            continue;
        };
        let file = questions.get(place.question);
        let put = file.and_then(|file| file.puts.get(place.put));
        let (Some(file), Some(put)) = (file, put) else {
            continue;
        };
        let asked = again
            .iter()
            .position(|(question, _)| *question == place.question);
        let asked = asked.unwrap_or_else(|| {
            let puts = Vec::new();
            let (path, text) = (file.path.clone(), file.text.clone());
            again.push((place.question, Question { path, text, puts }));
            again.len() - 1
        });
        if let Some((_, question)) = again.get_mut(asked) {
            stands.push((*at, asked, question.puts.len()));
            question.puts.push(put.clone());
        }
    }
    let again = again.into_iter().map(|(_, question)| question).collect();
    (again, stands)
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
        let verdict = if settled > floor {
            "fires"
        } else {
            "stays quiet"
        };
        let by = if given.len() < TIMES {
            ": the two agree, and no third is asked".to_owned()
        } else {
            format!(", by {QUORUM} of the {TIMES}")
        };
        format!(
            "`{}` `{path}` was asked {} times: {} against a floor of {}%, so it {verdict}{by}.",
            rule.id,
            given.len(),
            shown.join(", "),
            rule.floor
        )
    });
    (ruled, note)
}
