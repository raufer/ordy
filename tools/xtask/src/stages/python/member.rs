// SPDX-License-Identifier: MIT OR Apache-2.0
//! The member: its folder and its one configuration, whether a change
//! touches it, and what a stage finds where it can start no tool.

use std::sync::OnceLock;

use crate::context::Context;
use crate::finding::Outcome;
use crate::stage::Decision;
use crate::stages::at_file;
use crate::system::System;

/// The member's folder, from the root.
pub const MEMBER: &str = "python";

/// The member's one configuration, from its folder.
pub const PROJECT: &str = "pyproject.toml";

/// What a stage of the member adds to its note where there is no member.
pub const ABSENT: &str = "It judged nothing: the repository holds no `python/`.";

/// Holds what a stage of the member adds to its note, once it has run.
#[derive(Debug, Default)]
pub struct Said(OnceLock<String>);

impl Said {
    /// Keeps `text` as what the stage adds to its note; the first text stays.
    pub fn say(&self, text: &str) {
        self.0.get_or_init(|| text.to_owned());
    }

    /// Returns what the stage adds to its note, if it said anything.
    #[must_use]
    pub fn said(&self) -> Option<String> {
        self.0.get().cloned()
    }
}

/// Returns what a stage of the member finds where it can start no tool, or
/// `None` when the member has its `pyproject.toml`. A repository with no
/// `python/` holds nothing to judge: the stage is clean, and `said` says
/// why. A folder that holds files and no project is a finding.
#[must_use]
pub fn without_member(context: &Context, system: &dyn System, said: &Said) -> Option<Outcome> {
    let folder = context.root.join(MEMBER);
    if system.read(&folder.join(PROJECT)).is_ok() {
        return None;
    }
    if system.list(&folder).is_empty() {
        said.say(ABSENT);
        return Some(Outcome::default());
    }
    Some(Outcome::found(vec![at_file(
        "uv",
        &format!("{MEMBER}/{PROJECT}"),
        &format!(
            "The folder `{MEMBER}/` holds files and no `{PROJECT}`, so no tool of the member was started."
        ),
        &format!("Restore `{MEMBER}/{PROJECT}`, or remove the folder."),
    )]))
}

/// Returns whether the change touches the member, the decision of each of
/// its stages.
#[must_use]
pub fn decision(context: &Context) -> Decision {
    if context.change.touches(&format!("{MEMBER}/")) {
        Decision::Run
    } else {
        Decision::Skip(
            context
                .change
                .untouched(&format!("nothing under `{MEMBER}/`")),
        )
    }
}
