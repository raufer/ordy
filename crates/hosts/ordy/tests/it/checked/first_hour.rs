// SPDX-License-Identifier: MIT OR Apache-2.0
//! The first minute of the case `docs/spec/cases/u01-first-hour.md`: its second layer run by the program over the history that it states, each line's exit held, and the line's new and owed breaches held to the first layer's judgment of the head.
//!
//! The case's two layers are its blocks fenced as `toml layer-1` and
//! `toml layer-2`, each from the line that opens it to the next line that
//! is a fence alone, as the case writes them; `tools/replay` reads them as a
//! parser of Markdown does, and holds the first layer on the model.

use std::path::Path;
use std::process::Output;

use toml::de::{DeTable, DeValue};

use super::{fingerprints, recorded};
use crate::lines::git;
use crate::profile::{fresh, placed, ran};

/// The case, as the tree holds it.
const CASE: &str = include_str!("../../../../../../docs/spec/cases/u01-first-hour.md");

/// The rule whose breaches the first layer judges on the head.
const CYCLE: &str = "ordy/no-cycle-at-import";

/// The pairs of files of a rule's breaches, each by its two files.
type Pairs = Vec<Vec<String>>;

/// What the program printed for a line, by the line's words.
type Printed = Vec<(Vec<String>, Output)>;

/// Returns the text of the case's block whose info string is `info`: the lines between the fence that opens it and the next fence.
fn block(info: &str) -> String {
    let opening = format!("```{info}");
    CASE.lines()
        .skip_while(|line| *line != opening)
        .skip(1)
        .take_while(|line| *line != "```")
        .flat_map(|line| [line, "\n"])
        .collect()
}

/// Returns the value at `key` of `table`.
fn at<'a, 't>(table: &'a DeTable<'t>, key: &str) -> Result<&'a DeValue<'t>, String> {
    table
        .iter()
        .find(|(name, _)| name.get_ref() == key)
        .map(|(_, value)| value.get_ref())
        .ok_or_else(|| format!("the case's table lacks `{key}`"))
}

/// Returns the text of `value`.
fn text<'a>(value: &'a DeValue<'_>) -> Result<&'a str, String> {
    value.as_str().ok_or_else(|| format!("no text: {value:?}"))
}

/// Returns the tables of the list `value`.
fn tables<'a, 't>(value: &'a DeValue<'t>) -> Result<Vec<&'a DeTable<'t>>, String> {
    let list = value
        .as_array()
        .ok_or_else(|| format!("no list: {value:?}"))?;
    Ok(list
        .iter()
        .filter_map(|item| item.get_ref().as_table())
        .collect())
}

/// Returns each file of the table `value`, by its path, with its text.
fn files<'a>(value: &'a DeValue<'_>) -> Result<Vec<(&'a str, &'a str)>, String> {
    let table = value
        .as_table()
        .ok_or_else(|| format!("no table: {value:?}"))?;
    table
        .iter()
        .map(|(path, file)| Ok((path.get_ref().as_ref(), text(file.get_ref())?)))
        .collect()
}

/// Returns the pairs that the first layer judges new on the head, and those it judges owed, each by its two files.
fn judged(layer: &DeTable<'_>) -> Result<(Pairs, Pairs), String> {
    let (mut new, mut owed) = (Vec::new(), Vec::new());
    for judgment in tables(at(layer, "judged")?)? {
        if text(at(judgment, "rule")?)? != CYCLE || text(at(judgment, "on")?)? != "head" {
            continue;
        }
        for breach in tables(at(judgment, "breaches")?)? {
            let pair = vec![
                text(at(breach, "first")?)?.to_owned(),
                text(at(breach, "second")?)?.to_owned(),
            ];
            match text(at(breach, "state")?)? {
                "new" => new.push(pair),
                _ => owed.push(pair),
            }
        }
    }
    Ok((new, owed))
}

/// Makes at `folder`, as the user whose home is `home`, the history that `history` states and the working tree that `tree` gives: one commit of `history.commit`'s files, which `HEAD` and the remote's default branch name, `refs/remotes/<remote>/HEAD` pointing at that branch; then the working tree's files, each as `tree` gives it, recorded in no commit. Returns whether `git` made each.
fn made(
    (folder, home): (&Path, &Path),
    history: &DeTable<'_>,
    tree: &DeValue<'_>,
) -> Result<Vec<bool>, String> {
    let (remote, branch) = (text(at(history, "remote")?)?, text(at(history, "branch")?)?);
    let ran = |words: &[&str]| git(folder, home, words).map_err(|error| error.to_string());
    let mut made = vec![ran(&["init", "--quiet"])?];
    for (path, file) in files(at(history, "commit")?)? {
        placed(folder, path, file).map_err(|error| error.to_string())?;
    }
    let tracking = format!("refs/remotes/{remote}/{branch}");
    let pointer = format!("refs/remotes/{remote}/HEAD");
    for words in [
        &["add", "--all"][..],
        &["commit", "--quiet", "--no-verify", "-m", "base"],
        &["update-ref", &tracking, "HEAD"],
        &["symbolic-ref", &pointer, &tracking],
    ] {
        made.push(ran(words)?);
    }
    for (path, file) in files(tree)? {
        placed(folder, path, file).map_err(|error| error.to_string())?;
    }
    Ok(made)
}

