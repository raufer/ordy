// SPDX-License-Identifier: MIT OR Apache-2.0
//! The census of the recorded files: every tree of the grid and every tree made by hand, with every order of its roots and every file asked, has its answer, and the files hold nothing else.

use std::collections::BTreeSet;

use super::super::{Recording, Tree, families, read, written};
use super::FILES;

/// Returns what `files`, texts by their families' names, owe or hold
/// beyond what [`families`] makes, each in one line: a family with no
/// file, a text that is no recorded file or is not written as the
/// recorder writes it, a tree that is not recorded as it is made or that
/// is not made, and a file asked that lacks an answer on an order of its
/// tree, or has two as one module.
fn owed(files: &[(&str, String)]) -> Vec<String> {
    let mut owed = Vec::new();
    let made = families();
    let named: Vec<&str> = files.iter().map(|(name, _)| *name).collect();
    let families: Vec<&str> = made.iter().map(|(name, _)| *name).collect();
    if named != families {
        owed.push(format!(
            "the files are {named:?}, and the families {families:?}"
        ));
    }
    for ((name, trees), (_, text)) in made.iter().zip(files) {
        let recording = match read(text) {
            Ok(recording) => recording,
            Err(fault) => {
                owed.push(format!("{name}: {fault}"));
                continue;
            }
        };
        if written(&recording) != *text {
            owed.push(format!("{name}: the text is not as the recorder writes it"));
        }
        let recorded: Vec<&Tree> = recording
            .trees
            .iter()
            .map(|recorded| &recorded.tree)
            .collect();
        if recorded.len() != trees.len()
            || recorded.iter().zip(trees).any(|(one, other)| *one != other)
        {
            let by_name = |trees: &mut dyn Iterator<Item = &Tree>| -> BTreeSet<String> {
                trees.map(|tree| tree.name.clone()).collect()
            };
            let lacking = by_name(&mut trees.iter().filter(|tree| !recorded.contains(tree)));
            let beyond = by_name(
                &mut recorded
                    .iter()
                    .copied()
                    .filter(|tree| !trees.contains(tree)),
            );
            owed.push(format!(
                "{name}: the trees are not those made, in their order: {lacking:?} are not recorded as they are made, and {beyond:?} are not made so"
            ));
        }
        owed.extend(
            unanswered(&recording)
                .into_iter()
                .map(|line| format!("{name}: {line}")),
        );
    }
    owed
}

/// Returns each file asked in `recording` that has no answer on an order
/// of its tree, or two that ran as one module, in one line each.
fn unanswered(recording: &Recording) -> Vec<String> {
    let mut lines = Vec::new();
    for recorded in &recording.trees {
        let tree = &recorded.tree;
        let asked: Vec<&String> = recorded
            .questions
            .iter()
            .map(|question| &question.file)
            .collect();
        if asked != tree.asked.iter().collect::<Vec<_>>() {
            lines.push(format!(
                "{}: the questions are not the files asked",
                tree.name
            ));
        }
        for question in &recorded.questions {
            for order in tree.orders() {
                let on_order = question.answers.iter().filter(|(of, _)| *of == order);
                let modules: Vec<_> = on_order.map(|(_, answer)| &answer.module).collect();
                let distinct: BTreeSet<_> = modules.iter().collect();
                if modules.is_empty() || distinct.len() != modules.len() {
                    let spelled = tree.spelled(&order);
                    lines.push(format!(
                        "{} {} on {spelled}: {} answers, as {} modules",
                        tree.name,
                        question.file,
                        modules.len(),
                        distinct.len()
                    ));
                }
            }
        }
    }
    lines
}

/// Returns the committed files, each text owned, so that a test changes
/// one.
fn committed() -> Vec<(&'static str, String)> {
    FILES
        .iter()
        .map(|(name, text)| (*name, (*text).to_owned()))
        .collect()
}

/// Returns the committed files with the text of `family` made by `change`
/// from its recording.
fn changed(family: &str, change: impl Fn(&mut Recording)) -> Vec<(&'static str, String)> {
    let mut files = committed();
    for (name, text) in &mut files {
        if *name == family {
            let mut recording = read(text).unwrap();
            change(&mut recording);
            *text = written(&recording);
        }
    }
    files
}

/// Every tree of the grid and every tree made by hand is recorded as it is made, with an answer for every order and every file asked.
///
/// Scenario: The seven committed files of `tests/python/` are read, and held to the families that the grid and the list of trees made by hand give: the trees of a first part, one for each choice of three of five things with repetition less the one of nothing; those of a part inside an outer package whose name 0, 1, 2 and 3 `__init__.py` bear, of the 220 choices of three of ten states, those of 2 in two files; and the trees made by hand.
///
/// Expected behavior:
/// - nothing is owed: each file is a recorded file, written as the recorder writes it, its trees are those made, in their order, with their roots, their files and the files asked, and each file asked has one answer for each order of its tree and each module that it ran as;
/// - the families hold 34, 35, 75, 45, 30, 35 and 8 trees;
/// - every file names one interpreter.
#[test]
fn every_tree_order_and_question_of_the_grid_and_of_the_trees_made_by_hand_has_its_answer() {
    let files = committed();

    let owed = owed(&files);

    assert_eq!(owed, Vec::<String>::new());
    let counts: Vec<usize> = families().iter().map(|(_, trees)| trees.len()).collect();
    assert_eq!(counts, [34, 35, 75, 45, 30, 35, 8]);
    let interpreters: BTreeSet<String> = files
        .iter()
        .map(|(_, text)| read(text).unwrap().interpreter)
        .collect();
    assert_eq!(interpreters.len(), 1, "{interpreters:?}");
}

