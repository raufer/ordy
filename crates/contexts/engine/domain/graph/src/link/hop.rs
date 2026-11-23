// SPDX-License-Identifier: MIT OR Apache-2.0
//! The hop word of where an import's statement stands, read from its facts (2.6 of `docs/spec/graph.md`).

use facts::{Body, Clause, Guard, Import, Imported};

use crate::edge::Loads;

/// Returns whether Python keeps `import` eager where the lazy mode of a
/// run, or its module's list of lazy modules, would make it lazy: in the
/// `try` or an `except` clause of a `try` statement, at any depth; in the
/// `else` clause of one that has a `finally` clause; a star import; and
/// in a class body.
fn kept_eager(import: &Import) -> bool {
    let eager = |guard| {
        matches!(
            guard,
            Guard::Try(Clause::Try { .. } | Clause::Except { .. } | Clause::Else { finally: true })
        )
    };
    matches!(import.imported, Imported::Star { .. })
        || import.guards().any(eager)
        || import
            .bodies()
            .any(|body| matches!(body, Body::Class { .. }))
}

/// Returns the hop word of `import`, in the order of 2.6: for types only
/// under an `if TYPE_CHECKING:`, at any depth; else later, with a
/// function's or a method's body among its bodies; else at import. An
/// import that stands at import by that order and is lazy loads later,
/// unless its bound name is used while its module loads: one written
/// `lazy`; and, where `made_lazy` says that the run's lazy mode or the
/// module's list of lazy modules makes it so, one that Python does not
/// keep eager.
pub(super) fn hop_word(import: &Import, made_lazy: Made) -> Loads {
    if import.guards().any(|guard| guard == Guard::TypeChecking) {
        return Loads::ForTypes;
    }
    let in_function = import
        .bodies()
        .any(|body| matches!(body, Body::Function { .. } | Body::Method { .. }));
    let lazy = import.lazy || (made_lazy == Made::Lazy && !kept_eager(import));
    if in_function || (lazy && import.used_while_loading.is_none()) {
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
