// SPDX-License-Identifier: MIT OR Apache-2.0
//! The shapes that the tests of the reading's cost read, each made from
//! a size: the trees on which a walk that costs more than its listing
//! and its answer shows, by links under links, by links to links, by
//! long targets, by many links, and by entries that are no tree's.

use super::super::{file, link};
use crate::tree::Entry;

/// Returns the path of `depth` folders named `a`, one inside another.
fn deep_folder(depth: usize) -> String {
    vec!["a"; depth].join("/")
}

/// Returns the target of `depth` parts `..`.
fn ups(depth: usize) -> String {
    vec![".."; depth].join("/")
}

/// Returns `count` folders in a row, each but the last with the link
/// `name` to the next; the last holds a file, and so does each of the
/// first `with_file`.
pub(super) fn chain(count: usize, with_file: usize, name: &str) -> Vec<Entry> {
    let mut made = Vec::new();
    for at in 0..count {
        if at < with_file || at + 1 == count {
            made.push(file(&format!("f{at:07}/x.py")));
        }
        if at + 1 < count {
            let target = format!("../f{:07}", at + 1);
            made.push(link(&format!("f{at:07}/{name}"), &target));
        }
    }
    made
}

/// Returns `count` folders, each with a file and a link to every other.
pub(super) fn mesh(count: usize) -> Vec<Entry> {
    let mut made = Vec::new();
    for at in 0..count {
        made.push(file(&format!("d{at:03}/f.py")));
        for to in (0..count).filter(|to| *to != at) {
            made.push(link(&format!("d{at:03}/t{to:03}"), &format!("../d{to:03}")));
        }
    }
    made
}

/// Returns a folder of `files` files and `links` links to it, each name
/// padded to `name` bytes.
pub(super) fn fan(links: usize, files: usize, name: usize) -> Vec<Entry> {
    let pad = "n".repeat(name.saturating_sub(8));
    let held = (0..files).map(|at| file(&format!("d/{pad}{at:07}")));
    let leading = (0..links).map(|at| link(&format!("l{pad}{at:06}"), "d"));
    held.chain(leading).collect()
}

/// Returns `count` links that each lead to the next in the order of
/// their paths, the last to a file.
pub(super) fn link_chain(count: usize) -> Vec<Entry> {
    let mut made = vec![file("end.py")];
    for at in 0..count {
        let next = format!("l{:07}", at + 1);
        let target = if at + 1 == count { "end.py" } else { &next };
        made.push(link(&format!("l{at:07}"), target));
    }
    made
}

/// Returns `count` links that each lead to the one before it in the
/// order of their paths, the first to a file.
pub(super) fn link_chain_down(count: usize) -> Vec<Entry> {
    let mut made = vec![file("end.py")];
    for at in 0..count {
        let next = format!("l{:07}", at.saturating_sub(1));
        let target = if at == 0 { "end.py" } else { &next };
        made.push(link(&format!("l{at:07}"), target));
    }
    made
}

/// Returns `count` links that lead nowhere, each to the next.
pub(super) fn link_loop(count: usize) -> Vec<Entry> {
    let ring = |at: usize| link(&format!("l{at:07}"), &format!("l{:07}", (at + 1) % count));
    (0..count).map(ring).collect()
}

/// Returns a folder `depth` deep with a file, `links` links to the top
/// and as many to the folder above.
pub(super) fn deep(depth: usize, links: usize) -> Vec<Entry> {
    let folder = deep_folder(depth);
    let mut made = vec![file(&format!("{folder}/x.py"))];
    for at in 0..links {
        made.push(link(&format!("{folder}/top{at:05}"), &ups(depth)));
        made.push(link(&format!("{folder}/up{at:05}"), ".."));
    }
    made
}

/// Returns `count` folders at the top with a file each, and in a folder
/// `depth` deep a link to each.
pub(super) fn deep_fan(depth: usize, count: usize) -> Vec<Entry> {
    let (folder, up) = (deep_folder(depth), ups(depth));
    let mut made = Vec::new();
    for at in 0..count {
        made.push(file(&format!("t{at:06}/x.py")));
        made.push(link(
            &format!("{folder}/l{at:06}"),
            &format!("{up}/t{at:06}"),
        ));
    }
    made
}

