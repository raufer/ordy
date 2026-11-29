// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree's links read through, held equal to the reference model's reading on trees drawn from seeds (1.33 to 1.57 of `docs/spec/graph.md`). The two share no code: the model reads each way again and scans the entries, and the function reads each way once over an index.

use std::collections::BTreeSet;

use fastrand::Rng;
use model::written as modelled;
use ordy_ports::{Entry, NotThrough, ReadThrough, Stands, TreePath, read_through};

/// The names that a drawn folder takes.
const FOLDERS: [&str; 3] = ["a", "b", "c"];

/// The names that a drawn entry takes in its folder, none a folder's, so
/// that nothing is drawn beneath a file, a link or a nested tree.
const NAMES: [&str; 6] = ["x.py", "y.py", "pyproject.toml", "l", "m", "n.py"];

/// The parts that a drawn target is made of: each name that a tree may
/// hold, a name that none holds, and the parts that name no entry.
const PARTS: [&str; 14] = [
    "..", "..", ".", "", "a", "b", "c", "x.py", "y.py", "l", "m", "n.py", "v", "zz",
];

/// How many readings are counted.
const COUNTS: usize = 10;

/// The least that the 1,500 trees drawn must hold of each count, in the
/// order of [`counted`].
const FLOORS: [usize; COUNTS] = [550, 180, 650, 2_500, 480, 370, 75, 65, 25, 50];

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
fn entry(text: String, stands: Stands) -> Option<Entry> {
    let path = TreePath::new(text).ok()?;
    Some(Entry { path, stands })
}

/// Draws the target of a link that stands in `folder`. One time in two
/// it is aimed: as many `..` as lead from the folder to the top, and then
/// the path of one of `places`, the folders and the names that the tree
/// may hold. Otherwise it is empty, or one to four parts joined by `/`.
/// Either is at times written from a system's root or with a `/` at its
/// end.
fn target(rng: &mut Rng, folder: &str, places: &[String]) -> Vec<u8> {
    if rng.u8(..16) == 0 {
        return Vec::new();
    }
    let mut target = if rng.bool() {
        let climbs = folder.split('/').filter(|part| !part.is_empty()).count();
        let place = rng.choice(places).map_or("", String::as_str);
        format!("{}{place}", "../".repeat(climbs))
    } else {
        let parts: Vec<&str> = (0..rng.usize(1..5))
            .map(|_| rng.choice(PARTS).unwrap_or_default())
            .collect();
        parts.join("/")
    };
    if rng.u8(..12) == 0 {
        target.insert(0, '/');
    }
    if rng.u8(..8) == 0 {
        target.push('/');
    }
    target.into_bytes()
}

/// Draws a tree: up to six folders, each a name of [`FOLDERS`] in the top
/// or in a folder drawn before it, and in the top and in each of them
/// some of the names of [`NAMES`], the first three as files and the
/// others as links, and at times a nested tree `v`.
fn tree(rng: &mut Rng) -> Vec<Entry> {
    let mut folders = vec![String::new()];
    for _ in 0..rng.usize(1..7) {
        let above = rng.choice(&folders).cloned().unwrap_or_default();
        let name = rng.choice(FOLDERS).unwrap_or_default();
        let folder = joined(&above, name);
        if !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    let mut places: Vec<String> = folders.iter().skip(1).cloned().collect();
    for folder in &folders {
        places.extend(NAMES.iter().map(|name| joined(folder, name)));
    }
    let mut entries = Vec::new();
    for folder in &folders {
        for (place, name) in NAMES.iter().enumerate() {
            let stands = match place {
                0..3 if rng.u8(..3) != 0 => Stands::File,
                3..6 if rng.u8(..2) == 0 => Stands::Link(target(rng, folder, &places)),
                _ => continue,
            };
            entries.extend(entry(joined(folder, name), stands));
        }
        if rng.u8(..6) == 0 {
            entries.extend(entry(joined(folder, "v"), Stands::Nested));
        }
    }
    rng.shuffle(&mut entries);
    entries
}

/// Returns `entries` as the model takes them, in another order.
fn as_modelled(entries: &[Entry], rng: &mut Rng) -> Vec<modelled::Entry> {
    let mut given: Vec<modelled::Entry> = entries
        .iter()
        .map(|entry| modelled::Entry {
            path: entry.path.as_bytes().to_vec(),
            stands: match &entry.stands {
                Stands::File => modelled::Stands::File,
                Stands::Link(target) => modelled::Stands::Link(target.clone()),
                Stands::Nested => modelled::Stands::Nested,
            },
        })
        .collect();
    rng.shuffle(&mut given);
    given
}

/// What a reading holds, in the model's own shapes: each file with the
/// path of the file whose bytes it holds, each nested tree, each link left
/// out with why, and whether the tree is read whole.
type Held = (
    Vec<(Vec<u8>, Vec<u8>)>,
    Vec<Vec<u8>>,
    Vec<(Vec<u8>, modelled::NotThrough)>,
    bool,
);

/// Returns what `read` holds, in the model's shapes.
fn held(read: &ReadThrough) -> Held {
    let bytes = |path: &TreePath| path.as_bytes().to_vec();
    let why = |why: NotThrough| match why {
        NotThrough::Outside => modelled::NotThrough::Outside,
        NotThrough::Nothing => modelled::NotThrough::Nothing,
        NotThrough::Loop => modelled::NotThrough::Loop,
        NotThrough::Bound => modelled::NotThrough::Bound,
    };
    let files = read.files.iter();
    let left = read.left_out.iter();
    (
        files
            .map(|file| (bytes(&file.path), bytes(&file.bytes_of)))
            .collect(),
        read.nested.iter().map(bytes).collect(),
        left.map(|left| (bytes(&left.path), why(left.why)))
            .collect(),
        read.whole,
    )
}

/// Returns what the model's reading holds.
fn modelled_held(read: modelled::Through) -> Held {
    (read.files, read.nested, read.left_out, read.whole)
}

/// Returns the name of the entry at `path`.
fn name(path: &[u8]) -> &[u8] {
    path.rsplit(|byte| *byte == b'/').next().unwrap_or(path)
}

/// Returns the rest of `path` after the link of `links` that it stands
/// under, from the `/` on, or nothing where it stands under none.
fn rest_under<'path>(links: &[&[u8]], path: &'path [u8]) -> &'path [u8] {
    let after = |link: &&[u8]| path.strip_prefix(*link);
    let mut rests = links.iter().filter_map(after);
    rests
        .find(|rest| rest.starts_with(b"/"))
        .unwrap_or_default()
}