/// A recorded text that is cut short is no recorded file.
///
/// Scenario: The committed file of the trees of a first part is cut three ways: its last line is taken off; it is cut after its first 400 lines; and one line of an answer in its middle is taken out, so that its last line counts one answer more than it holds.
///
/// Expected behavior:
/// - the text without its last line is refused at the line after its last, as cut short;
/// - the text of 400 lines is refused at line 401, as cut short;
/// - the text that lacks one line of an answer is refused at its last line, whose counts are not what the text holds.
#[test]
fn a_recorded_text_that_is_cut_short_is_no_recorded_file() {
    let (_, text) = FILES[0];
    let lines: Vec<&str> = text.lines().collect();
    let joined = |lines: &[&str]| format!("{}\n", lines.join("\n"));
    let answer = lines
        .iter()
        .position(|line| line.starts_with("  "))
        .unwrap();

    let without_last = read(&joined(&lines[..lines.len() - 1])).unwrap_err();
    let half = read(&joined(&lines[..400])).unwrap_err();
    let one_less = read(&joined(&[&lines[..answer], &lines[answer + 1..]].concat())).unwrap_err();

    assert_eq!(without_last.line, lines.len());
    assert!(
        without_last.what.starts_with("the text is cut short"),
        "{without_last}"
    );
    assert_eq!(half.line, 401);
    assert!(half.what.starts_with("the text is cut short"), "{half}");
    assert_eq!(one_less.line, lines.len() - 1);
    assert!(
        one_less.what.ends_with("its last line counts otherwise"),
        "{one_less}"
    );
}

/// A recorded text whose first lines are gone, or say otherwise, is no recorded file.
///
/// Scenario: The committed file of the trees made by hand is changed three ways: its first line is taken off; its first 27 lines, the whole opening, are taken off; and the line that names the interpreter is left with no name.
///
/// Expected behavior:
/// - the text without its first line is refused at line 1, where the opening has the licence's line;
/// - the text without its opening is refused at line 1;
/// - the text that names no interpreter is refused at line 4, where the opening names it.
#[test]
fn a_recorded_text_whose_first_lines_are_gone_is_no_recorded_file() {
    let (_, text) = FILES[6];
    let lines: Vec<&str> = text.lines().collect();
    let interpreter = read(text).unwrap().interpreter;

    let without_first = read(&lines[1..].join("\n")).unwrap_err();
    let without_opening = read(&lines[27..].join("\n")).unwrap_err();
    let unnamed = read(&text.replacen(&interpreter, "", 1)).unwrap_err();

    assert_eq!(without_first.line, 1);
    assert_eq!(
        without_first.what,
        concat!(
            "the opening has `# SPDX-License",
            "-Identifier: MIT OR Apache-2.0` here"
        )
    );
    assert_eq!(without_opening.line, 1);
    assert_eq!(unnamed.line, 4);
}

/// What the grid and the trees made by hand do not hold, and what they hold that is not recorded, is owed.
///
/// Scenario: The committed files are changed, one way at a time, through what the reader gives of one file, written again: the answer of one order is dropped from the first question of the first tree of a first part; that tree is given one more empty file; the last tree made by hand is dropped; the first answer of that file is given once more as a module's whose name stands before its own, and then once more as the same module's; and in the text of the trees of a first part the first two lines of answers change places.
///
/// Expected behavior:
/// - the committed files owe nothing;
/// - the dropped answer is owed by its tree, its file and its order, and nothing else is;
/// - the tree with one more file is not recorded as it is made, and is not made so;
/// - the dropped tree is not recorded;
/// - an answer as another module is owed nothing, and two as one module are owed by their order;
/// - the text whose lines changed places is not as the recorder writes it.
#[test]
fn what_the_grid_and_the_trees_made_by_hand_do_not_hold_is_owed() {
    let dropped = changed("first", |recording| {
        recording.trees[0].questions[0].answers.remove(2);
    });
    let grown = changed("first", |recording| {
        let files = &mut recording.trees[0].tree.files;
        files.push(("a/p/y.py".to_owned(), super::super::Text::Nothing));
        files.sort();
    });
    let fewer = changed("hand", |recording| {
        recording.trees.pop();
    });
    let twice = |module: Option<&str>| {
        changed("hand", |recording| {
            let answers = &mut recording.trees[0].questions[0].answers;
            let mut again = answers[0].clone();
            again.1.module = module.map(str::to_owned).or(again.1.module);
            answers.insert(usize::from(module.is_none()), again);
        })
    };
    let mut swapped = committed();
    let lines: Vec<&str> = FILES[0].1.lines().collect();
    let answer = lines
        .iter()
        .position(|line| line.starts_with("  "))
        .unwrap();
    let mut moved = lines.clone();
    moved.swap(answer, answer + 1);
    swapped[0].1 = format!("{}\n", moved.join("\n"));

    assert_eq!(owed(&committed()), Vec::<String>::new());
    assert_eq!(
        owed(&dropped),
        ["first: first-EEE d/u1.py on b>a>c: 0 answers, as 0 modules"]
    );
    assert_eq!(
        owed(&grown),
        [
            "first: the trees are not those made, in their order: {\"first-EEE\"} are not recorded as they are made, and {\"first-EEE\"} are not made so"
        ]
    );
    assert_eq!(
        owed(&fewer),
        [
            "hand: the trees are not those made, in their order: {\"inside-a-regular-package\"} are not recorded as they are made, and {} are not made so"
        ]
    );
    assert_eq!(owed(&twice(Some("another"))), Vec::<String>::new());
    assert_eq!(
        owed(&twice(None)),
        [
            "hand: two-roots-of-one-project one/src/p/r.py on one/src>one/lib: 2 answers, as 1 modules"
        ]
    );
    assert_eq!(
        owed(&swapped),
        ["first: the text is not as the recorder writes it"]
    );
}
