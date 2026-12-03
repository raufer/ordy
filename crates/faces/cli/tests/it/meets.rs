// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reasons that the questions' leaves list in `errors`, held to the
//! order that the specification's pages give them.

use std::ffi::OsStr;
use std::sync::Arc;

use formats::{Outcome, Reason};
use ordy_cli::{answer, tree};
use run::{InMemory, Unanswered};

use crate::spelt::stated;

/// The specification's page on the questions, whose section 4 names their refusals.
const QUESTIONS: &str = include_str!("../../../../../docs/spec/questions.md");

/// The specification's page on the output, whose 5.3 orders the refusals of every line.
const OUTPUT: &str = include_str!("../../../../../docs/spec/output.md");

/// Returns the item of `page` numbered `item` under the section headed `## <section>.`, or an empty text where there is none.
fn item(page: &str, section: u8, item: u8) -> &str {
    let heading = format!("\n## {section}. ");
    let numbered = format!("\n{item}. ");
    page.split_once(heading.as_str())
        .and_then(|(_, after)| after.split("\n## ").next())
        .and_then(|body| body.split_once(numbered.as_str()))
        .and_then(|(_, after)| after.split('\n').next())
        .unwrap_or_default()
}

/// Returns the names of reasons that `text` writes in backquotes, each once, in the order that it first writes them.
fn reasons(text: &str) -> Vec<&'static str> {
    let mut named: Vec<&'static str> = Vec::new();
    for word in text.split('`').skip(1).step_by(2) {
        if let Some(reason) = Reason::named(word)
            && !named.contains(&reason.name())
        {
            named.push(reason.name());
        }
    }
    named
}

/// Each question lists in `errors` every reason that 4.6 and 4.7 of the page on the questions name, in the order of 4.7.
///
/// Scenario: the reasons of 5.3 of the page on the output, but for `unknown_command`, which a line to a leaf never meets, then those of 4.7 of the page on the questions, are read in the order that the pages write them; those of 4.6, the current folder's, are read too; `why`, `reach` and `dependents` are read from the program's tree.
///
/// Expected behavior:
/// - the pages give fourteen reasons, `invalid_word` first and `names_nothing` last;
/// - each of the six reasons of 4.6 is among them;
/// - each question's `errors` names those fourteen, in that order;
/// - each question meets those six where the current folder is, and states no line for them.
#[test]
fn each_question_lists_every_reason_that_the_page_names_in_its_order() {
    let mut order: Vec<&str> = reasons(item(OUTPUT, 5, 3))
        .into_iter()
        .filter(|name| *name != "unknown_command")
        .collect();
    order.extend(reasons(item(QUESTIONS, 4, 7)));
    let here = reasons(item(QUESTIONS, 4, 6));

    let tree = crate::profile::program();
    let questions: Vec<_> = tree
        .commands()
        .iter()
        .filter(|command| ["why", "reach", "dependents"].contains(&command.leaf().path.as_str()))
        .collect();

    assert_eq!(order.len(), 14);
    assert_eq!(order.first(), Some(&"invalid_word"));
    assert_eq!(order.last(), Some(&"names_nothing"));
    assert_eq!(here.len(), 6);
    assert!(here.iter().all(|name| order.contains(name)), "{here:?}");
    assert_eq!(questions.len(), 3);
    for command in questions {
        let listed: Vec<&str> = command
            .leaf()
            .errors
            .iter()
            .map(|reason| reason.name())
            .collect();
        let mut met: Vec<&str> = command
            .met_here()
            .iter()
            .map(|reason| reason.name())
            .collect();
        let stated: Vec<&str> = command
            .refusing_lines()
            .iter()
            .map(|(reason, _)| reason.name())
            .collect();
        met.sort_unstable();
        let mut folder = here.clone();
        folder.sort_unstable();

        assert_eq!(listed, order, "{}", command.leaf().path);
        assert_eq!(met, folder, "{}", command.leaf().path);
        assert!(!stated.iter().any(|name| here.contains(name)), "{stated:?}");
    }
}

/// Returns the six refusals of a current folder that an engine gives, each with the reason that it is spelled as.
fn of_the_folder() -> [(Unanswered, Reason); 6] {
    let folder = |folder: &str| folder.to_owned();
    [
        (
            Unanswered::NoRepository {
                folder: folder("/tmp"),
            },
            Reason::NoRepository,
        ),
        (
            Unanswered::BareRepository {
                folder: folder("/work/shop.git"),
            },
            Reason::BareRepository,
        ),
        (
            Unanswered::InsideRepository {
                folder: folder("/work/shop/billing"),
                top: folder("/work/shop"),
                resolved: true,
            },
            Reason::InsideRepository,
        ),
        (
            Unanswered::Unreadable {
                folder: folder("/work/locked"),
                why: folder("permission denied"),
            },
            Reason::UnreadableFolder,
        ),
        (
            Unanswered::NotATree {
                folder: folder("/work/torn"),
                path: folder("pkg/core.py"),
                twice: true,
            },
            Reason::NotATree,
        ),
        (
            Unanswered::Unbuilt {
                folder: folder("/work/odd"),
                why: folder("no graph"),
            },
            Reason::UnbuiltGraph,
        ),
    ]
}

/// Each question is refused for its current folder as the engine refuses that folder, for each of the six reasons that the folder alone meets.
///
/// Scenario: for each of the six refusals of a current folder, the program's tree is made over a stand-in that refuses the current folder so and was given no answer to any question; the first example of `why`, `reach` and `dependents` is run as written.
///
/// Expected behavior:
/// - each of the eighteen lines is refused with the reason of its folder's refusal, under its own leaf's command;
/// - each exits with that reason's class.
#[test]
fn each_question_is_refused_for_its_current_folder_as_the_engine_refuses_it() {
    let mut wrong = Vec::new();
    let mut ran = 0;
    for (unanswered, reason) in of_the_folder() {
        let program = tree(Arc::new(InMemory::new().with_unanswered(".", unanswered)));
        for path in ["why", "reach", "dependents"] {
            let leaf = program
                .commands()
                .iter()
                .find(|command| command.leaf().path == path);
            let example = leaf
                .and_then(|command| command.leaf().examples.first())
                .cloned();
            let Some((words, setting)) = example.as_deref().and_then(stated) else {
                wrong.push(format!("`{path}` gives no example that runs"));
                continue;
            };
            let answered = answer(
                &program,
                &words,
                setting.as_deref().map(OsStr::new),
                "1.2.3",
            );
            let refused = match answered.output().outcome() {
                Outcome::Refusal { refusal, .. } => refusal.known(),
                Outcome::Result { .. } => None,
            };
            ran += 1;
            let exit = reason.code().exit_class().number();
            let command = answered.output().command() == format!("ordy {path}");
            if (refused, answered.exit(), command) != (Some(reason), exit, true) {
                wrong.push(format!(
                    "`{path}` for `{}`: {refused:?}, {}",
                    reason.name(),
                    answered.exit()
                ));
            }
        }
    }

    assert_eq!(ran, 18);
    assert_eq!(wrong, Vec::<String>::new());
}
