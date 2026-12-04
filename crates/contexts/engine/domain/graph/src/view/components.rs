// SPDX-License-Identifier: MIT OR Apache-2.0
//! The components of a view: the largest sets of files each of which reaches every other.

use super::condensed::Condensed;
use super::edges::View;
use crate::id::{FileId, Role};
use crate::snapshot::place;

/// The components of a view: the largest sets of its files each of which
/// reaches every other by the edges that the view follows.
///
/// Every file reaches itself, so every file is in one component, and a
/// file that no other file both reaches and is reached by is a component
/// alone. The components stand in the order of their first paths, and the
/// files of each in the order of their paths, so the same graph gives the
/// same components whatever order its content was given in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Components<R: Role> {
    /// For each file, in the order of the paths, the place of its component.
    of: Vec<usize>,
    /// Where each component's files start in `files`, and where the last
    /// one's end.
    starts: Vec<usize>,
    /// The files, by their component and then in their own order.
    files: Vec<FileId<R>>,
}

impl<R: Role> Components<R> {
    /// Returns how many components there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.starts.len().saturating_sub(1)
    }

    /// Returns whether there is no component: the graph holds no file.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns each component's files in the order of their paths, the
    /// components in the order of their first paths.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &[FileId<R>]> {
        self.starts.windows(2).map(|bounds| match bounds {
            [start, end] => self.files.get(*start..*end).unwrap_or_default(),
            _ => &[],
        })
    }

    /// Returns the component of `file`, its files in the order of their
    /// paths; none where the graph holds no such file.
    #[must_use]
    pub fn of(&self, file: FileId<R>) -> Option<&[FileId<R>]> {
        let at = *self.of.get(place(file.index()))?;
        let start = *self.starts.get(at)?;
        let end = *self.starts.get(at.checked_add(1)?)?;
        self.files.get(start..end)
    }

    /// Returns the components of `condensed`, numbered again in the order of
    /// their first paths, each one's files in their order.
    fn renumbered(condensed: &Condensed<R>) -> Self {
        let mut order: Vec<usize> = (0..condensed.len()).collect();
        order.sort_unstable_by_key(|number| condensed.files(*number).first().copied());
        let mut again = vec![0; order.len()];
        let mut starts = Vec::with_capacity(order.len() + 1);
        let mut files = Vec::new();
        starts.push(0);
        for (new, old) in order.iter().enumerate() {
            if let Some(slot) = again.get_mut(*old) {
                *slot = new;
            }
            files.extend_from_slice(condensed.files(*old));
            starts.push(files.len());
        }
        let count = u32::try_from(condensed.files_held()).unwrap_or(u32::MAX);
        let of = (0..count)
            .map(|index| {
                condensed
                    .of(FileId::new(index))
                    .and_then(|old| again.get(old).copied())
                    .unwrap_or_default()
            })
            .collect();
        Self { of, starts, files }
    }
}

impl<R: Role> View<'_, R> {
    /// Returns the components of the view: the largest sets of its files
    /// each of which reaches every other by the edges that the view
    /// follows, a file alone among them.
    ///
    /// They are the view's [`Condensed`] components, numbered again in the
    /// order of their first paths, so their work is that walk's: it grows
    /// with the files, the edge rows and the target sets' files of the
    /// graph, and not with its edges.
    #[must_use]
    pub fn components(&self) -> Components<R> {
        Components::renumbered(&self.condensed())
    }
}
