// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine in memory: what stands for the engine in tests.

use std::collections::BTreeMap;

use super::asked::Asked;
use super::port::Engine;
use crate::check::{Judged, Unjudged};
use crate::compatible::{Checked, Unchecked};
use crate::profile::Profile;
use crate::question::{Chain, Members, Question, Unanswered, Unasked};

/// Names the question that an answer in memory is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Of {
    /// `reach`.
    Reach,
    /// `dependents`.
    Dependents,
}

/// Holds an engine in memory: what a test states that the engine answers of each folder, and of each question asked from it.
///
/// It answers what it was given and composes nothing: a question that it
/// was given no answer for is refused as the profile of its folder was
/// given as refused, and a folder that it was given nothing for is not
/// there. A profile at a revision is answered as it was given for that
/// folder and revision, and else as the profile of the folder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InMemory {
    answers: BTreeMap<String, Result<Profile, Unanswered>>,
    at_revisions: BTreeMap<(String, String), Result<Profile, Unanswered>>,
    chains: BTreeMap<(String, Question), Result<Chain, Unasked>>,
    members: BTreeMap<(String, Of, Question), Result<Members, Unasked>>,
    checks: BTreeMap<(String, Option<String>), Result<Checked, Unchecked>>,
    judged: BTreeMap<Judging, Result<Judged, Unjudged>>,
}

/// What a check in the native reading is asked of: the folder, the head's
/// revision where one is named, and the base where one is named.
type Judging = (String, Option<String>, Option<String>);

impl InMemory {
    /// Returns an engine that holds no folder.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            answers: BTreeMap::new(),
            at_revisions: BTreeMap::new(),
            chains: BTreeMap::new(),
            members: BTreeMap::new(),
            checks: BTreeMap::new(),
            judged: BTreeMap::new(),
        }
    }

    /// Returns the engine, which answers the check in the native reading of
    /// the folder `folder`, at the head that `at` names and against the
    /// base that `base` names, with `answer`.
    #[must_use]
    pub fn with_judged(
        mut self,
        folder: impl Into<String>,
        (at, base): (Option<&str>, Option<&str>),
        answer: Result<Judged, Unjudged>,
    ) -> Self {
        let asked = (
            folder.into(),
            at.map(str::to_owned),
            base.map(str::to_owned),
        );
        self.judged.insert(asked, answer);
        self
    }

    /// Returns the engine with `profile` as the profile of the graph under `folder`, in place of what stood there.
    #[must_use]
    pub fn with_profile(mut self, folder: impl Into<String>, profile: Profile) -> Self {
        self.answers.insert(folder.into(), Ok(profile));
        self
    }

    /// Returns the engine with `unanswered` as why the question of the graph under `folder` has no answer, in place of what stood there.
    #[must_use]
    pub fn with_unanswered(mut self, folder: impl Into<String>, unanswered: Unanswered) -> Self {
        self.answers.insert(folder.into(), Err(unanswered));
        self
    }

    /// Returns the engine with `unanswered` as why the profile of the graph under `folder` at the revision `revision` has no answer, in place of what stood there.
    #[must_use]
    pub fn with_unanswered_at(
        mut self,
        folder: impl Into<String>,
        revision: impl Into<String>,
        unanswered: Unanswered,
    ) -> Self {
        self.at_revisions
            .insert((folder.into(), revision.into()), Err(unanswered));
        self
    }

    /// Returns the engine with `answer` as what `why` answers of `question` from `folder`, in place of what stood there.
    #[must_use]
    pub fn with_why(
        mut self,
        folder: impl Into<String>,
        question: Question,
        answer: Result<Chain, Unasked>,
    ) -> Self {
        self.chains.insert((folder.into(), question), answer);
        self
    }

    /// Returns the engine with `answer` as what `reach` answers of `question` from `folder`, in place of what stood there.
    #[must_use]
    pub fn with_reach(
        mut self,
        folder: impl Into<String>,
        question: Question,
        answer: Result<Members, Unasked>,
    ) -> Self {
        self.members
            .insert((folder.into(), Of::Reach, question), answer);
        self
    }

    /// Returns the engine with `answer` as what `dependents` answers of `question` from `folder`, in place of what stood there.
    #[must_use]
    pub fn with_dependents(
        mut self,
        folder: impl Into<String>,
        question: Question,
        answer: Result<Members, Unasked>,
    ) -> Self {
        self.members
            .insert((folder.into(), Of::Dependents, question), answer);
        self
    }

    /// Returns what was given for `question` of `of` from the folder that `asked` names, and no such folder where nothing was.
    /// Returns the engine, answering `check` of `folder`, with the file that `file` names or with none named, with `answer`; any other folder or file is refused as `profile` refuses its folder.
    #[must_use]
    pub fn with_check(
        mut self,
        folder: impl Into<String>,
        file: Option<&str>,
        answer: Result<Checked, Unchecked>,
    ) -> Self {
        self.checks
            .insert((folder.into(), file.map(str::to_owned)), answer);
        self
    }

    fn members(&self, asked: &Asked, of: Of, question: &Question) -> Result<Members, Unasked> {
        self.members
            .get(&(asked.folder().to_owned(), of, question.clone()))
            .cloned()
            .unwrap_or_else(|| Err(self.unasked(asked)))
    }

    /// Returns why a question from the folder that `asked` names, which the engine was given no answer for, has none: why the profile of the folder has none, where that was given, and no such folder otherwise.
    fn unasked(&self, asked: &Asked) -> Unasked {
        self.answers
            .get(asked.folder())
            .and_then(|answer| answer.as_ref().err())
            .cloned()
            .unwrap_or_else(|| absent(asked))
            .into()
    }
}