/// Returns what the program printed for each command line of the second layer `layer`, by its words, run in `folder` as the user whose home is `home`, with each line whose exit is not the one that the case states.
fn answered(
    (folder, home): (&Path, &Path),
    layer: &DeTable<'_>,
) -> Result<(Vec<String>, Printed), String> {
    let (mut wrong, mut answered) = (Vec::new(), Vec::new());
    for command in tables(at(layer, "commands")?)? {
        let words = at(command, "words")?
            .as_array()
            .ok_or("no list of words")?
            .iter()
            .map(|word| text(word.get_ref()).map(str::to_owned))
            .collect::<Result<Vec<String>, String>>()?;
        let exit = at(command, "exit")?
            .as_integer()
            .map(toml::de::DeInteger::as_str);
        let printed = ran(
            env!("CARGO_BIN_EXE_ordy"),
            &words,
            folder,
            &[("HOME", home)],
        )
        .map_err(|error| error.to_string())?;
        let code = printed.status.code().map(|code| code.to_string());
        if code.as_deref() != exit {
            let line = text(at(command, "line")?)?;
            wrong.push(format!("`{line}` exits {code:?}"));
        }
        answered.push((words, printed));
    }
    Ok((wrong, answered))
}

/// Each line of the case's first minute exits as the case states, over the history that it states, and the program's new and owed breaches are the first layer's.
///
/// Scenario: the case's second layer is read: its history, one commit that `HEAD` and `origin/main` name, `refs/remotes/origin/HEAD` pointing at `origin/main`, made with `git`, and its tree written over it as the working tree; each of its command lines is run by the program, by the words that the case states, in that repository.
///
/// Expected behavior:
/// - the second layer waits for no section of a page;
/// - each line exits as the case states, `4`;
/// - the line of `ordy check` is a result whose new breaches of `ordy/no-cycle-at-import` are the pairs that the first layer judges new on the head, and whose owed breaches are those it judges owed, and the rendering of `--human` names each file of each new pair;
/// - the new breach's cause is the one import that `wallet.py` adds, of `vouchers.py`;
/// - `ordy/no-missing-import` is kept, with nothing new or owed, and no missing import left undecided.
#[test]
fn each_line_of_the_first_minute_exits_as_the_case_states_and_its_breaches_are_the_first_layer_s() {
    let (first, second) = (block("toml layer-1"), block("toml layer-2"));
    let first = DeTable::parse(&first).unwrap();
    let second = DeTable::parse(&second).unwrap();
    let layer = second.get_ref();
    let history = at(layer, "history").unwrap().as_table().unwrap();
    let (folder, home) = fresh("first-hour").unwrap();
    let made = made((&folder, &home), history, at(layer, "tree").unwrap()).unwrap();
    let (new, owed) = judged(first.get_ref()).unwrap();

    let (wrong, answered) = answered((&folder, &home), layer).unwrap();

    assert!(made.iter().all(|made| *made), "{made:?}");
    let waits = at(layer, "waits_for").unwrap().as_array();
    assert!(waits.is_some_and(|waits| waits.is_empty()));
    assert_eq!(wrong, Vec::<String>::new());
    let printed = |asked: &[&str]| {
        let (_, printed) = answered.iter().find(|(words, _)| *words == asked).unwrap();
        printed
    };
    let record = recorded(printed(&["check"])).unwrap();
    assert_eq!(fingerprints(&record), (new.clone(), owed));
    let missing = record
        .rules
        .items()
        .iter()
        .find(|rule| rule.id == "ordy/no-missing-import")
        .unwrap();
    assert_eq!(missing.verdict, formats::Verdict::Kept);
    let counts = missing.counts.as_ref().unwrap();
    let new_and_owed = (
        counts.new.certain + counts.new.possible,
        counts.owed.certain + counts.owed.possible,
    );
    assert_eq!(new_and_owed, (0, 0));
    assert_eq!(
        missing.undecided.as_ref().map(|undecided| undecided.total),
        Some(0)
    );
    let caused: Vec<Vec<(&str, &str)>> = record
        .findings
        .items()
        .iter()
        .map(|found| {
            let places = found.cause.iter().flatten();
            let hops = places.filter_map(|place| found.chain.get(usize::try_from(*place).ok()?));
            hops.map(|hop| (hop.file.as_str(), hop.imports.as_str()))
                .collect()
        })
        .collect();
    assert_eq!(caused, [[("shop/wallet.py", "shop/vouchers.py")]]);
    let rendered = String::from_utf8_lossy(&printed(&["check", "--human"]).stdout).into_owned();
    let named = new
        .iter()
        .flatten()
        .all(|file| rendered.contains(file.as_str()));
    assert!(named, "{rendered}");
}
