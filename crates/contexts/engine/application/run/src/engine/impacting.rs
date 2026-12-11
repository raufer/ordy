// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a change can reach, as the building engine answers them: the test asked about read, the head's tree and the history, the head's commit and the base, the graphs built, and the files that the change touches (`docs/spec/impact.md`).

use std::path::Path;

use graph::{Alignment, Graph, Head, Selector};
use ports::{Caches, Parser, Projects, Revisions, Tree, WorkingTrees};

use super::asked::Asked;
use super::building::{Building, through};
use crate::impact::{self, Impacted, Unimpacted};
use crate::resolve::{self, Side, Unresolved, refused, unbuilt};

impl<W, P, J, C> Building<W, P, J, C>
where
    W: WorkingTrees,
    W::Tree: Sync,
    <W::History as Revisions>::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the tests that the change of the folder that `asked` names
    /// can reach: its head, the working tree there, or the revision that
    /// `asked` names, against the base, each merge base of the head's commit
    /// and `base`, or of the default branch of the history's remote where
    /// `base` names none; with the chain of the one at `test`, where it is
    /// given.
    ///
    /// # Errors
    ///
    /// Those of [`Engine::impact`](super::Engine::impact).
    pub(super) fn impacted(
        &self,
        asked: &Asked,
        base: Option<&str>,
        test: Option<&str>,
    ) -> Result<Impacted, Unimpacted> {
        let test = test.map(impact::path).transpose()?;
        let folder = asked.folder();
        let trees = &self.outside().trees;
        let head = refused(folder, Side::Head);
        if let Some(at) = asked.revision() {
            let history = trees.history(Path::new(folder)).map_err(&head)?;
            let tree = history.tree(at).map_err(&head)?;
            return self.impacted_on(asked, (&tree, &history), base, test.as_ref());
        }
        let tree = trees.working_tree(Path::new(folder)).map_err(&head)?;
        let history = trees.history(Path::new(folder)).map_err(&head)?;
        self.impacted_on(asked, (&tree, &history), base, test.as_ref())
    }

    /// Returns the tests of [`Building::impacted`], whose head is `tree`, in
    /// the repository whose history is `history`.
    fn impacted_on<T: Tree + Sync>(
        &self,
        asked: &Asked,
        (tree, history): (&T, &W::History),
        base: Option<&str>,
        test: Option<&Selector>,
    ) -> Result<Impacted, Unimpacted> {
        let folder = asked.folder();
        let entries = self.entries_of(folder, tree).map_err(unbuilt(Side::Head))?;
        let listed = through(folder, &entries).map_err(unbuilt(Side::Head))?;
        let resolved = resolve::resolved(history, folder, asked.revision(), base)?;
        let (snapshot, said, _) = self
            .built_through(folder, tree, (&entries, &listed), asked.roots())
            .map_err(unbuilt(Side::Head))?;
        let (snapshots, touched) = resolved
            .base
            .commits
            .iter()
            .map(|commit| {
                let at_base = history.tree(commit).map_err(refused(folder, Side::Base))?;
                let (snapshot, was, _) = self
                    .built(folder, &at_base, asked.roots())
                    .map_err(unbuilt(Side::Base))?;
                let touched = impact::touched((tree, &said), (&at_base, &was));
                Ok((snapshot, touched))
            })
            .collect::<Result<(Vec<_>, Vec<_>), Unresolved>>()?;
        let head: Graph<'_, Head> = Graph::of(&snapshot);
        let bases: Vec<impact::Against<'_, '_>> = snapshots
            .iter()
            .map(|snapshot| Alignment::of(Graph::of(snapshot), head))
            .zip(touched)
            .collect();
        let working = asked.revision().is_none();
        impact::impacted((&head, &said), &bases, (resolved, working), test)
    }
}
