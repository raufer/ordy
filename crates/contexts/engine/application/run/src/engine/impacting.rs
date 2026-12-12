// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a change owes, as the building engine answers them: the test asked about read, the head's tree and the history, the head's commit and the base, the graphs built, the paths that the change touches, and the recording read where it is fresh (`docs/spec/impact.md`).

use std::collections::BTreeSet;
use std::path::Path;

use ::impact::{Ran, Recording, fresh};
use graph::{Alignment, Graph, Head, Selector};
use ports::{Caches, Entry, Parser, Projects, Recordings, Revisions, Stamp, Tree, WorkingTrees};

use super::asked::Asked;
use super::building::{Building, through};
use crate::impact::{self, Asking, Impacted, Unimpacted, Unrecorded};
use crate::resolve::{self, Side, Unresolved, refused, unbuilt};

/// How many seconds an hour holds.
const HOUR: i64 = 60 * 60;

impl<W, P, J, C, R> Building<W, P, J, C, R>
where
    W: WorkingTrees,
    W::Tree: Sync,
    <W::History as Revisions>::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
    R: Recordings,
{
    /// Returns the tests that the change of the folder that `asked` names
    /// owes: its head, the working tree there, or the revision that `asked`
    /// names, against the base, each merge base of the head's commit and the
    /// revision that `asking` names, or of the default branch of the
    /// history's remote where it names none; with what `asking` asks beside.
    ///
    /// # Errors
    ///
    /// Those of [`Engine::impact`](super::Engine::impact).
    pub(super) fn impacted(
        &self,
        asked: &Asked,
        asking: &Asking<'_>,
    ) -> Result<Impacted, Unimpacted> {
        let test = asking.test.map(impact::path).transpose()?;
        let folder = asked.folder();
        let trees = &self.outside().trees;
        let head = refused(folder, Side::Head);
        if let Some(at) = asked.revision() {
            let history = trees.history(Path::new(folder)).map_err(&head)?;
            let tree = history.tree(at).map_err(&head)?;
            return self.impacted_on(asked, (&tree, &history), asking, test.as_ref());
        }
        let tree = trees.working_tree(Path::new(folder)).map_err(&head)?;
        let history = trees.history(Path::new(folder)).map_err(&head)?;
        self.impacted_on(asked, (&tree, &history), asking, test.as_ref())
    }

    /// Returns the tests of [`Building::impacted`], whose head is `tree`, in
    /// the repository whose history is `history`.
    fn impacted_on<T: Tree + Sync>(
        &self,
        asked: &Asked,
        (tree, history): (&T, &W::History),
        asking: &Asking<'_>,
        test: Option<&Selector>,
    ) -> Result<Impacted, Unimpacted> {
        let folder = asked.folder();
        let entries = self.entries_of(folder, tree).map_err(unbuilt(Side::Head))?;
        let listed = through(folder, &entries).map_err(unbuilt(Side::Head))?;
        let resolved = resolve::resolved(history, folder, asked.revision(), asking.base)?;
        let (snapshot, said, _) = self
            .built_through(folder, tree, (&entries, &listed), asked.roots())
            .map_err(unbuilt(Side::Head))?;
        let commits = &resolved.base.commits;
        let recording = self.recording_of(tree, history, asking.recording, commits);
        // The folders of each side matter only to a list that a recording shows.
        let here = recording.is_ok().then(|| folders(&entries));
        let (snapshots, touched) = commits
            .iter()
            .map(|commit| {
                let at_base = history.tree(commit).map_err(refused(folder, Side::Base))?;
                let (snapshot, was, _) = self
                    .built(folder, &at_base, asked.roots())
                    .map_err(unbuilt(Side::Base))?;
                let touched = impact::touched((tree, &said), (&at_base, &was));
                let changes = tree
                    .changed_since(&at_base)
                    .map_err(refused(folder, Side::Base))?;
                let there = match &here {
                    Some(_) => Some(folders(
                        &at_base.entries().map_err(refused(folder, Side::Base))?,
                    )),
                    None => None,
                };
                let held = (here.as_ref(), there.as_ref());
                let paths = impact::touches(&changes, (&touched, &said, &was), held);
                Ok((snapshot, (touched, paths)))
            })
            .collect::<Result<(Vec<_>, Vec<_>), Unresolved>>()?;
        let head: Graph<'_, Head> = Graph::of(&snapshot);
        let bases: Vec<impact::Against<'_, '_>> = snapshots
            .iter()
            .map(|snapshot| Alignment::of(Graph::of(snapshot), head))
            .zip(touched)
            .map(|(aligned, (touched, touches))| (aligned, touched, touches))
            .collect();
        let working = asked.revision().is_none();
        let asked = (test, asking.chained);
        impact::impacted(
            (&head, &said),
            &bases,
            (resolved, working),
            asked,
            recording,
        )
    }

    /// Returns the recording that the file at `file` holds, where it is
    /// given, reads, is of the whole suite, and is fresh for each of
    /// `bases` in the history `history`: its commit each base or an
    /// ancestor of it, and each base made at most [`::impact::FRESH_FOR`]
    /// after it, both as the history records them. Kept beside the facts of
    /// `tree`'s place, by its file's stamp and the reader's number.
    ///
    /// # Errors
    ///
    /// Why no recording is read, the first that holds: none is given; it
    /// does not read; it is of part of the suite; its commit is no base nor
    /// an ancestor of one; a base was made too long after it.
    fn recording_of(
        &self,
        tree: &impl Tree,
        history: &W::History,
        file: Option<&Path>,
        bases: &[String],
    ) -> Result<Recording, Unrecorded> {
        let file = file.ok_or(Unrecorded::NotGiven)?;
        let recording = self.recording_read(tree, file)?;
        let recorded = recording.recorded();
        if recorded.ran == Ran::Part {
            return Err(Unrecorded::Part);
        }
        let no_ancestor = |base: &String| Unrecorded::NoAncestor {
            commit: recorded.revision.clone(),
            base: base.clone(),
        };
        let made = |commit: &str| history.made(commit).ok();
        for base in bases {
            let commit = history
                .commit(&recorded.revision)
                .map_err(|_| no_ancestor(base))?;
            let ancestor = commit == *base
                || history
                    .merge_bases(&commit, base)
                    .is_ok_and(|merged| merged.contains(&commit));
            let times = made(&commit).zip(made(base));
            let (Some((then, now)), true) = (times, ancestor) else {
                return Err(no_ancestor(base));
            };
            if !fresh(then, now) {
                let hours = now.saturating_sub(then) / HOUR;
                return Err(Unrecorded::Stale {
                    base: base.clone(),
                    hours,
                });
            }
        }
        Ok(recording)
    }

    /// Returns the recording that the file at `file` holds: the one that the
    /// last run of `tree`'s place kept, where it was kept under the file's
    /// stamp and the reader's number, else the file read and kept so for the
    /// next run, where its stamp is settled. What a write did changes no
    /// answer.
    ///
    /// # Errors
    ///
    /// [`Unrecorded::NotRead`], with what the reader says, where the file
    /// does not read.
    fn recording_read(&self, tree: &impl Tree, file: &Path) -> Result<Recording, Unrecorded> {
        let recordings = self.recordings();
        let (caches, extractor) = (&self.outside().caches, self.outside().parser.extractor());
        let begun = caches.begun();
        let place = tree.place();
        let stamp = recordings.stamp(file);
        let key = stamp.map(|stamp| {
            let mut key = file.to_string_lossy().into_owned().into_bytes();
            key.push(0);
            let Stamp {
                size,
                modified,
                changed,
                device,
                record,
                mode,
            } = stamp;
            let reader = recordings.reader();
            let said = format!("{size} {modified} {changed} {device} {record} {mode} {reader}");
            key.extend(said.into_bytes());
            key
        });
        let settled = stamp.is_some_and(|stamp| stamp.settled(begun, begun));
        if let (Some(place), Some(key), true) = (&place, &key, settled) {
            let kept = caches.recording(place, extractor);
            if let Some(recording) = kept.and_then(|bytes| Recording::from_laid(&bytes, key)) {
                return Ok(recording);
            }
        }
        let recording = recordings
            .read(file)
            .map_err(|refused| Unrecorded::NotRead(refused.to_string()))?;
        if let (Some(place), Some(key), true) = (&place, &key, settled) {
            let _ = caches.keep_recording(place, extractor, &recording.laid(key));
        }
        Ok(recording)
    }
}

/// Returns each folder that `entries` stand in, the top `""` among them.
fn folders(entries: &[Entry]) -> BTreeSet<String> {
    let mut folders = BTreeSet::from([String::new()]);
    for entry in entries {
        let Some(path) = entry.path.text() else {
            continue;
        };
        let mut at = path;
        while let Some((folder, _)) = at.rsplit_once('/') {
            if !folders.insert(folder.to_owned()) {
                break;
            }
            at = folder;
        }
    }
    folders
}
