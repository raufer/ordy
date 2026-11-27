// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the line that an edge keeps at each hop word and from each form of statement, each against 2.31 and 2.32 of `docs/spec/graph.md`.

use crate::graph::Loads;
use crate::written::{Import, Imported, Origin};

use super::super::reading::{reading, relative};
use super::{MAIN, SHOP, external, held, kept, named, parent, shop};

/// Returns the import `from module import *`, whose statement stands where `loads` says.
fn star(module: &str, loads: Loads) -> Import {
    Import {
        imported: Imported::Star {
            origin: Origin::Absolute {
                module: module.to_owned(),
            },
        },
        loads,
        statement: None,
        line: None,
    }
}

/// A statement that stands for types only, and a star import, each give their edges the line of the statement.
///
/// Scenario: `main.py` holds `from shop.cart import *` on line 4 and, in the body of an `if TYPE_CHECKING:`, `import shop.prices` on line 11.
///
/// Expected behavior:
/// - at import, the star's edge by an import statement to `shop/cart/__init__.py` and its edge by a parent package to `shop/__init__.py` each keep line 4;
/// - for types only, the edge by an import statement to `shop/prices.py` and the edge by a parent package to `shop/__init__.py` each keep line 11;
/// - the reading holds four edges, and each keeps a line.
#[test]
fn a_statement_for_types_only_and_a_star_import_each_give_their_edges_their_line() {
    let (at_import, for_types) = (Loads::AtImport, Loads::ForTypes);

    let read = shop(&[
        (4, star("shop.cart", at_import)),
        (11, Import::module("shop.prices", for_types)),
    ]);

    assert_eq!(
        read.lines,
        kept(&[
            (named(MAIN, "shop/cart/__init__.py", at_import), 4),
            (parent(MAIN, "shop/__init__.py", at_import), 4),
            (named(MAIN, "shop/prices.py", for_types), 11),
            (parent(MAIN, "shop/__init__.py", for_types), 11),
        ])
    );
    assert_eq!((read.edges.len(), read.lines.len()), (4, 4));
}

/// An edge into an external package that a `from` statement or a star import gives keeps the line of that statement.
///
/// Scenario: `main.py` holds `from yaml.loader import SafeLoader` on line 6 and, in the body of an `if TYPE_CHECKING:`, `from attr import *` on line 10 and `from attr.validators import instance_of` on line 17; the shop holds neither `yaml` nor `attr`.
///
/// Expected behavior:
/// - the edge into `yaml` at import, which the `from` statement alone gives, keeps line 6;
/// - the edge into `attr` for types only keeps line 10, the star's, the lesser of 10 and 17;
/// - the reading holds two edges into external packages.
#[test]
fn an_external_edge_that_a_from_statement_or_a_star_gives_keeps_that_statement_s_line() {
    let for_types = Loads::ForTypes;

    let read = shop(&[
        (
            17,
            Import::name("attr.validators", "instance_of", for_types),
        ),
        (
            6,
            Import::name("yaml.loader", "SafeLoader", Loads::AtImport),
        ),
        (10, star("attr", for_types)),
    ]);

    assert_eq!(
        read.external_lines,
        kept(&[
            (external("attr", for_types), 10),
            (external("yaml", Loads::AtImport), 6),
        ])
    );
    assert_eq!(read.external.len(), 2);
}

/// A statement with a level gives its edges the line of the statement, as one named from the top does.
///
/// Scenario: `shop/cart/totals.py`, whose package is `shop.cart`, holds `from .. import prices` on line 8 and `from . import discounts` on line 3, where the shop holds no `shop.cart.discounts`, so that the second names the package's own file.
///
/// Expected behavior:
/// - the edge by an import statement to `shop/prices.py` keeps line 8;
/// - the edge by an import statement to `shop/cart/__init__.py` keeps line 3;
/// - the edge by a parent package to `shop/__init__.py`, which both statements give, keeps line 3;
/// - the reading holds those three edges alone.
#[test]
fn a_statement_with_a_level_gives_its_edges_the_line_of_the_statement() {
    let totals = "shop/cart/totals.py";
    let imports = held(
        totals,
        &[
            (8, relative(2, "", "prices")),
            (3, relative(1, "", "discounts")),
        ],
    );
    let at_import = Loads::AtImport;

    let read = reading(&SHOP, &imports);

    assert_eq!(
        read.lines,
        kept(&[
            (named(totals, "shop/prices.py", at_import), 8),
            (named(totals, "shop/cart/__init__.py", at_import), 3),
            (parent(totals, "shop/__init__.py", at_import), 3),
        ])
    );
    assert_eq!(read.edges.len(), 3);
}
