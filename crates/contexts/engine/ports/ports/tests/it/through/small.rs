// SPDX-License-Identifier: MIT OR Apache-2.0
//! Small trees drawn from a seed: folders whose names extend one another
//! and differ by case alone, links of every kind of target, and, at
//! times, entries that are no tree's.

use fastrand::Rng;
use ordy_ports::{Entry, Stands, TreePath};

/// The names that a drawn folder takes: `pk` opens `pkg`, `a` opens `ab`
/// and `a-b`, which stands between `a` and what stands under it in the
/// order of paths, and `A` is `a` in another case.
const FOLDERS: [&str; 6] = ["a", "ab", "A", "a-b", "pk", "pkg"];

/// The names that a drawn file takes, none a folder's or a link's.
const FILES: [&str; 3] = ["m.py", "M.py", "pyproject.toml"];

/// The names that a drawn link takes, none a folder's or a file's.
const LINKS: [&str; 4] = ["l", "lk", "L", "n.py"];

/// The parts that a target drawn part by part is made of: each name that
/// a tree may hold, names that none holds, and the parts that name no
/// entry.
const PARTS: [&str; 18] = [
    "..", "..", ".", "", "a", "ab", "A", "a-b", "pk", "pkg", "m.py", "M.py", "l", "lk", "L",
    "n.py", "v", "zz",
];

/// One drawn tree, with what the draw knows of it.
pub(super) struct Drawn {
    /// The entries, in a drawn order.
    pub(super) entries: Vec<Entry>,
    /// The paths of the links whose target is aimed at a place that the
    /// tree may hold, written in another case of one of its letters.
    pub(super) other_case: Vec<Vec<u8>>,
}

/// Returns the path of `name` in `folder`, the top's path being empty.
fn joined(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// Returns the entry at the path that `text` spells, at which `stands`
/// stands; a drawn path is always one.
pub(super) fn entry(text: impl Into<Vec<u8>>, stands: Stands) -> Option<Entry> {
    let path = TreePath::new(text).ok()?;
    Some(Entry { path, stands })
}

/// Returns `place` with the case of its first letter turned.
fn in_another_case(place: &str) -> String {
    let mut turned = false;
    let turn = |letter: char| {
        if turned || !letter.is_ascii_alphabetic() {
            return letter;
        }
        turned = true;
        if letter.is_ascii_lowercase() {
            letter.to_ascii_uppercase()
        } else {
            letter.to_ascii_lowercase()
        }
    };
    place.chars().map(turn).collect()
}

/// Draws the target of a link that the tree lists in `folder`, and
/// whether it is aimed in another case. Three times in five it is aimed:
/// as many `..` as lead from the folder to the top, and then the path of
/// one of `places`, the folders and the names that the tree may hold, one
/// time in six in another case of a letter. Otherwise it is empty, or one
/// to five parts joined by `/`. Either is at times written from a
/// system's root, with a `/` at its end, or with a NUL byte and more
/// after it.
fn target(rng: &mut Rng, folder: &str, places: &[String]) -> (Vec<u8>, bool) {
    if rng.u8(..20) == 0 {
        return (Vec::new(), false);
    }
    let mut other_case = false;
    let mut target = if rng.u8(..5) < 3 {
        let climbs = folder.split('/').filter(|part| !part.is_empty()).count();
        let mut place = rng.choice(places).cloned().unwrap_or_default();
        if rng.u8(..6) == 0 {
            place = in_another_case(&place);
            other_case = true;
        }
        format!("{}{place}", "../".repeat(climbs))
    } else {
        let parts: Vec<&str> = (0..rng.usize(1..6))
            .map(|_| rng.choice(PARTS).unwrap_or_default())
            .collect();
        parts.join("/")
    };
    if rng.u8(..14) == 0 {
        target.insert(0, '/');
    }
    if rng.u8(..8) == 0 {
        target.push('/');
    }
    let mut target = target.into_bytes();
    if rng.u8(..24) == 0 {
        target.extend_from_slice(b"\0.old");
    }
    (target, other_case)
}

/// Draws a tree: up to seven folders, each a name of [`FOLDERS`] in the
/// top or in a folder drawn before it; in the top and in each of them
/// some of the files of [`FILES`] and of the links of [`LINKS`], and at
/// times a nested tree `v`. One tree in twenty-five is no tree's: an
/// entry is given once more, or an entry is given beneath a file, a link
/// or a nested tree.
pub(super) fn tree(rng: &mut Rng) -> Drawn {
    let mut folders = vec![String::new()];
    for _ in 0..rng.usize(1..8) {
        let above = rng.choice(&folders).cloned().unwrap_or_default();
        let folder = joined(&above, rng.choice(FOLDERS).unwrap_or_default());
        if !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    let mut places: Vec<String> = folders.iter().skip(1).cloned().collect();
    for folder in &folders {
        let names = FILES.iter().chain(&LINKS);
        places.extend(names.map(|name| joined(folder, name)));
    }
    let mut drawn = Drawn {
        entries: Vec::new(),
        other_case: Vec::new(),
    };
    for folder in &folders {
        for name in FILES {
            if rng.u8(..3) != 0 {
                drawn
                    .entries
                    .extend(entry(joined(folder, name), Stands::File));
            }
        }
        for name in LINKS {
            if rng.u8(..2) == 0 {
                let (target, other_case) = target(rng, folder, &places);
                let path = joined(folder, name);
                if other_case {
                    drawn.other_case.push(path.clone().into_bytes());
                }
                drawn.entries.extend(entry(path, Stands::Link(target)));
            }
        }
        if rng.u8(..6) == 0 {
            drawn
                .entries
                .extend(entry(joined(folder, "v"), Stands::Nested));
        }
    }
    if rng.u8(..25) == 0 {
        let again = rng.choice(&drawn.entries).cloned();
        let beneath = again.as_ref().and_then(|above| {
            let path = [above.path.as_bytes(), b"/m.py"].concat();
            entry(path, Stands::File)
        });
        drawn
            .entries
            .extend(if rng.bool() { again } else { beneath });
    }
    rng.shuffle(&mut drawn.entries);
    drawn
}
