// SPDX-License-Identifier: MIT OR Apache-2.0
//! A graph taken from where the last run of its tree's place kept it, where the key is the same, and a graph kept for the next run.

use std::collections::BTreeMap;

use graph::{Snapshot, Statements};
use ports::{Caches, Entry, GraphKey, Place, Stored, Tree, TreePath};

use super::key::{self, Found};
use super::record::Record;
use crate::build::facts::Read;
use crate::build::listed::{Listed, Said};
use crate::build::read::{AsRead, Stated};
use crate::build::threads::Threads;

/// Holds a graph taken from where it was kept: its snapshot, opened with every check, and what was kept beside it.
#[derive(Debug)]
pub(crate) struct Taken {
    /// The snapshot.
    pub(crate) snapshot: Snapshot,
    /// What the statements name outside the codebase, counted at link.
    pub(crate) statements: Statements,
    /// Each project's file, with what it states of its roots.
    pub(crate) projects: Vec<Stated>,
    /// The files not admitted and the capped ones.
    pub(crate) unread: (Vec<String>, Vec<String>),
}

/// Holds where a tree's graph is kept, and what the tree holds now: its place, the key's context, the tree, the entries that it lists, and what they list; and on how many threads its files are read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Here<'a, 't, T> {
    /// The tree's place.
    pub(crate) place: &'a Place,
    /// The context of the key that the graph is kept under.
    pub(crate) context: &'a GraphKey,
    /// The tree.
    pub(crate) tree: &'a T,
    /// The entries that the tree lists, in their order.
    pub(crate) entries: &'a [Entry],
    /// What those entries list: the files whose bytes linking reads.
    pub(crate) listed: &'a Listed<'t>,
    /// How many threads read its files at once.
    pub(crate) threads: Threads,
}

/// Returns the graph that `caches` keep at `here`, where the key that the tree gives now is the key that it was kept under; else each file read for the key, with what it gave, so that a run that links anew reads no file twice: none where no graph was kept or what was kept cannot be read, some where a file's bytes cannot be read, where the key differs or where the snapshot does not open. Where a file was read for its content id, for its stamp was not the one kept or not settled, the graph taken is kept again with the stamps that the tree gives now.
///
/// # Errors
///
/// Each file read for the key, with what it gave, where no graph is taken.
pub(crate) fn taken<'t, T: Tree + Sync>(
    caches: &impl Caches,
    here: &Here<'_, 't, T>,
) -> Result<Taken, Read<'t>> {
    let Here {
        place,
        context,
        tree,
        entries,
        listed,
        threads,
    } = *here;
    let Some(record) = caches.graph(place, context).and_then(Record::decode) else {
        return Err(Read::new());
    };
    let needed = listed.needed();
    let now = caches.begun();
    let projects = listed.projects();
    let Found { contents, read } = key::contents(tree, &record, &needed, &projects, now, threads);
    let Some(contents) = contents else {
        return Err(read);
    };
    if key::key(context, entries, &contents) != record.key {
        return Err(read);
    }
    let Record {
        key,
        table,
        statements,
        not_admitted,
        capped,
        projects,
        snapshot,
        ..
    } = record;
    let Ok(snapshot) = Snapshot::open(snapshot) else {
        return Err(read);
    };
    if !read.is_empty() {
        let contents: BTreeMap<&TreePath, [u8; 32]> = contents.into_iter().collect();
        let again = Record {
            key,
            begun: now,
            table: key::table(tree, &needed, &contents).unwrap_or(table),
            statements: statements.clone(),
            not_admitted: not_admitted.clone(),
            capped: capped.clone(),
            projects: projects.clone(),
            snapshot: snapshot.as_bytes().to_vec(),
        };
        // What the write did changes no answer: a graph not kept again is taken again, its files read once more.
        let _ = caches.keep_graph(place, context, &again.encode());
    }
    Ok(Taken {
        snapshot,
        statements,
        projects,
        unread: (not_admitted, capped),
    })
}

/// Keeps at `here`, for the next run of the tree, the graph `snapshot` that this run linked from `read`, with `said`, what the codebase says beside its facts, and `statements`, what linking counted; and says what the write did.
pub(crate) fn keep<T: Tree>(
    caches: &impl Caches,
    here: &Here<'_, '_, T>,
    read: (&AsRead, &Said),
    built: (&Statements, &Snapshot),
) -> Stored {
    let Here {
        place,
        context,
        tree,
        entries,
        listed,
        ..
    } = *here;
    let (read, said) = read;
    let (statements, snapshot) = built;
    let needed = listed.needed();
    let contents: BTreeMap<&TreePath, [u8; 32]> = read
        .contents
        .iter()
        .map(|(path, content)| (path, *content.bytes()))
        .collect();
    let Some(table) = key::table(tree, &needed, &contents) else {
        return Stored::NotWritten("a file that linking read has no content id".to_owned());
    };
    let pairs: Vec<(&TreePath, [u8; 32])> = needed
        .iter()
        .zip(&table)
        .map(|(path, row)| (*path, row.content))
        .collect();
    let record = Record {
        key: key::key(context, entries, &pairs),
        begun: caches.begun(),
        table,
        statements: statements.clone(),
        not_admitted: said.not_admitted.clone(),
        capped: said.capped.clone(),
        projects: said.projects.clone(),
        snapshot: snapshot.as_bytes().to_vec(),
    };
    caches.keep_graph(place, context, &record.encode())
}
