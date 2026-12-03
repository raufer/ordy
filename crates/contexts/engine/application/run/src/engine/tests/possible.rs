// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cycles that only possible edges close, where one of them holds a cycle of the certain graph and more files besides.

use ports::{
    MemoryCaches, MemoryFolders, MemoryParser, MemoryProjects, MemoryTree, Reading, Revision,
    TreePath,
};

use super::{importing, said};
use crate::build::Threads;
use crate::engine::{Asked, Building, Engine, Outside};
use crate::profile::Cycle;

/// A component of the possible graph that holds a cycle of the certain graph and more files besides is a cycle that only possible edges close, beside the certain one that it holds.
///
/// Scenario: at `shop`, a package `billing` whose `invoice.py` imports `billing.ledger` and `billing.tax`, whose `ledger.py` imports `billing.invoice`, whose `__init__.py` binds the name `rates`, so that `tax.py`'s `from billing import rates` may take the name and never load `rates.py`, and whose `rates.py` imports `billing.invoice`. The project's file states nothing. The engine is asked the profile of `shop`.
///
/// Expected behavior:
/// - the one cycle holds `billing/invoice.py` and `billing/ledger.py`;
/// - the one cycle that only possible edges close holds those two and `billing/rates.py` and `billing/tax.py`: it is no cycle of the certain graph, though it holds one.
#[test]
fn a_possible_component_that_holds_a_certain_cycle_and_more_files_is_a_possible_cycle() {
    let [package, tax, _, _] = said();
    let files = [
        ("billing/__init__.py", "rates = 1\n", package),
        ("billing/tax.py", "from billing import rates\n", tax),
        (
            "billing/rates.py",
            "import billing.invoice\n",
            importing(&["billing.invoice"]),
        ),
        (
            "billing/invoice.py",
            "import billing.ledger, billing.tax\n",
            importing(&["billing.ledger", "billing.tax"]),
        ),
        (
            "billing/ledger.py",
            "import billing.invoice\n",
            importing(&["billing.invoice"]),
        ),
    ];
    let mut tree = MemoryTree::new(Revision::Working)
        .with_file(TreePath::new("pyproject.toml").unwrap(), "[project]\n")
        .unwrap();
    let mut parser = MemoryParser::new(importing(&[]));
    for (path, bytes, facts) in files {
        tree = tree.with_file(TreePath::new(path).unwrap(), bytes).unwrap();
        parser = parser.with(bytes.as_bytes(), facts);
    }
    let outside = Outside {
        trees: MemoryFolders::new().with("shop", tree),
        parser,
        projects: MemoryProjects::new().with(b"[project]\n", Reading::Nothing),
        threads: Threads::ONE,
        caches: MemoryCaches::new(),
    };

    let profile = Building::new(outside).profile(&Asked::at("shop")).unwrap();

    let certain: Vec<&[String]> = profile.cycles().iter().map(Cycle::files).collect();
    assert_eq!(certain, [["billing/invoice.py", "billing/ledger.py"]]);
    let possible: Vec<&[String]> = profile.possible().iter().map(Cycle::files).collect();
    assert_eq!(
        possible,
        [[
            "billing/invoice.py",
            "billing/ledger.py",
            "billing/rates.py",
            "billing/tax.py"
        ]]
    );
}
