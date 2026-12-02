// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a `from` statement of a package's own file that finds the name made by its line, each against 2.24 of `docs/spec/graph.md`.

use std::num::NonZeroU32;

use crate::graph::{Certainty, Loads};
use crate::written::{Bound, Codebase, Found, Import, Imported, Origin, read};

use super::super::owned;
use super::super::reading::{module, name, relative};

/// The file of the package `pkg`.
const INIT: &str = "pkg/__init__.py";

/// The file of the module `pkg.core`.
const CORE: &str = "pkg/core.py";

/// Returns how sure the edge from `from` to `pkg/core.py` is, where
/// `user.py` holds `from pkg import core` and `pkg/__init__.py` holds the
/// imports `own`, each on its line, and binds each name of `made` on the
/// line given with it; `other.py`, which binds `core`, stands beside
/// them.
pub(super) fn to_core(from: &str, own: &[Import], made: &[(&str, u32)]) -> Certainty {
    let line = |line: u32| NonZeroU32::new(line).unwrap();
    let asks = ("user.py".to_owned(), name("pkg", "core").binding("core"));
    let own = own.iter().map(|import| (INIT.to_owned(), import.clone()));
    let made = made.iter();
    let made = made.map(|&(name, at)| Bound::on_line(INIT, name, line(at)));
    let codebase = Codebase {
        files: owned(&["other.py", INIT, CORE, "user.py"]),
        found: Found::Given(owned(&["."])),
        imports: own.chain([asks]).collect(),
        binds: made
            .chain([Bound::on_line("other.py", "core", line(1))])
            .collect(),
    };
    let edges = read(&codebase).edges;
    let to_core = |edge: &&crate::graph::Edge| edge.from == from && edge.to == CORE;
    edges.iter().find(to_core).unwrap().certainty
}

/// Returns how sure the edges to `pkg/core.py` are, of `user.py` and of
/// `pkg/__init__.py`, in that order, read as `to_core` reads them.
fn of_both(own: &[Import], made: &[(&str, u32)]) -> (Certainty, Certainty) {
    (to_core("user.py", own, made), to_core(INIT, own, made))
}

/// One file `pkg/__init__.py`: its imports, and each name that it binds
/// with the line on which it binds it.
type Member = (Vec<Import>, &'static [(&'static str, u32)]);

/// Returns `from other import *`, standing at import on the first line.
fn star() -> Import {
    Import {
        imported: Imported::Star {
            origin: Origin::Absolute {
                module: "other".to_owned(),
            },
        },
        loads: Loads::AtImport,
        statement: None,
        line: NonZeroU32::MIN,
        binds: None,
    }
}

/// A `from` statement of the package's own file that names the module loads it only where the file has not made the name by that statement's line.
///
/// Scenario: `user.py` holds `from pkg import core`, beside `pkg/core.py` and `other.py`, which binds `core`. The members are 13 files `pkg/__init__.py` of two lines. In eight the name is made first: `core = 1`, then `from . import core`; `from other import core`, then `from . import core`; `core = 1`, then `from pkg import core`; a function `__getattr__`, then `from . import core`; `from other import *`, then `from . import core`; `core = 1; from . import core` on one line; `lazy from other import core`, then `from . import core`; and `core = 1`, then `from . import core as z`. In five the module is loaded first, or whatever is bound: `from . import core`, then `core = 1`; `from . import core`, then `from other import core`; `from . import core`, then a function `__getattr__`; `from . import core`, then `from other import *`; and `core = 1`, then `import pkg.core`. `CPython` 3.15, asked with `user.py` on the one order, holds `pkg/core.py` among its modules after none of the first eight, where `__getattr__` answers for every name, and after each of the five.
///
/// Expected behavior:
/// - with each of the first eight, the edge from `user.py` to `pkg/core.py` is possible, and so is the edge from `pkg/__init__.py` to it: the statement of the package's file finds the name on the module and loads nothing;
/// - with each of the five, both edges are certain.
#[test]
fn a_from_statement_of_the_package_s_file_loads_the_module_only_where_the_name_is_not_made_first() {
    let second = NonZeroU32::MIN.saturating_add(1);
    let own = || relative(1, "", "core").binding("core");
    let elsewhere = || name("other", "core").binding("core");
    let lazy = Import::name("other", "core", Loads::Later).binding("core");
    let renamed = relative(1, "", "core").binding("z");
    let absolute = name("pkg", "core").binding("core");
    let whole = module("pkg.core").binding("pkg");
    let made_first: [Member; 8] = [
        (vec![own().on_line(second)], &[("core", 1)]),
        (vec![elsewhere(), own().on_line(second)], &[]),
        (vec![absolute.on_line(second)], &[("core", 1)]),
        (vec![own().on_line(second)], &[("__getattr__", 1)]),
        (vec![star(), own().on_line(second)], &[]),
        (vec![own()], &[("core", 1)]),
        (vec![lazy, own().on_line(second)], &[]),
        (vec![renamed.on_line(second)], &[("core", 1)]),
    ];
    let loaded_first: [Member; 5] = [
        (vec![own()], &[("core", 2)]),
        (vec![own(), elsewhere().on_line(second)], &[]),
        (vec![own()], &[("__getattr__", 2)]),
        (vec![own(), star().on_line(second)], &[]),
        (vec![whole.on_line(second)], &[("core", 1)]),
    ];

    for (member, (imports, made)) in made_first.iter().enumerate() {
        let possible = (Certainty::Possible, Certainty::Possible);
        assert_eq!(
            of_both(imports, made),
            possible,
            "made first, member {member}"
        );
    }
    for (member, (imports, made)) in loaded_first.iter().enumerate() {
        let certain = (Certainty::Certain, Certainty::Certain);
        assert_eq!(
            of_both(imports, made),
            certain,
            "loaded first, member {member}"
        );
    }
}
