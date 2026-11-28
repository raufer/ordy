// SPDX-License-Identifier: MIT OR Apache-2.0
//! An index that names the null id as its shared index: one that holds an
//! entry with no path, as the test writes it and as git writes it, which
//! refuses the working tree; and one that git writes with no entry, which
//! is read alone.

use std::path::Path;
use std::time::{Duration, SystemTime};

use gix::index::State;
use gix::index::decode::Options;
use ports_suite::tree::Folder;

use crate::git::{git, listed_by_git, states, stopped_as};
use crate::home::{listed, these};
use crate::own::made::{INDEX, SPLIT, refusal_at, refused, split, tracking};

/// Why an index refuses that names the null id as its shared index and
/// holds an entry with no path.
const IN_PARTS: &str = "it names no shared index and holds an entry with no path, which only the entry of a shared index that it replaces makes whole";

/// The mode of an entry of a plain file.
const FILE: u32 = 0o100_644;

/// The mode of an entry of a link.
const LINK: u32 = 0o120_000;

/// Says whether an index that the test writes carries the marks of a
/// split index: a bitmap that removes no entry of a shared index, and a
/// bitmap that replaces the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Marks {
    /// It carries them.
    Carried,
    /// It carries none.
    Left,
}

/// Says whether an index that the test writes states a checksum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sum {
    /// It states the checksum of its bytes.
    Stated,
    /// It states none: twenty zeros.
    Left,
}

/// Returns the bytes of an index that names the null id as its shared
/// index: `entries` in their order, each of a mode and a path, where no
/// path is how an index holds an entry that replaces one of its shared
/// index; the extension `link` with twenty zeros and the marks that
/// `marks` says; and the checksum that `sum` says.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn naming_the_null_id(entries: &[(u32, &str)], marks: Marks, sum: Sum) -> Vec<u8> {
    let mut bytes = b"DIRC".to_vec();
    // The version, and how many entries follow.
    bytes.extend_from_slice(&2_u32.to_be_bytes());
    let count = u32::try_from(entries.len()).expect("the entries are few");
    bytes.extend_from_slice(&count.to_be_bytes());
    for (mode, path) in entries {
        // An entry: its times, device and inode; its mode; its owner,
        // group and size, and its id; the length of its path; the path;
        // and its end, up to a multiple of eight bytes.
        let length = u16::try_from(path.len()).expect("the path is short");
        bytes.extend_from_slice(&[0; 24]);
        bytes.extend_from_slice(&mode.to_be_bytes());
        bytes.extend_from_slice(&[0; 12 + 20]);
        bytes.extend_from_slice(&length.to_be_bytes());
        bytes.extend_from_slice(path.as_bytes());
        let ended = (62 + path.len() + 8) & !7;
        bytes.resize(bytes.len() + ended - 62 - path.len(), 0);
    }
    // The marks: a bitmap of no bit, in one word that states no other;
    // and a bitmap of one bit, set, in one literal word.
    let mut carried = Vec::new();
    if marks == Marks::Carried {
        carried.extend_from_slice(&0_u32.to_be_bytes());
        carried.extend_from_slice(&1_u32.to_be_bytes());
        carried.extend_from_slice(&[0; 8 + 4]);
        carried.extend_from_slice(&1_u32.to_be_bytes());
        carried.extend_from_slice(&2_u32.to_be_bytes());
        carried.extend_from_slice(&(1_u64 << 33).to_be_bytes());
        carried.extend_from_slice(&1_u64.to_be_bytes());
        carried.extend_from_slice(&[0; 4]);
    }
    // The extension: its name, its size, the null id and the marks.
    let size = u32::try_from(20 + carried.len()).expect("the extension is short");
    bytes.extend_from_slice(b"link");
    bytes.extend_from_slice(&size.to_be_bytes());
    bytes.extend_from_slice(&[0; 20]);
    bytes.extend_from_slice(&carried);
    if sum == Sum::Stated {
        let mut hasher = gix::hash::hasher(gix::hash::Kind::Sha1);
        hasher.update(&bytes);
        let made = hasher.try_finalize().expect("the checksum is made");
        bytes.extend_from_slice(made.as_bytes());
    } else {
        bytes.extend_from_slice(&[0; 20]);
    }
    bytes
}

/// An index that names the null id as its shared index and holds an entry with no path refuses the working tree by the index's name, whichever of its entries that is and whatever else the index holds.
///
/// Scenario: the members are five repositories with a rule that names `*.log`, a tracked `kept.log` and an untracked `new.py`, each of whose index is then written by the test, naming the null id. The first holds one entry of a file with no path, the marks of a split index and no checksum. The second holds an entry `a.py` and, after it, an entry with no path. The third holds one entry with no path and no marks of a split index. The fourth holds one entry with no path that is a link's. The fifth is as the first, and states the checksum of its bytes. Each working tree is asked for.
///
/// Expected behavior:
/// - each of the five is refused as unreadable, by the repository's index, which names no shared index and holds an entry with no path.
#[test]
fn an_index_that_names_the_null_id_and_holds_an_entry_with_no_path_refuses_by_its_name() {
    let (marked, unsealed) = (Marks::Carried, Sum::Left);
    let written = [
        ("alone", &[(FILE, "")][..], marked, unsealed),
        ("after", &[(FILE, "a.py"), (FILE, "")][..], marked, unsealed),
        ("unmarked", &[(FILE, "")][..], Marks::Left, unsealed),
        ("link", &[(LINK, "")][..], marked, unsealed),
        ("sealed", &[(FILE, "")][..], marked, Sum::Stated),
    ];

    let refusals = written.map(|(name, entries, marks, sum)| {
        let member = tracking(&format!("own-parts-{name}"));
        let index = naming_the_null_id(entries, marks, sum);
        std::fs::write(member.path().join(".git/index"), index).expect("the index is written");
        refusal_at(member.path())
    });

    let in_parts = Some(refused(INDEX, IN_PARTS));
    assert_eq!(
        refusals,
        [
            in_parts.clone(),
            in_parts.clone(),
            in_parts.clone(),
            in_parts.clone(),
            in_parts
        ]
    );
}