/// Returns a folder `depth` deep that holds a file in its folder `b` and
/// `links` links, each of whose targets names `b` and the folder above it
/// again `parts` times before it names the file.
pub(super) fn long_target(depth: usize, links: usize, parts: usize) -> Vec<Entry> {
    let folder = deep_folder(depth);
    let target = format!("{}/b/x.py", vec!["b/.."; parts].join("/"));
    let mut made = vec![file(&format!("{folder}/b/x.py"))];
    made.extend((0..links).map(|at| link(&format!("{folder}/l{at:05}.py"), &target)));
    made
}

/// Returns one link in a folder four deep whose target is `parts` times
/// `part` and then a file.
pub(super) fn dots(parts: usize, part: &str) -> Vec<Entry> {
    let target = format!("{}/x.py", vec![part; parts].join("/"));
    vec![
        file("p/q/r/s/x.py"),
        file("p/q/r/s/t/y.py"),
        link("p/q/r/s/k", &target),
    ]
}

/// Returns a file whose name holds `size` bytes, and four links whose
/// targets are that name, that name with another last byte, that name
/// and more, and that name in no folder.
pub(super) fn big_name(size: usize) -> Vec<Entry> {
    let name = "n".repeat(size);
    vec![
        file(&format!("d/{name}")),
        link("a", &format!("d/{name}")),
        link("b", &format!("d/{}m", "n".repeat(size.saturating_sub(1)))),
        link("c", &format!("d/{name}/x")),
        link("e", &name),
    ]
}

/// Returns `crossed` links to one folder, and `links` links whose targets
/// each cross every one of them and come back before they name a file.
pub(super) fn crossing(links: usize, crossed: usize) -> Vec<Entry> {
    let mut made = vec![file("d/f")];
    made.extend((0..crossed).map(|at| link(&format!("s{at:05}"), "d")));
    let across: Vec<String> = (0..crossed).map(|at| format!("s{at:05}/..")).collect();
    let target = format!("{}/d/f", across.join("/"));
    made.extend((0..links).map(|at| link(&format!("x{at:05}"), &target)));
    made
}

/// Returns a chain of `chained` links, the last to a folder, and `links`
/// links whose targets each go through two links of the chain.
pub(super) fn cross_file(links: usize, chained: usize) -> Vec<Entry> {
    let mut made = vec![file("d/f")];
    for at in 0..chained {
        let next = format!("s{:05}", at + 1);
        let target = if at + 1 == chained { "d" } else { &next };
        made.push(link(&format!("s{at:05}"), target));
    }
    for at in 0..links {
        let target = format!("s{:05}/../s{:05}/f", at % chained, (at * 7) % chained);
        made.push(link(&format!("x{at:05}"), &target));
    }
    made
}

/// Returns two folders of files that together hold nearly `count`
/// entries, and two links to the larger, which holds half of them.
pub(super) fn into_big(count: usize) -> Vec<Entry> {
    let big = (0..count / 2).map(|at| file(&format!("big/f{at:07}")));
    let other = (0..(count / 2).saturating_sub(2)).map(|at| file(&format!("other/g{at:07}")));
    let links = [link("a", "big"), link("b", "big")];
    big.chain(other).chain(links).collect()
}

/// Returns `count` links that are left out, by six targets in turn:
/// from a system's root, above the top, to nothing, to itself, to its
/// own folder and to the folder above.
pub(super) fn left_out(count: usize) -> Vec<Entry> {
    let target = |at: usize| match at % 6 {
        0 => "/abs/x".to_owned(),
        1 => "../../x".to_owned(),
        2 => "nope/y".to_owned(),
        3 => format!("l{at:07}"),
        4 => ".".to_owned(),
        _ => "..".to_owned(),
    };
    let made = |at: usize| link(&format!("g{:03}/l{at:07}", at % 500), &target(at));
    (0..count).map(made).collect()
}

/// Returns a folder of `count` links that are left out, and one link to
/// that folder.
pub(super) fn left_under(count: usize) -> Vec<Entry> {
    let target = |at: usize| match at % 5 {
        0 => "/abs".to_owned(),
        1 => "nope".to_owned(),
        2 => format!("l{at:07}"),
        3 => ".".to_owned(),
        _ => "..".to_owned(),
    };
    let mut made: Vec<Entry> = (0..count)
        .map(|at| link(&format!("box/l{at:07}"), &target(at)))
        .collect();
    made.push(link("to", "box"));
    made
}

/// Names how the entries of [`no_tree`] are no tree's.
#[derive(Clone, Copy)]
pub(super) enum Fault {
    /// One path is given twice.
    Twice,
    /// Every path is given twice.
    AllTwice,
    /// Under every other file a path is given.
    AllBeneath,
}

