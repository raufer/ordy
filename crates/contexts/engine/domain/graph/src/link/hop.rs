// SPDX-License-Identifier: MIT OR Apache-2.0
//! The hop word of where an import's statement stands, read from its facts (2.6 of `docs/spec/graph.md`).

use facts::{Body, Clause, Guard, Import, Imported, Within};

use crate::edge::Loads;

/// Returns the guards among `within`, from the outside in.
fn guards<'facts>(within: &'facts [&Within]) -> impl Iterator<Item = Guard> + 'facts {
    within.iter().filter_map(|around| match around {
        Within::Guard(guard) => Some(*guard),
        Within::Body(_) => None,
    })
}

/// Returns the bodies among `within`, from the outside in.
fn bodies<'facts>(within: &'facts [&'facts Within]) -> impl Iterator<Item = &'facts Body> {
    within.iter().filter_map(|around| match around {
        Within::Body(body) => Some(body),
        Within::Guard(_) => None,
    })
}

/// Returns whether Python keeps `import`, which stands in `within`, eager
/// where the lazy mode of a run, or its module's list of lazy modules,
/// would make it lazy: in the `try` or an `except` clause of a `try`
/// statement, at any depth; in the `else` clause of one that has a
/// `finally` clause; a star import; and in a class body.
fn kept_eager(import: &Import, within: &[&Within]) -> bool {
    let eager = |guard| {
        matches!(
            guard,
            Guard::Try(Clause::Try { .. } | Clause::Except { .. } | Clause::Else { finally: true })
        )
    };
    matches!(import.imported, Imported::Star { .. })
        || guards(within).any(eager)
        || bodies(within).any(|body| matches!(body, Body::Class { .. }))
}

/// Returns the hop word of `import`, whose statement stands in `within`,
/// from the outside in, in the order of 2.6: for types only
/// under an `if TYPE_CHECKING:`, at any depth; else later, with a
/// function's or a method's body among its bodies, or in a main guard's
/// body, as `main` says, which runs only where the file runs as the
/// program; else at import. An import that stands at import by that order
/// and is lazy loads later, unless its bound name is used while its module
/// loads: one written `lazy`; and, where `made_lazy` says that the run's
/// lazy mode or the module's list of lazy modules makes it so, one that
/// Python does not keep eager.
pub(super) fn hop_word(
    import: &Import,
    within: &[&Within],
    main: MainGuard,
    made_lazy: Made,
) -> Loads {
    let lazy = import.lazy || (made_lazy == Made::Lazy && !kept_eager(import, within));
    match standing(within, main) {
        Loads::AtImport if lazy && import.used_while_loading.is_none() => Loads::Later,
        loads @ (Loads::AtImport | Loads::Later | Loads::ForTypes) => loads,
    }
}

/// Returns the hop word of a place that stands in `within`, from the
/// outside in, where nothing makes it lazy: for types only under an
/// `if TYPE_CHECKING:`, at any depth; else later, with a function's or a
/// method's body among its bodies, or in a main guard's body, as `main`
/// says; else at import (2.6).
pub(super) fn standing(within: &[&Within], main: MainGuard) -> Loads {
    if guards(within).any(|guard| guard == Guard::TypeChecking) {
        return Loads::ForTypes;
    }
    let in_function =
        bodies(within).any(|body| matches!(body, Body::Function { .. } | Body::Method { .. }));
    if in_function || main == MainGuard::Within {
        Loads::Later
    } else {
        Loads::AtImport
    }
}

/// Whether something outside an import's statement makes it lazy: the
/// lazy mode of a run, or its module's list of lazy modules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Made {
    /// Nothing does: the import is lazy only where it is written so.
    AsWritten,
    /// The mode or the list makes it lazy.
    Lazy,
}

/// Whether an import's statement stands in a main guard's body, the body of
/// a top-level `if __name__ == "__main__":`, at any depth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MainGuard {
    /// It does: it runs only where its file runs as the program.
    Within,
    /// It does not.
    Outside,
}