/// Returns why a question of a folder that an engine in memory was given nothing for has no answer: no folder is there.
fn absent(asked: &Asked) -> Unanswered {
    Unanswered::NoSuchFolder {
        folder: asked.folder().to_owned(),
    }
}

impl Engine for InMemory {
    fn profile(&self, asked: &Asked) -> Result<Profile, Unanswered> {
        let at = asked
            .revision()
            .map(|revision| (asked.folder().to_owned(), revision.to_owned()));
        at.and_then(|at| self.at_revisions.get(&at))
            .or_else(|| self.answers.get(asked.folder()))
            .cloned()
            .unwrap_or_else(|| Err(absent(asked)))
    }

    fn why(&self, asked: &Asked, question: &Question) -> Result<Chain, Unasked> {
        self.chains
            .get(&(asked.folder().to_owned(), question.clone()))
            .cloned()
            .unwrap_or_else(|| Err(self.unasked(asked)))
    }

    fn reach(&self, asked: &Asked, question: &Question) -> Result<Members, Unasked> {
        self.members(asked, Of::Reach, question)
    }

    fn dependents(&self, asked: &Asked, question: &Question) -> Result<Members, Unasked> {
        self.members(asked, Of::Dependents, question)
    }

    fn check(&self, asked: &Asked, file: Option<&str>) -> Result<Checked, Unchecked> {
        let key = (asked.folder().to_owned(), file.map(str::to_owned));
        self.checks.get(&key).cloned().unwrap_or_else(|| {
            let unanswered = self
                .answers
                .get(asked.folder())
                .and_then(|answer| answer.as_ref().err())
                .cloned()
                .unwrap_or_else(|| absent(asked));
            Err(unanswered.into())
        })
    }

    fn judge(&self, asked: &Asked, base: Option<&str>) -> Result<Judged, Unjudged> {
        let key = (
            asked.folder().to_owned(),
            asked.revision().map(str::to_owned),
            base.map(str::to_owned),
        );
        self.judged.get(&key).cloned().unwrap_or_else(|| {
            let unanswered = self
                .answers
                .get(asked.folder())
                .and_then(|answer| answer.as_ref().err())
                .cloned()
                .unwrap_or_else(|| absent(asked));
            Err(Unjudged::of(unanswered, crate::check::Side::Head))
        })
    }
}