/// Returns `count` files in 2,000 folders, and what makes them no tree's.
pub(super) fn no_tree(count: usize, fault: Fault) -> Vec<Entry> {
    let at = |at: usize| format!("src/p{:04}/m{at:07}.py", at % 2000);
    let mut made: Vec<Entry> = (0..count).map(|place| file(&at(place))).collect();
    match fault {
        Fault::Twice => made.push(file(&at(0))),
        Fault::AllTwice => made.extend((0..count).map(|place| file(&at(place)))),
        Fault::AllBeneath => {
            let beneath = |place: usize| file(&format!("{}/in/deep", at(place)));
            made.extend((0..count).step_by(2).map(beneath));
        }
    }
    made
}

/// Returns `files` files in a folder `depth` one-byte folders deep.
pub(super) fn deep_path(depth: usize, files: usize) -> Vec<Entry> {
    let folder = deep_folder(depth);
    let made = |at: usize| file(&format!("{folder}/f{at:05}"));
    (0..files).map(made).collect()
}

/// Returns a folder `depth` deep of `files` files, a link at the top to
/// the folder above them, and a link beside the files to a folder at
/// the top.
pub(super) fn deep_read(depth: usize, files: usize) -> Vec<Entry> {
    let folder = deep_folder(depth);
    let mut made: Vec<Entry> = (0..files)
        .map(|at| file(&format!("{folder}/z/f{at:05}")))
        .collect();
    made.push(link("in", &folder));
    made.push(file("o/x"));
    made.push(link(
        &format!("{folder}/z/out"),
        &format!("{}/o", ups(depth + 1)),
    ));
    made
}

/// Returns `count` files whose names share `stem` bytes, and a link to
/// each.
pub(super) fn same_names(count: usize, stem: usize) -> Vec<Entry> {
    let stem = "n".repeat(stem);
    let mut made = Vec::new();
    for at in 0..count {
        made.push(file(&format!("d/{stem}{at:06}")));
        made.push(link(&format!("l{at:06}"), &format!("d/{stem}{at:06}")));
    }
    made
}

/// Returns `count` folders in a row, each with a file, a link to the
/// next and a link back to each of the three before it.
pub(super) fn nest_loops(count: usize) -> Vec<Entry> {
    let mut made = Vec::new();
    for at in 0..count {
        made.push(file(&format!("d{at:05}/f")));
        if at + 1 < count {
            let target = format!("../d{:05}", at + 1);
            made.push(link(&format!("d{at:05}/n"), &target));
        }
        for back in (1..4).filter(|back| *back <= at) {
            let target = format!("../d{:05}", at - back);
            made.push(link(&format!("d{at:05}/b{back}"), &target));
        }
    }
    made
}

/// Returns `count` links, each up to forty folders deep in a folder of
/// its own, to the folder of the next; the last folder holds a file.
pub(super) fn many_open(count: usize) -> Vec<Entry> {
    let mut made = Vec::new();
    for at in 0..count {
        let depth = at % 40 + 1;
        let names: Vec<String> = (0..depth).map(|part| format!("n{}", part % 10)).collect();
        let target = format!("{}/c{:05}", ups(depth + 1), at + 1);
        made.push(link(&format!("c{at:05}/{}/n", names.join("/")), &target));
    }
    made.push(file(&format!("c{count:05}/end")));
    made
}

/// Returns `count` folders, each with `files` files and, first in the
/// order of its paths, a link to the next.
pub(super) fn payload(count: usize, files: usize) -> Vec<Entry> {
    let mut made = Vec::new();
    for at in 0..count {
        if at + 1 < count {
            made.push(link(&format!("d{at:05}/0n"), &format!("../d{:05}", at + 1)));
        }
        made.extend((0..files).map(|held| file(&format!("d{at:05}/f{held:04}"))));
    }
    made
}

/// Returns a link listed `depth` folders deep to a folder at the top
/// that holds `links` links, each to a folder of one file beside it.
pub(super) fn deep_open(depth: usize, links: usize) -> Vec<Entry> {
    let folder = deep_folder(depth);
    let mut made = vec![link(&format!("{folder}/l"), &format!("{}/t", ups(depth)))];
    for at in 0..links {
        made.push(link(&format!("t/k{at:04}"), &format!("../u{at:04}")));
        made.push(file(&format!("u{at:04}/f")));
    }
    made
}
