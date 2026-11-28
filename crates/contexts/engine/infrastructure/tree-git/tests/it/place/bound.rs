// SPDX-License-Identifier: MIT OR Apache-2.0
//! How many bytes one file of rules holds at most: the exclude file that
//! the configuration states, the repository's own `info/exclude` and a
//! folder's own; and that the read itself holds a file to it.

use std::process::{Command, Stdio};

use ports::TreeError;

use crate::home::{listed, paths, these};
use crate::place::made::{KEPT, STATED, drafted, in_place_of_the_kept, refusal_at, state};
use crate::room::{MOST, working};

/// Why a file of rules that holds more than the bound is not read.
const MORE: &str = "it holds more than 4194304 bytes, the most that is read of one file";

/// Returns rules of `size` bytes, the last of which name `*.bak`.
fn rules_of(size: usize) -> Vec<u8> {
    let mut rules = vec![b'#'; size - 7];
    rules.extend_from_slice(b"\n*.bak\n");
    rules
}

/// A file of rules outside the folders is read where it holds four mebibytes, and refuses the working tree by its name where it holds one byte more.
///
/// Scenario: a repository holds `draft.bak`, `main.py` and `policy/hidden`. Its configuration states `policy/large` as its exclude file, which is written with 4,194,304 bytes, the last of which name `*.bak`, and the working tree is listed; then with one byte more, and the working tree is asked for. The stated file is then left out of the configuration's way, by a file of no bytes in its place, and the same two files are written in turn in place of the repository's own `info/exclude`.
///
/// Expected behavior:
/// - at 4,194,304 bytes each of the two is read to its last rule: the tree lists `main.py`, `policy/hidden` and `policy/large`, and no `draft.bak`;
/// - at one byte more the working tree is refused as unreadable, by the stated exclude file and by the repository's own `info/exclude` in turn, as holding more than 4,194,304 bytes.
#[test]
fn a_file_of_rules_outside_the_folders_holds_four_mebibytes_at_most() {
    let folder = drafted("place-bound-outside");
    let (home, top) = (folder.home(), folder.path());
    let large = top.join("policy/large");
    state(home, top, "policy/large");
    let hidden = these(["main.py", "policy/hidden", "policy/large"]);

    std::fs::write(&large, rules_of(MOST)).expect("the file is written");
    let stated_at_the_bound = listed(top);
    std::fs::write(&large, rules_of(MOST + 1)).expect("the file is written");
    let stated_past_it = refusal_at(top);
    std::fs::write(&large, "").expect("the file is written");
    let write = |size: usize| {
        in_place_of_the_kept(top, &|kept| {
            let _ = std::fs::write(kept, rules_of(size));
        })
    };
    let _ = write(MOST);
    let kept_at_the_bound = listed(top);
    let _ = write(MOST + 1);
    let kept_past_it = refusal_at(top);

    assert_eq!(stated_at_the_bound, Ok(hidden.clone()));
    assert_eq!(kept_at_the_bound, Ok(hidden));
    assert_eq!(stated_past_it, Some((STATED.to_owned(), MORE.to_owned())));
    assert_eq!(kept_past_it, Some((KEPT.to_owned(), MORE.to_owned())));
}

/// A folder's own rules are read where they hold four mebibytes, and fail the listing as ones that cannot be read where they hold one byte more.
///
/// Scenario: a repository holds `draft.bak`, `main.py` and `policy/hidden`. A `.gitignore` is written at its top with 4,194,304 bytes, the last of which name `*.bak`, and a working tree is listed; then with one byte more, and another working tree is listed.
///
/// Expected behavior:
/// - at 4,194,304 bytes the file is read to its last rule: the tree lists `.gitignore`, `main.py` and `policy/hidden`, and no `draft.bak`;
/// - at one byte more the working tree is made, and its listing is refused as unreadable, by what stands at `.gitignore` of the working tree, as holding more than 4,194,304 bytes.
#[test]
fn a_folder_s_own_rules_hold_four_mebibytes_at_most() {
    let folder = drafted("place-bound-folder");
    let rules = folder.path().join(".gitignore");

    std::fs::write(&rules, rules_of(MOST)).expect("the file is written");
    let at_the_bound = listed(folder.path());
    std::fs::write(&rules, rules_of(MOST + 1)).expect("the file is written");
    let past_it = working(&folder).map(|tree| paths(&tree));

    assert_eq!(
        at_the_bound,
        Ok(these([".gitignore", "main.py", "policy/hidden"]))
    );
    assert_eq!(
        past_it.map_err(|_| ()),
        Ok(Err(TreeError::Unreadable {
            what: "What stands at `.gitignore` of the working tree".to_owned(),
            why: MORE.to_owned(),
        }))
    );
}

/// A file of rules that is not at its end when the bound is passed is refused at the bound by the read itself, which asks no size beforehand.
///
/// Scenario: a repository holds `draft.bak`, `main.py` and `policy/hidden`, and states `policy/endless` as its exclude file: a pipe, for which the system gives no size, into which a program that the test starts writes 8,388,608 bytes and which it then holds open, writing no more. The working tree is asked for, and the program is then ended.
///
/// Expected behavior:
/// - the pipe is made, and the program that fills it is started;
/// - the working tree is refused as unreadable, by the stated exclude file, as holding more than 4,194,304 bytes, though the file never came to its end.
#[test]
fn a_file_of_rules_that_is_not_at_its_end_is_refused_at_the_bound_by_the_read_itself() {
    let folder = drafted("place-bound-endless");
    let (home, top) = (folder.home(), folder.path());
    let endless = top.join("policy/endless");
    let made = Command::new("mkfifo").arg(&endless).status();
    state(home, top, "policy/endless");
    let fills = "exec 3> \"$1\"; head -c 8388608 /dev/zero >&3; exec tail -f /dev/null";
    let filling = Command::new("sh")
        .args(["-c", fills, "sh"])
        .arg(&endless)
        .stderr(Stdio::null())
        .spawn();

    let refused = refusal_at(top);
    let started = filling.map(|mut program| {
        let _ = program.kill();
        let _ = program.wait();
    });

    assert!(made.is_ok_and(|ended| ended.success()) && started.is_ok());
    assert_eq!(refused, Some((STATED.to_owned(), MORE.to_owned())));
}
