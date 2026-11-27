// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the model's own rule for an import that it is given with no line: a convenience of the model's interface, of which no statement of `docs/spec/graph.md` speaks.

use crate::graph::Loads;

use super::super::reading::{bound, module, name, reading};
use super::{MAIN, PKG, SHOP, held, kept, named, parent};

/// By the model's own rule, an import that the model is given with no line gives its edges and lends them no line, and takes none from an import that has one.
///
/// Scenario: the model is given `import shop.prices` of `main.py` with no line, beside `import shop.cart`, which `main.py` holds on line 18.
///
/// Expected behavior:
/// - the edge by an import statement to `shop/prices.py` is read, and the reading keeps no line for it;
/// - the edge by an import statement to `shop/cart/__init__.py` keeps line 18;
/// - the edge by a parent package to `shop/__init__.py`, which both imports give, keeps line 18.
#[test]
fn an_import_that_the_model_is_given_with_no_line_lends_none_and_takes_none_away() {
    let mut imports = vec![(MAIN, module("shop.prices"))];
    imports.extend(held(MAIN, &[(18, module("shop.cart"))]));
    let at_import = Loads::AtImport;

    let read = reading(&SHOP, &imports);

    assert!(
        read.edges
            .contains(&named(MAIN, "shop/prices.py", at_import))
    );
    assert_eq!(
        read.lines,
        kept(&[
            (named(MAIN, "shop/cart/__init__.py", at_import), 18),
            (parent(MAIN, "shop/__init__.py", at_import), 18),
        ])
    );
}

/// By the model's own rule, an edge that an import with no line makes certain keeps no line, also where a statement with a line gives it as possible.
///
/// Scenario: `pkg/__init__.py` binds the name `tool`. The model is given `import pkg.tool` of `early.py` with no line, which gives the edge to `pkg/tool.py` as certain, beside `from pkg import tool`, which `early.py` holds on line 4 and which gives that edge as possible.
///
/// Expected behavior:
/// - the edge to `pkg/tool.py` is certain, and the reading keeps no line for it: line 4 is not taken;
/// - the edge by a parent package to `pkg/__init__.py`, which both imports give as certain, keeps line 4.
#[test]
fn an_edge_that_an_import_with_no_line_makes_certain_keeps_no_line_of_a_possible_giving() {
    let mut imports = vec![("early.py", module("pkg.tool"))];
    imports.extend(held("early.py", &[(4, name("pkg", "tool"))]));
    let at_import = Loads::AtImport;

    let read = bound(&PKG, &imports, &[("pkg/__init__.py", "tool")]);

    assert!(
        read.edges
            .contains(&named("early.py", "pkg/tool.py", at_import))
    );
    assert_eq!(
        read.lines,
        kept(&[(parent("early.py", "pkg/__init__.py", at_import), 4)])
    );
}
