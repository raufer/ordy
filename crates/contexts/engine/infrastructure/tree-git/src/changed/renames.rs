// SPDX-License-Identifier: MIT OR Apache-2.0
//! What changed between two trees, each file that left a path of the base paired with one that reached a path of the head as git's rename detection pairs them: the same bytes first, then a file of the same name alike, then the files most alike.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use ports::{Carried, Changes, Entry, Moved, Stands, Token, Tree, TreeError, TreePath};

use super::spans::{Spans, score};

/// The least score of two files paired by their likeness: half of
/// [`MAX_SCORE`](super::spans::MAX_SCORE), git's default.
const LEAST: u64 = 30_000;

/// The score that two files of the same name must pass to be paired before
/// the others: halfway from [`LEAST`] to the whole score.
const LEAST_OF_A_NAME: u64 = 45_000;

/// The most same-bytes files of the base that one file of the head looks
/// at.
const SAME_BYTES_LOOKED_AT: usize = 100;

/// How many files of the base each file of the head keeps as its best.
const KEPT: usize = 4;

/// The most files of the head and of the base, each count multiplied by
/// itself, whose every pair is scored: past it, no file is paired by its
/// likeness alone.
const LIMIT: usize = 1000;

/// What stands at a place, with a file's token: what two trees are compared
/// by.
#[derive(PartialEq, Eq)]
enum Stood {
    /// A file, by its token.
    File(Token),
    /// A link, by its target.
    Link(Vec<u8>),
    /// A nested tree.
    Nested,
}

/// Returns what changed from `base` to `head`, two trees of one
/// repository, whose tokens are the ids of git's objects.
///
/// A path of one tree alone is removed or added, and a path of both is
/// changed where what stands there differs. Then each file that the base
/// alone holds is paired with a file that the head alone holds, as git's
/// rename detection pairs them with its defaults, its similarity at 50%,
/// and with no copy and no empty file: each pair is a move, that carried
/// its bytes whole where the two files share a token and is alike
/// otherwise. A link, a nested tree and an empty file of the head never
/// move.
///
/// # Errors
///
/// As [`Tree::entries`], [`Tree::tokens`] and [`Tree::bytes`], of either
/// tree.
pub(crate) fn between<B: Tree, H: Tree>(base: &B, head: &H) -> Result<Changes, TreeError> {
    let empty = &Token::new(gix::ObjectId::empty_blob(gix::hash::Kind::Sha1).as_bytes());
    let (before, after) = (stood(base)?, stood(head)?);
    let mut changes = Changes::default();
    let mut sources: Vec<(TreePath, Token)> = Vec::new();
    let mut destinations: Vec<(TreePath, Token)> = Vec::new();
    for (path, was) in &before {
        match (after.get(path), was) {
            (Some(is), _) if is != was => changes.changed.push(path.clone()),
            (Some(_), _) => {}
            (None, Stood::File(token)) => sources.push((path.clone(), token.clone())),
            (None, Stood::Link(_) | Stood::Nested) => changes.removed.push(path.clone()),
        }
    }
    for (path, is) in &after {
        match (before.contains_key(path), is) {
            (true, _) => {}
            (false, Stood::File(token)) if token != empty => {
                destinations.push((path.clone(), token.clone()));
            }
            (false, Stood::File(_) | Stood::Link(_) | Stood::Nested) => {
                changes.added.push(path.clone());
            }
        }
    }
    let found = paired(base, head, &sources, &destinations)?;
    for (at, (path, _)) in sources.iter().enumerate() {
        if !found.used.get(at).copied().unwrap_or(false) {
            changes.removed.push(path.clone());
        }
    }
    for ((to, _), paired) in destinations.into_iter().zip(found.paired) {
        match paired.and_then(|(at, carried)| Some((sources.get(at)?, carried))) {
            Some(((from, _), carried)) => changes.moved.push(Moved {
                from: from.clone(),
                to,
                carried,
            }),
            None => changes.added.push(to),
        }
    }
    Ok(changes.sorted())
}

