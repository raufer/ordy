// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask land` on the fake machine: what `gh` and git answered for
//! real pull requests of this repository, recorded under `cases/land/`, and
//! answers made by hand from those, one changed at a time. `recorded.rs`
//! replays the recordings as they are; `reasons.rs` and `owners.rs` hold
//! each reason that keeps a pull request from landing; `landing.rs` holds
//! the merge, and what `land` does when a program fails; `needs.rs` holds
//! `gh` to its least version through `doctor`.

mod landing;
mod needs;
mod owners;
mod reasons;
mod recorded;

use crate::fake::{Fake, exits};

/// The file that names the check and its app, as committed.
const RULES: &str = include_str!("../../../../../.github/rules.toml");

/// Pull request 83, open, one commit behind `main`, with a held path.
pub(crate) const OPEN_BEHIND: &str = include_str!("../cases/land/open-behind.txt");

/// Pull request 91, merged.
pub(crate) const MERGED: &str = include_str!("../cases/land/merged.txt");

/// Pull request 92, closed, a draft, to merge into another branch.
pub(crate) const CLOSED: &str = include_str!("../cases/land/closed.txt");

/// The head of pull request 83.
pub(crate) const HEAD: &str = "afe4349ab471263e3917b4183d11c3318c4db201";

/// The line of the changed files that names the held path of pull
/// request 83.
const HELD_FILE: &str = "{\"filename\":\".claude/hooks/hook.sh\",\"previous_filename\":null}\n";

/// Returns the clean machine, holding the committed `.github/rules.toml`,
/// that answers each command line of `case` with what follows it there.
pub(crate) fn answering(case: &str) -> Fake {
    let mut fake = Fake::clean().with_file("/r/.github/rules.toml", RULES);
    for (key, printed) in sections(case) {
        fake = fake.answering(&key, exits(0, &printed));
    }
    fake
}

/// Returns each section of a recorded case: the command line after `=== `,
/// and the lines that follow it up to the next such line.
fn sections(case: &str) -> Vec<(String, String)> {
    let mut sections: Vec<(String, String)> = Vec::new();
    for line in case.lines() {
        if let Some(key) = line.strip_prefix("=== ") {
            sections.push((key.to_owned(), String::new()));
        } else if let Some((_, printed)) = sections.last_mut() {
            printed.push_str(line);
            printed.push('\n');
        }
    }
    sections
}

/// Returns `case` with its one `from` made `to`.
pub(crate) fn edited(case: &str, from: &str, to: &str) -> String {
    assert_eq!(case.matches(from).count(), 1, "{from}");
    case.replacen(from, to, 1)
}

/// Pull request 83 made one that may land, by hand: `main` holds no
/// commit that its head does not, and its files hold no held path.
pub(crate) fn may_land() -> String {
    let held = edited(OPEN_BEHIND, "\"behindBy\":1", "\"behindBy\":0");
    let held = edited(&held, HELD_FILE, "");
    edited(&held, "\"changed_files\":31", "\"changed_files\":30")
}

/// The message that pull request 83 lands with: its title and number, the
/// text of its `## Task`, its one `Test-Change` trailer and its one
/// co-author, as the rule of `src/land/message.rs` composes them.
pub(crate) const MESSAGE: [&str; 6] = [
    "fix(xtask): a stop that leaves nothing behind, a call judged by its command, one lock for the program's build, and a guard that reads behind a subcommand of cargo (#83)",
    "",
    "The hooks' clean-up: seven small mends to the hooks' script, the guard and the machine, each with a test that fails without it; then the seven findings of the review of the first head and the six of the follow-up, each mended with a test.",
    "",
    "Test-Change: tools/xtask/src/hook/words/tests.rs::a_dashed_here_document_takes_off_tabs_alone renamed to `a_dashed_here_document_ends_at_its_delimiter_behind_a_tab_and_not_behind_spaces`: its body holds one line behind two spaces and one behind a tab, and nothing of any other character",
    "Co-Authored-By: A Writer <writer@example.org>",
];