/// Says which index git wrote for a repository that states that an index
/// carries no checksum, as it split that index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wrote {
    /// One that names the null id and holds an entry with no path.
    InParts,
    /// One that names the null id and holds no entry.
    NoEntry,
    /// Any other: what a git writes that has neither state.
    Another,
}

/// Returns which index stands in the repository at `top`, read by the
/// library's own reader of an index's bytes, which opens no shared index.
fn wrote(top: &Path) -> Wrote {
    let Ok(bytes) = std::fs::read(top.join(".git/index")) else {
        return Wrote::Another;
    };
    let hash = gix::hash::Kind::Sha1;
    // The decoder wants a time for the state that it makes, which nothing
    // here asks: the one that the library gives a state of no entry.
    let no_time = State::new(hash).timestamp();
    let Ok((index, _)) = State::from_bytes(&bytes, no_time, hash, Options::default()) else {
        return Wrote::Another;
    };
    let names_the_null_id = index
        .link()
        .is_some_and(|link| link.shared_index_checksum.is_null());
    let entries = index.entries();
    let no_path = entries.iter().any(|entry| entry.path(&index).is_empty());
    match (names_the_null_id, no_path, entries.is_empty()) {
        (true, true, _) => Wrote::InParts,
        (true, false, true) => Wrote::NoEntry,
        (true, false, false) | (false, _, _) => Wrote::Another,
    }
}

/// Returns a repository named `name`, as `tracking` makes one, whose three
/// tracked files are each set to the time `seconds` after the first second
/// of 1970, a fixed one, and recorded by git with that time; which then
/// states that an index carries no checksum; and whose index git then
/// splits.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn split_with_its_files_at(name: &str, seconds: u64) -> Folder {
    let folder = tracking(name);
    let (home, top) = (folder.home(), folder.path());
    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(seconds);
    for tracked in [".gitignore", "a.py", "kept.log"] {
        let file = std::fs::File::options()
            .write(true)
            .open(top.join(tracked))
            .expect("the file is opened");
        file.set_modified(time).expect("the file's time is set");
    }
    let _ = git(home, top, &["update-index", "--refresh"]);
    states(top, "[index]\n\tskipHash = true\n");
    states(top, SPLIT);
    let _ = split(home, top, &top.join(".git"));
    folder
}

/// An index that git writes naming the null id refuses the working tree where it holds an entry with no path, and is read alone where it holds no entry, whatever the clock says as the test runs.
///
/// Scenario: the members are two repositories with a rule that names `*.log`, a tracked `kept.log` and an untracked `new.py`, each of which states `index.skipHash = true` before git splits its index. In the first, git has recorded each tracked file with a time in the year 2100, which is not before the index's own time, whenever the test runs: git 2.50.1 then names the shared index by the null id and writes each tracked file into the index as an entry with no path. In the second, git has recorded each with a time in the year 2001, which is before it: git 2.50.1 then writes an index that names the null id and holds no entry. The version of the git at hand is read, and which index stands in each member, by the library's reader. Each working tree is asked for, and git is then asked for the paths that it lists in each, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - git 2.50.1, where it is the git at hand, writes an entry with no path in the first and no entry in the second;
/// - a member whose index holds an entry with no path is refused as unreadable, by the repository's index, which names no shared index and holds an entry with no path, and git stops there or lists no `kept.log`;
/// - a member whose index holds no entry lists `.gitignore`, `a.py` and `new.py`, as git lists it: the file that the null id names, which alone tracks `kept.log`, is not read;
/// - a member in which the git at hand wrote another index is not refused as unreadable.
#[test]
fn an_index_that_git_writes_naming_the_null_id_refuses_in_parts_and_is_read_alone_with_no_entry() {
    let ahead = split_with_its_files_at("own-parts-ahead", 4_102_444_800);
    let behind = split_with_its_files_at("own-parts-behind", 1_000_000_000);
    let members = [&ahead, &behind];

    let version =
        String::from_utf8_lossy(&git(ahead.home(), ahead.path(), &["--version"])).into_owned();
    let stands = members.map(|member| wrote(member.path()));
    let refusals = members.map(|member| refusal_at(member.path()));
    let lists = members.map(|member| listed(member.path()).ok());
    let by_git = members.map(|member| {
        let asking = ["ls-files", "--cached", "--others", "--exclude-standard"];
        let home = [("HOME", member.home().as_os_str())];
        let stops = stopped_as(&home, member.path(), &asking).is_some();
        (!stops).then(|| listed_by_git(member.home(), member.path()))
    });

    assert!(
        stands == [Wrote::InParts, Wrote::NoEntry] || !version.starts_with("git version 2.50.1"),
        "{version}: {stands:?}"
    );
    let untracked = these([".gitignore", "a.py", "new.py"]);
    for (((stands, refusal), list), by_git) in
        stands.into_iter().zip(refusals).zip(lists).zip(by_git)
    {
        match stands {
            Wrote::InParts => {
                assert_eq!(refusal, Some(refused(INDEX, IN_PARTS)));
                assert!(by_git.is_none_or(|paths| !paths.contains(&b"kept.log".to_vec())));
            }
            Wrote::NoEntry => {
                assert_eq!(list, Some(untracked.clone()));
                assert_eq!(by_git, Some(untracked.clone()));
            }
            Wrote::Another => assert_eq!(refusal, None),
        }
    }
}