/// Returns the moves from `base` to `head`, two trees of one repository,
/// whose tokens are the ids of git's objects: those of [`between`], found
/// from the files that one tree alone holds at their paths, with no token
/// read of a path that both hold.
///
/// # Errors
///
/// As [`Tree::entries`], [`Tree::tokens`] and [`Tree::bytes`], of either
/// tree.
pub(crate) fn moved<B: Tree, H: Tree>(base: &B, head: &H) -> Result<Vec<Moved>, TreeError> {
    let empty = Token::new(gix::ObjectId::empty_blob(gix::hash::Kind::Sha1).as_bytes());
    let (olds, news) = (base.entries()?, head.entries()?);
    let paths = |entries: &[Entry]| -> BTreeSet<TreePath> {
        entries.iter().map(|entry| entry.path.clone()).collect()
    };
    let (held_before, held_after) = (paths(&olds), paths(&news));
    let alone = |entries: Vec<Entry>, other: &BTreeSet<TreePath>| -> Vec<TreePath> {
        entries
            .into_iter()
            .filter(|entry| entry.stands == Stands::File && !other.contains(&entry.path))
            .map(|entry| entry.path)
            .collect()
    };
    let (left, arrived) = (alone(olds, &held_after), alone(news, &held_before));
    let sources: Vec<(TreePath, Token)> = left.iter().cloned().zip(base.tokens(&left)?).collect();
    let destinations: Vec<(TreePath, Token)> = arrived
        .iter()
        .cloned()
        .zip(head.tokens(&arrived)?)
        .filter(|(_, token)| *token != empty)
        .collect();
    let found = paired(base, head, &sources, &destinations)?;
    let mut moves: Vec<Moved> = destinations
        .into_iter()
        .zip(found.paired)
        .filter_map(|((to, _), paired)| {
            let (at, carried) = paired?;
            let (from, _) = sources.get(at)?;
            let from = from.clone();
            Some(Moved { from, to, carried })
        })
        .collect();
    moves.sort();
    Ok(moves)
}

/// Returns the files of `sources`, of the base alone, paired with those of
/// `destinations`, of the head alone: the same bytes first, then a file of
/// the same name alike, then the files most alike.
fn paired<B: Tree, H: Tree>(
    base: &B,
    head: &H,
    sources: &[(TreePath, Token)],
    destinations: &[(TreePath, Token)],
) -> Result<Found, TreeError> {
    let mut found = Found::new(sources.len(), destinations.len());
    found.same_bytes(sources, destinations);
    let mut spans = Read::new(base, head, sources, destinations);
    found.same_names(sources, destinations, &mut spans)?;
    found.most_alike(sources, destinations, &mut spans)?;
    Ok(found)
}

/// The pairs found so far.
struct Found {
    /// For each file of the head alone, the file of the base alone that it
    /// is paired with, by its place, and how the move is known.
    paired: Vec<Option<(usize, Carried)>>,
    /// For each file of the base alone, whether it is paired.
    used: Vec<bool>,
}

/// A file of the base scored for a file of the head: its score, whether
/// the two share their name, and the two by their places.
#[derive(Clone, Copy)]
struct Scored {
    /// The score.
    score: u64,
    /// Whether the two files share their name, the part of their paths
    /// after the last slash.
    same_name: bool,
    /// The file of the head, by its place.
    destination: usize,
    /// The file of the base, by its place.
    source: usize,
}

impl Found {
    /// Returns no pair, of `sources` files of the base and `destinations`
    /// of the head.
    fn new(sources: usize, destinations: usize) -> Self {
        Self {
            paired: vec![None; destinations],
            used: vec![false; sources],
        }
    }

    /// Pairs the file of the base at `source` with that of the head at
    /// `destination`, known as `carried`.
    fn pair(&mut self, source: usize, destination: usize, carried: Carried) {
        if let Some(slot) = self.paired.get_mut(destination) {
            *slot = Some((source, carried));
        }
        if let Some(used) = self.used.get_mut(source) {
            *used = true;
        }
    }

    /// Returns whether the file of the base at `source` is paired.
    fn is_used(&self, source: usize) -> bool {
        self.used.get(source).copied().unwrap_or(true)
    }

    /// Returns whether the file of the head at `destination` is paired.
    fn is_paired(&self, destination: usize) -> bool {
        self.paired.get(destination).is_none_or(Option::is_some)
    }

    /// Pairs each file of the head, in the order of the paths, with a file
    /// of the base that is not yet paired and holds the same bytes: one of
    /// the same name before any other, and otherwise the first by its
    /// path, among the first hundred looked at.
    fn same_bytes(&mut self, sources: &[(TreePath, Token)], destinations: &[(TreePath, Token)]) {
        let mut by_token: BTreeMap<&Token, Vec<usize>> = BTreeMap::new();
        for (at, (_, token)) in sources.iter().enumerate() {
            by_token.entry(token).or_default().push(at);
        }
        for (destination, (to, token)) in destinations.iter().enumerate() {
            let Some(alike) = by_token.get(token) else {
                continue;
            };
            let mut best: Option<(usize, u8)> = None;
            let mut looked = 0;
            for &source in alike {
                if self.is_used(source) {
                    continue;
                }
                let named = sources
                    .get(source)
                    .is_some_and(|(from, _)| same_name(from, to));
                let rank = 1 + u8::from(named);
                if best.is_none_or(|(_, top)| rank > top) {
                    best = Some((source, rank));
                    if rank == 2 {
                        break;
                    }
                }
                looked += 1;
                if looked == SAME_BYTES_LOOKED_AT {
                    break;
                }
            }
            if let Some((source, _)) = best {
                self.pair(source, destination, Carried::Whole);
            }
        }
    }

