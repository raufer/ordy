// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded answers on which a reading under given roots and Python differ by a statement of `docs/spec/graph.md`: one list, which only shrinks.

/// The statement that says why a reading and Python differ on an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum States {
    /// 2.24: whether the file of `a.b` makes the name `c` is read from its
    /// text, and the edge to `a.b.c` is then possible, whether Python
    /// loads that module or never does.
    Makes,
    /// 2.37, and section 5's line on what an `__init__.py` assigns to
    /// `__path__`: what is assigned is not read, nor whether a run takes
    /// the block that holds the assignment.
    Assigned,
    /// 2.19, and section 5's line on a statement that names a package's
    /// file by the word `__init__`, which Python loads a second time.
    InitWord,
}

/// One bound: a file asked of a tree, the orders on which its answer
/// differs, and the statement that says why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bound {
    /// The tree's name.
    pub tree: &'static str,
    /// The file asked.
    pub file: &'static str,
    /// The orders, as the text spells them, with a space between two, or
    /// `*` for every order of the tree.
    pub orders: &'static str,
    /// The statement.
    pub states: States,
}

/// Every bound that a recorded answer meets. A reading that differs from
/// Python's answer where no entry says so, and an entry on whose answer
/// it does not differ, each fail the tests that hold a reading to the
/// recorded answers.
pub const BOUNDS: &[Bound] = &[
    // `import p.__init__`: Python loads the package's file once more, under
    // that name, and raises nothing; the reading writes a missing import.
    of("forms", "d/u16.py", States::InitWord),
    // `from p import c`, of a package whose file binds `c` by an
    // assignment: Python never loads the module `p.c`.
    of("what-an-init-makes", "d/u1.py", States::Makes),
    // Of one whose file holds a star import that binds no `c`: Python
    // loads the module.
    of("what-an-init-makes", "d/u3.py", States::Makes),
    // Of one whose file binds `__getattr__`, which answers for no name:
    // Python loads the module.
    of("what-an-init-makes", "d/u5.py", States::Makes),
    // Of one whose file binds `c` by a definition: never loaded.
    of("what-an-init-makes", "d/u7.py", States::Makes),
    // Of one whose file binds `c` by an import of another module: never
    // loaded.
    of("what-an-init-makes", "d/u8.py", States::Makes),
    // An assignment in an `except` clause that the run does not take:
    // Python holds a regular package, and finds no module in another
    // folder of the package's name.
    of("path-assigned", "d/u05.py", States::Assigned),
    // An assignment of the path as it stands, which adds no folder.
    of("path-assigned", "d/u10.py", States::Assigned),
];

/// Returns the bound that names `file` of `tree` on every order.
const fn of(tree: &'static str, file: &'static str, states: States) -> Bound {
    Bound {
        tree,
        file,
        orders: "*",
        states,
    }
}

/// Returns the bound that names the file `file` of the tree `tree` on the
/// order that the text spells `order`, with its place in [`BOUNDS`].
#[must_use]
pub fn bound(tree: &str, file: &str, order: &str) -> Option<(usize, States)> {
    let named = BOUNDS.iter().enumerate().find(|(_, bound)| {
        let on_order = bound.orders == "*" || bound.orders.split(' ').any(|one| one == order);
        bound.tree == tree && bound.file == file && on_order
    });
    named.map(|(at, bound)| (at, bound.states))
}
