// SPDX-License-Identifier: MIT OR Apache-2.0
//! The most bytes that the reading of a tree through its links holds
//! while it runs, beyond the answer that it returns, whatever field or
//! row keeps them: counted by this binary's allocator, which no other
//! test shares, so that the verdict is one however the tests are run.

use ordy_ports::{Entry, Stands, TreePath, read_through};
use peak_alloc::PeakAlloc;

/// The allocator of this binary: the system's, with a count of the bytes
/// that are allocated and of their most.
#[global_allocator]
static ALLOCATED: PeakAlloc = PeakAlloc;

/// How many bytes of its listing a reading has for each byte that it may
/// hold at their most beyond its answer: it may hold half of its
/// listing's bytes. The readings of this file's shapes hold between 22
/// and 30 bytes for each 100 of their listings.
const LISTING_FOR_EACH: usize = 2;

/// Returns the entry at the path that `text` spells, at which `stands`
/// stands; a path that these shapes spell is always one.
fn entry(text: String, stands: Stands) -> Option<Entry> {
    let path = TreePath::new(text).ok()?;
    Some(Entry { path, stands })
}

/// Returns the entry of a link at `path` whose target is `target`.
fn link(path: String, target: &str) -> Option<Entry> {
    entry(path, Stands::Link(target.as_bytes().to_vec()))
}

/// Returns `files` files in `folder`, each named by 400 bytes.
fn long(folder: &str, files: usize) -> impl Iterator<Item = Entry> + '_ {
    (0..files).filter_map(move |at| entry(format!("{folder}/f{at:0399}"), Stands::File))
}

/// Returns `folders` folders in a row, each with `files` files and, last
/// in the order of its paths, a link to the next; and, last of all, a
/// link at the top to the first.
fn row(folders: usize, files: usize) -> Vec<Entry> {
    let mut made = Vec::new();
    for at in 0..folders {
        made.extend(long(&format!("d{at:02}"), files));
        if at + 1 < folders {
            made.extend(link(format!("d{at:02}/zn"), &format!("../d{:02}", at + 1)));
        }
    }
    made.extend(link("z".to_owned(), "d00"));
    made
}

/// Returns a folder of `files` files, and `links` links to it at the top.
fn fan(links: usize, files: usize) -> Vec<Entry> {
    let leading = (0..links).filter_map(|at| link(format!("l{at:02}"), "d"));
    long("d", files).chain(leading).collect()
}

/// Returns three folders of `files` files each, each with a link to each
/// of the two others.
fn ring(files: usize) -> Vec<Entry> {
    let mut made = Vec::new();
    for folder in ["a", "b", "c"] {
        made.extend(long(folder, files));
        for other in ["a", "b", "c"].into_iter().filter(|other| *other != folder) {
            made.extend(link(format!("{folder}/to-{other}"), &format!("../{other}")));
        }
    }
    made
}

/// Returns how many bytes the listing of `entries` holds, its paths and
/// its targets; the most bytes that reading it held beyond the answer
/// that it returned, taken around that call alone; and whether the
/// reading is whole, cut at no bound.
fn measured(entries: &[Entry]) -> (usize, usize, bool) {
    let target = |entry: &Entry| match &entry.stands {
        Stands::Link(target) => target.len(),
        Stands::File | Stands::Nested => 0,
    };
    let bytes = |entry: &Entry| entry.path.as_bytes().len() + target(entry);
    let listing: usize = entries.iter().map(bytes).sum();
    ALLOCATED.reset_peak_usage();
    let read = read_through(entries);
    let (most, kept) = (ALLOCATED.peak_usage(), ALLOCATED.current_usage());
    let whole = read.is_ok_and(|read| !read.cut);
    (listing, most.saturating_sub(kept), whole)
}

/// A reading holds, beyond the answer that it returns, at most half as many bytes as its listing holds, whatever keeps them.
///
/// Scenario: the members are three shapes whose files are each named by 400 bytes, each at two sizes: a row of 4 folders of 30 files, and of 8 of 60, each folder with a link to the next after its files, and a link at the top to the first, which is read last and under which a walk reads every folder, one under another; a folder of 100 files, and of 200, with 4 links to it, read after it; and three folders of 30 files, and of 60, each with a link to each of the two others after its files. Each is read with the allocator of this binary counting, which no other test shares: the most bytes allocated at once during the call, less the bytes still allocated when it returns, which are the answer's. What this sees is a walk that keeps, for each folder that it is reading, a list of a path for each entry of that folder, whole until the folder's reading ends: at the end of each shape it holds the bytes of each folder that it then reads again. What it does not see: such a list dropped path by path as each entry is read; a reading that is cut at the bound; and a link read before its folder's files, after which the answer gains more than was kept.
///
/// Expected behavior:
/// - the members hold 124 and 488, 104 and 204, and 96 and 186 entries: each file and each link that their makers give;
/// - each reading is whole, cut at no bound;
/// - each holds at least one byte for each entry beyond its answer, so the count is this binary's;
/// - none holds more than one byte beyond its answer for each two bytes of its listing: the list of the members that do, each with those bytes and its listing's, is empty.
#[test]
fn a_reading_holds_at_most_half_its_listing_beyond_its_answer() {
    let members = [
        ("a row of 4", 124, row(4, 30)),
        ("a row of 8", 488, row(8, 60)),
        ("a fan of 100", 104, fan(4, 100)),
        ("a fan of 200", 204, fan(4, 200)),
        ("a ring of 30", 96, ring(30)),
        ("a ring of 60", 186, ring(60)),
    ];
    let mut over = Vec::new();
    for (name, held, entries) in &members {
        let (listing, beyond, whole) = measured(entries);

        assert_eq!(entries.len(), *held, "{name}");
        assert!(whole, "{name}");
        assert!(beyond >= entries.len(), "{name}: {beyond} bytes");
        if LISTING_FOR_EACH * beyond > listing {
            over.push((*name, beyond, listing));
        }
    }
    assert_eq!(over, [], "bytes beyond the answer, and the listing's");
}