    /// Pairs each file of the base not yet paired whose name no other such
    /// file holds with the file of the head not yet paired whose name is
    /// the same and that no other holds, in the order of the base's paths,
    /// where its score passes [`LEAST_OF_A_NAME`].
    fn same_names<B: Tree, H: Tree>(
        &mut self,
        sources: &[(TreePath, Token)],
        destinations: &[(TreePath, Token)],
        spans: &mut Read<'_, B, H>,
    ) -> Result<(), TreeError> {
        let mut theirs: BTreeMap<&[u8], Option<usize>> = BTreeMap::new();
        for (at, (path, _)) in destinations.iter().enumerate() {
            if !self.is_paired(at) {
                theirs
                    .entry(name(path))
                    .and_modify(|one| *one = None)
                    .or_insert(Some(at));
            }
        }
        let mut ours: BTreeMap<&[u8], Option<usize>> = BTreeMap::new();
        for (at, (path, _)) in sources.iter().enumerate() {
            if !self.is_used(at) {
                ours.entry(name(path))
                    .and_modify(|one| *one = None)
                    .or_insert(Some(at));
            }
        }
        for (name, one) in ours {
            let (Some(source), Some(Some(destination))) = (one, theirs.get(name).copied()) else {
                continue;
            };
            if spans.score(source, destination, LEAST_OF_A_NAME)? > LEAST_OF_A_NAME {
                self.pair(source, destination, Carried::Alike);
            }
        }
        Ok(())
    }

    /// Pairs the files not yet paired by their likeness, unless there are
    /// more than [`LIMIT`] squared pairs of them: each file of the head
    /// keeps the [`KEPT`] files of the base with the best scores, and the
    /// pairs kept are taken from the best score down, one of the same name
    /// first among those of one score, each while neither of its files is
    /// paired and its score reaches [`LEAST`].
    fn most_alike<B: Tree, H: Tree>(
        &mut self,
        sources: &[(TreePath, Token)],
        destinations: &[(TreePath, Token)],
        spans: &mut Read<'_, B, H>,
    ) -> Result<(), TreeError> {
        let left: Vec<usize> = (0..sources.len()).filter(|at| !self.is_used(*at)).collect();
        let arrived: Vec<usize> = (0..destinations.len())
            .filter(|at| !self.is_paired(*at))
            .collect();
        if left.is_empty() || arrived.is_empty() || left.len() * arrived.len() > LIMIT * LIMIT {
            return Ok(());
        }
        let mut kept: Vec<Option<Scored>> = Vec::with_capacity(arrived.len() * KEPT);
        for &destination in &arrived {
            let mut best: [Option<Scored>; KEPT] = [None; KEPT];
            for &source in &left {
                let same_name = match (sources.get(source), destinations.get(destination)) {
                    (Some((from, _)), Some((to, _))) => same_name(from, to),
                    (None, _) | (_, None) => false,
                };
                let scored = Scored {
                    score: spans.score(source, destination, LEAST)?,
                    same_name,
                    destination,
                    source,
                };
                kept_if_better(&mut best, scored);
            }
            kept.extend(best);
        }
        kept.sort_by_key(|scored| rank(scored.as_ref()));
        for scored in kept {
            let Some(scored) = scored.filter(|scored| scored.score >= LEAST) else {
                break;
            };
            if !self.is_paired(scored.destination) && !self.is_used(scored.source) {
                self.pair(scored.source, scored.destination, Carried::Alike);
            }
        }
        Ok(())
    }
}

/// Returns where `scored` stands among the pairs kept, the best first: a
/// pair before no pair, a higher score before a lower, and of one score a
/// pair of the same name first.
fn rank(scored: Option<&Scored>) -> (bool, Reverse<u64>, Reverse<bool>) {
    match scored {
        Some(scored) => (false, Reverse(scored.score), Reverse(scored.same_name)),
        None => (true, Reverse(0), Reverse(false)),
    }
}