/// Counts what the model's reading of `entries` holds of each reading
/// that turns on a rule: at a link's own path, a link read through to a
/// file and to a folder, and one left out as leading outside, as leading
/// to nothing and as a loop; and at a path under a link, a link left out,
/// one left out as a loop, a link read through to a file, a file reached
/// through a second link, and a nested tree.
fn counted(entries: &[Entry], (files, nested, left, _): &Held) -> [usize; COUNTS] {
    let listed: BTreeSet<&[u8]> = entries.iter().map(|entry| entry.path.as_bytes()).collect();
    let is_link = |entry: &&Entry| matches!(entry.stands, Stands::Link(_));
    let links: Vec<&[u8]> = entries
        .iter()
        .filter(is_link)
        .map(|entry| entry.path.as_bytes())
        .collect();
    let (mut own, mut beneath) = ([0; 5], [0; 5]);
    for link in &links {
        let as_file = files.iter().any(|(path, of)| path == link && of != path);
        let why = left.iter().find(|(path, _)| path == link);
        let place = match (as_file, why.map(|(_, why)| *why)) {
            (true, _) => 0,
            (false, None) => 1,
            (false, Some(modelled::NotThrough::Outside)) => 2,
            (false, Some(modelled::NotThrough::Nothing)) => 3,
            (false, Some(modelled::NotThrough::Loop)) => 4,
            (false, Some(modelled::NotThrough::Bound)) => continue,
        };
        own.iter_mut()
            .skip(place)
            .take(1)
            .for_each(|count| *count += 1);
    }
    let [left_out, loops, renamed, second, trees] = &mut beneath;
    for (path, why) in left {
        if !listed.contains(path.as_slice()) {
            *left_out += 1;
            *loops += usize::from(*why == modelled::NotThrough::Loop);
        }
    }
    for (path, of) in files {
        if listed.contains(path.as_slice()) {
            continue;
        }
        // A file under a link keeps its name and the rest of its path,
        // unless a second link stands on the way.
        let other_name = name(path) != name(of);
        let rest = rest_under(&links, path);
        *renamed += usize::from(other_name);
        *second += usize::from(!other_name && !of.ends_with(rest.get(1..).unwrap_or_default()));
    }
    let unlisted = |path: &&Vec<u8>| !listed.contains(path.as_slice());
    *trees = nested.iter().filter(unlisted).count();
    let mut counts = [0; COUNTS];
    for (count, held) in counts.iter_mut().zip(own.into_iter().chain(beneath)) {
        *count = held;
    }
    counts
}

