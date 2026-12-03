// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two roles of a graph in a comparison, and the ids that name a file, a mechanism, a unit and an external package inside the graph of one role.

use std::fmt;
use std::hash::Hash;
use std::marker::PhantomData;

/// Closes [`Role`]: a type outside this crate is no role.
mod sealed {
    /// What only this crate's two markers implement.
    pub trait Sealed {}
}

/// The role of a graph in a comparison of two: [`Base`] or [`Head`].
///
/// A graph and every id of it carry their role as a type, so that an id of
/// the base is never given to the graph of the head: the two do not unify.
/// The snapshot's bytes say no role, which is chosen where they are read.
/// The type does not tell two graphs of one role apart: an id of one given
/// to the other names nothing there, or another file.
///
/// # Examples
///
/// An id is given back to the graph of its own role:
///
/// ```
/// use ordy_graph::{Base, Builder, Graph, Head, Kind};
///
/// let mut builder = Builder::default();
/// builder.file("app.py", Kind::Source);
/// let snapshot = builder.freeze()?;
/// let base: Graph<'_, Base> = Graph::of(&snapshot);
/// let head: Graph<'_, Head> = Graph::of(&snapshot);
///
/// let file = base.file("app.py").ok_or("the graph holds the file")?;
///
/// assert_eq!(base.path(file), Some("app.py"));
/// assert_eq!(head.files().len(), 1);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// The same lines do not build where the id of the base is given to the
/// graph of the head:
///
/// ```compile_fail
/// use ordy_graph::{Base, Builder, Graph, Head, Kind};
///
/// let mut builder = Builder::default();
/// builder.file("app.py", Kind::Source);
/// let snapshot = builder.freeze()?;
/// let base: Graph<'_, Base> = Graph::of(&snapshot);
/// let head: Graph<'_, Head> = Graph::of(&snapshot);
///
/// let file = base.file("app.py").ok_or("the graph holds the file")?;
///
/// assert_eq!(head.path(file), Some("app.py"));
/// assert_eq!(head.files().len(), 1);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub trait Role: sealed::Sealed + Copy + Ord + Hash + fmt::Debug + 'static {}

/// Marks the graph of the base, and every id of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Base {}

/// Marks the graph of the head, and every id of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Head {}

impl sealed::Sealed for Base {}
impl sealed::Sealed for Head {}
impl Role for Base {}
impl Role for Head {}

/// An id: a place of one of its graph's lists.
pub(crate) trait Id: Copy {
    /// Returns the id at `place` of its graph's list, counted from 0.
    fn at(place: u32) -> Self;

    /// Returns the id's place in its graph's list, counted from 0.
    fn place(self) -> u32;
}

/// Writes an id: a number inside the graph of one role, its type, its place
/// and its text for a failing test.
macro_rules! id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name<R: Role> {
            index: u32,
            role: PhantomData<fn() -> R>,
        }

        impl<R: Role> $name<R> {
            /// Returns the id at `index` of its graph's list.
            pub(crate) const fn new(index: u32) -> Self {
                Self {
                    index,
                    role: PhantomData,
                }
            }

            /// Returns the id's place in its graph's list, counted from 0.
            #[must_use]
            pub const fn index(self) -> u32 {
                self.index
            }
        }

        impl<R: Role> Id for $name<R> {
            fn at(place: u32) -> Self {
                Self::new(place)
            }

            fn place(self) -> u32 {
                self.index
            }
        }

        impl<R: Role> fmt::Debug for $name<R> {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(formatter, concat!(stringify!($name), "({})"), self.index)
            }
        }
    };
}

id! {
    /// Names one file of the graph of the role `R`: its place among the
    /// graph's paths in their order, so that two ids of one graph compare as
    /// their paths do.
    FileId
}

id! {
    /// Names one mechanism of the graph of the role `R`: the place of its
    /// label among the graph's labels in their order.
    MechanismId
}

id! {
    /// Names one unit of the graph of the role `R`: the place of its name
    /// among the graph's unit names in their order.
    UnitId
}

id! {
    /// Names one external package of the graph of the role `R`: the place
    /// of its import root among the graph's import roots in their order.
    ExternalId
}