/// Keeps `scored` among `best` in place of the worst, the first of the
/// worst by place, where that is worse than `scored`.
fn kept_if_better(best: &mut [Option<Scored>; KEPT], scored: Scored) {
    let mut worst = 0;
    for (at, one) in best.iter().enumerate().skip(1) {
        if best
            .get(worst)
            .is_some_and(|other| rank(one.as_ref()) > rank(other.as_ref()))
        {
            worst = at;
        }
    }
    if let Some(slot) = best.get_mut(worst)
        && rank(slot.as_ref()) > rank(Some(&scored))
    {
        *slot = Some(scored);
    }
}

/// Returns whether `one` and `other` share their name.
fn same_name(one: &TreePath, other: &TreePath) -> bool {
    name(one) == name(other)
}

/// Returns the name of `path`: the part of its bytes after its last slash.
fn name(path: &TreePath) -> &[u8] {
    let bytes = path.as_bytes();
    bytes.rsplit(|byte| *byte == b'/').next().unwrap_or(bytes)
}

/// Returns what stands at each path of `tree`, each file with its token.
fn stood<T: Tree>(tree: &T) -> Result<BTreeMap<TreePath, Stood>, TreeError> {
    let entries = tree.entries()?;
    let files: Vec<TreePath> = entries
        .iter()
        .filter(|entry| entry.stands == Stands::File)
        .map(|entry| entry.path.clone())
        .collect();
    let mut tokens = tree.tokens(&files)?.into_iter();
    let mut stood = BTreeMap::new();
    for Entry { path, stands } in entries {
        let what = match stands {
            Stands::File => match tokens.next() {
                Some(token) => Stood::File(token),
                None => {
                    return Err(TreeError::Unreadable {
                        what: format!("The token of `{path}`"),
                        why: "the tree gave fewer tokens than the paths asked".to_owned(),
                    });
                }
            },
            Stands::Link(target) => Stood::Link(target),
            Stands::Nested => Stood::Nested,
        };
        stood.insert(path, what);
    }
    Ok(stood)
}

/// The spans of the files of the base alone and of the head alone, each
/// read once, when it is first asked for.
struct Read<'t, B, H> {
    /// The base.
    base: &'t B,
    /// The head.
    head: &'t H,
    /// The paths of the files of the base alone.
    sources: Vec<TreePath>,
    /// The paths of the files of the head alone.
    destinations: Vec<TreePath>,
    /// The spans of each file of the base alone that was read.
    of_sources: BTreeMap<usize, Spans>,
    /// The spans of each file of the head alone that was read.
    of_destinations: BTreeMap<usize, Spans>,
}

impl<'t, B: Tree, H: Tree> Read<'t, B, H> {
    /// Returns nothing read of `sources`, files of `base`, and of
    /// `destinations`, files of `head`.
    fn new(
        base: &'t B,
        head: &'t H,
        sources: &[(TreePath, Token)],
        destinations: &[(TreePath, Token)],
    ) -> Self {
        Self {
            base,
            head,
            sources: sources.iter().map(|(path, _)| path.clone()).collect(),
            destinations: destinations.iter().map(|(path, _)| path.clone()).collect(),
            of_sources: BTreeMap::new(),
            of_destinations: BTreeMap::new(),
        }
    }

    /// Returns the score of the file of the base at `source` taken for the
    /// file of the head at `destination`, against `minimum`, reading each
    /// file the first time that it is asked for.
    fn score(&mut self, source: usize, destination: usize, minimum: u64) -> Result<u64, TreeError> {
        if !self.of_sources.contains_key(&source) {
            let path = self.sources.get(source).ok_or_else(|| unplaced(source))?;
            let spans = Spans::of(&self.base.bytes(path)?);
            self.of_sources.insert(source, spans);
        }
        if !self.of_destinations.contains_key(&destination) {
            let path = self
                .destinations
                .get(destination)
                .ok_or_else(|| unplaced(destination))?;
            let spans = Spans::of(&self.head.bytes(path)?);
            self.of_destinations.insert(destination, spans);
        }
        match (
            self.of_sources.get(&source),
            self.of_destinations.get(&destination),
        ) {
            (Some(from), Some(to)) => Ok(score(from, to, minimum)),
            (None, _) => Err(unplaced(source)),
            (_, None) => Err(unplaced(destination)),
        }
    }
}

/// Returns the failure of a place that no file holds, which a pairing
/// never asks for.
fn unplaced(at: usize) -> TreeError {
    TreeError::Unreadable {
        what: format!("The file at place {at} of a pairing"),
        why: "no file of the trees stands there".to_owned(),
    }
}
