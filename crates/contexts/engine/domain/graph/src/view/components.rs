// SPDX-License-Identifier: MIT OR Apache-2.0
//! The components of a view: the largest sets of files each of which reaches every other.

use super::edges::View;
use crate::graph::Edges;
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

    /// Returns the components of `files`, which stand in the order of
    /// their paths, where `raw` numbers each file's component in any order:
    /// the components numbered again by their first file, and each one's
    /// files gathered in their order.
    fn gathered(files: &[FileId<R>], raw: &[usize]) -> Self {
        let mut numbers = vec![usize::MAX; files.len()];
        let mut sizes: Vec<usize> = Vec::new();
        let mut of = Vec::with_capacity(files.len());
        for component in raw {
            let Some(number) = numbers.get_mut(*component) else {
                continue;
            };
            if *number == usize::MAX {
                *number = sizes.len();
                sizes.push(0);
            }
            if let Some(size) = sizes.get_mut(*number) {
                *size += 1;
            }
            of.push(*number);
        }
        let mut starts = Vec::with_capacity(sizes.len() + 1);
        let mut end = 0;
        starts.push(end);
        for size in sizes {
            end += size;
            starts.push(end);
        }
        let mut next = starts.clone();
        let mut gathered = files.to_vec();
        for (file, component) in files.iter().zip(&of) {
            let Some(slot) = next.get_mut(*component) else {
                continue;
            };
            if let Some(held) = gathered.get_mut(*slot) {
                *held = *file;
            }
            *slot += 1;
        }
        Self {
            of,
            starts,
            files: gathered,
        }
    }
}

/// Marks `file` as seen, and returns whether it was seen already; a file
/// that `seen` has no place for was.
fn seen_before<R: Role>(seen: &mut [bool], file: FileId<R>) -> bool {
    seen.get_mut(place(file.index()))
        .is_none_or(|seen| std::mem::replace(seen, true))
}

/// Gives `file` the component `number` where it has none, and returns
/// whether it did.
fn claimed<R: Role>(of: &mut [usize], file: FileId<R>, number: usize) -> bool {
    match of.get_mut(place(file.index())) {
        Some(held) if *held == usize::MAX => {
            *held = number;
            true
        }
        Some(_) | None => false,
    }
}

impl<'bytes, R: Role> View<'bytes, R> {
    /// Returns the components of the view: the largest sets of its files
    /// each of which reaches every other by the edges that the view
    /// follows, a file alone among them.
    ///
    /// Two walks over the edges find them, the first along the edges and
    /// the second against them, so the work grows with the files and the
    /// edges of the graph, and not with their product.
    #[must_use]
    pub fn components(&self) -> Components<R> {
        let files: Vec<FileId<R>> = self.graph().files().collect();
        let finished = self.finished(&files);
        let mut of = vec![usize::MAX; files.len()];
        let mut number = 0;
        let mut stack = Vec::new();
        for root in finished.iter().rev() {
            if !claimed(&mut of, *root, number) {
                continue;
            }
            stack.push(*root);
            while let Some(file) = stack.pop() {
                for edge in self.edges_to(file) {
                    if claimed(&mut of, edge.from, number) {
                        stack.push(edge.from);
                    }
                }
            }
            number += 1;
        }
        Components::gathered(&files, &of)
    }

    /// Returns `files` in the order in which a walk along the followed
    /// edges, started at each file in turn, is finished with them. Of two
    /// components the first of which reaches the second, the file of the
    /// first that is finished last comes after every file of the second,
    /// which is all that the second walk needs. Each file's edges are read
    /// once: a walk that comes back to a file goes on from where it left.
    fn finished(&self, files: &[FileId<R>]) -> Vec<FileId<R>> {
        let mut seen = vec![false; files.len()];
        let mut finished = Vec::with_capacity(files.len());
        let mut stack: Vec<(FileId<R>, Edges<'bytes, R>)> = Vec::new();
        for start in files {
            if seen_before(&mut seen, *start) {
                continue;
            }
            stack.push((*start, self.graph().edges_from(*start)));
            while let Some((file, edges)) = stack.last_mut() {
                let file = *file;
                let next =
                    edges.find(|edge| self.follows(edge) && !seen_before(&mut seen, edge.to));
                if let Some(edge) = next {
                    stack.push((edge.to, self.graph().edges_from(edge.to)));
                } else {
                    finished.push(file);
                    stack.pop();
                }
            }
        }
        finished
    }
}