/// The function reads the links of each drawn tree through as the reference model does.
///
/// Scenario: 1,500 trees are drawn from the seeds 0 to 1,499 by `tree`: up to six folders of three names, in each some of three files and three links, at times a nested tree. One link's target in two is aimed at a folder or at a name that the tree may hold, by as many `..` as lead to the top and then its path; the others are empty, or one to four parts drawn from the names that a tree may hold, a name that none holds, `.`, `..` and the empty part; and either is at times written from a system's root or with a `/` at its end. Each is given to the function and, in another order, to the model, and what the model reads is counted by `counted`.
///
/// Expected behavior:
/// - for each seed, the function gives each file with the path of the file whose bytes it holds, each nested tree, each link left out with why, and whether the tree is read whole, as the model does;
/// - the trees drawn hold each of the ten readings counted at least as often as its floor.
#[test]
fn the_function_reads_the_links_of_each_drawn_tree_through_as_the_model_does() {
    let mut counts = [0; COUNTS];

    for seed in 0..1_500 {
        let mut rng = Rng::with_seed(seed);
        let entries = tree(&mut rng);
        let expected = modelled_held(modelled::through(&as_modelled(&entries, &mut rng)));

        assert_eq!(
            held(&read_through(&entries)),
            expected,
            "seed {seed}: {entries:?}"
        );
        for (count, more) in counts.iter_mut().zip(counted(&entries, &expected)) {
            *count += more;
        }
    }

    for (place, (count, floor)) in counts.iter().zip(FLOORS).enumerate() {
        assert!(
            *count >= floor,
            "count {place} is {count}, under its floor of {floor}: {counts:?}"
        );
    }
}

/// Returns the entry of a link at the path that `text` spells, to
/// `target`.
fn link(text: String, target: &str) -> Option<Entry> {
    entry(text, Stands::Link(target.as_bytes().to_vec()))
}

/// Draws a tree whose links add many paths, layer on layer: a folder
/// `big` of 60 to 120 files, a folder `mid` of 6 to 12 links to it, a
/// folder `top` of 3 to 7 links to `mid`, and one to four links to one of
/// the three.
fn layered(rng: &mut Rng) -> Vec<Entry> {
    let mut entries = Vec::new();
    for number in 0..rng.usize(60..121) {
        entries.extend(entry(format!("big/f{number}.py"), Stands::File));
    }
    for number in 0..rng.usize(6..13) {
        entries.extend(link(format!("mid/l{number}"), "../big"));
    }
    for number in 0..rng.usize(3..8) {
        entries.extend(link(format!("top/l{number}"), "../mid"));
    }
    for number in 0..rng.usize(1..5) {
        let to = rng.choice(["top", "top", "mid", "big"]).unwrap_or_default();
        entries.extend(link(format!("to{number}"), to));
    }
    rng.shuffle(&mut entries);
    entries
}

/// Draws a tree whose links lead round: five to eight folders that each
/// hold a file and a link to some of the others.
fn round(rng: &mut Rng) -> Vec<Entry> {
    let mut entries = Vec::new();
    let folders = rng.usize(5..9);
    for from in 0..folders {
        entries.extend(entry(format!("d{from}/f.py"), Stands::File));
        for to in (0..folders).filter(|to| *to != from) {
            if rng.u8(..10) < 7 {
                entries.extend(link(format!("d{from}/to{to}"), &format!("../d{to}")));
            }
        }
    }
    rng.shuffle(&mut entries);
    entries
}

/// The function holds the links of each drawn tree to the bound as the reference model does.
///
/// Scenario: 24 trees are drawn: by `layered`, from the seeds 0 to 11, a folder of 60 to 120 files, a folder of 6 to 12 links to it, a folder of 3 to 7 links to that one, and one to four links to one of the three, so that a link adds from tens of paths to thousands; and by `round`, from the seeds 12 to 23, five to eight folders that each hold a file and a link to some of the others. Each is given to the function and, in another order, to the model.
///
/// Expected behavior:
/// - for each seed, the function gives what the model gives, each link past the bound and whether the tree is read whole among it;
/// - the tree is said not to be read whole exactly where a link is left out as past the bound;
/// - of the 24 trees, 6 or more are read whole, 4 or more are not, and in 3 or more a link is left out as past the bound after the first one.
#[test]
fn the_function_holds_the_links_of_each_drawn_tree_to_the_bound_as_the_model_does() {
    let (mut whole, mut not_whole, mut after) = (0, 0, 0);

    for seed in 0..24 {
        let mut rng = Rng::with_seed(seed);
        let entries = if seed < 12 {
            layered(&mut rng)
        } else {
            round(&mut rng)
        };
        let expected = modelled_held(modelled::through(&as_modelled(&entries, &mut rng)));

        assert_eq!(held(&read_through(&entries)), expected, "seed {seed}");
        let past =
            |(_, why): &&(Vec<u8>, modelled::NotThrough)| *why == modelled::NotThrough::Bound;
        let past = expected.2.iter().filter(past).count();
        assert_eq!(expected.3, past == 0, "seed {seed}");
        whole += usize::from(expected.3);
        not_whole += usize::from(!expected.3);
        after += usize::from(past > 1);
    }

    assert!(
        whole >= 6 && not_whole >= 4 && after >= 3,
        "{whole}, {not_whole}, {after}"
    );
}
