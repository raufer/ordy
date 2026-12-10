// SPDX-License-Identifier: MIT OR Apache-2.0
//! An exhaustive `layers` contract's options, refused as import-linter 2.15 refuses them: its fields first, then the want of a container (3.2 of `docs/spec/compat.md`).

use graph::{Graph, Head};
use ordy_compat::{Given, Verdict, check_modules, options};

use super::cases::{Listed, built};

/// Returns the verdict of the one contract of the INI file `ini`, checked on a graph of `shop`, `shop.web` and `shop.db`.
#[expect(
    clippy::unwrap_used,
    reason = "a file that the test writes and that does not read fails the test, as an assertion does"
)]
fn verdict(ini: &str) -> Verdict {
    let modules = Listed {
        modules: vec![
            "shop".to_owned(),
            "shop.web".to_owned(),
            "shop.db".to_owned(),
        ],
        ..Listed::default()
    };
    let snapshot = built(&modules);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let read = options(&Given::Ini(ini.to_owned())).unwrap().unwrap();
    let mut report = check_modules(&graph, &read).unwrap();
    report.contracts.remove(0).verdict
}

/// An exhaustive contract with no container is refused for its want of one only where each of its fields reads, as 2.15 validates a contract only then.
///
/// Scenario: a `layers` contract over `shop.web` and `shop.db`, with `exhaustive = True` and no `containers`; then the same with `unmatched_ignore_imports_alerting = loud`, which does not read.
///
/// Expected behavior:
/// - the first is not judged, its reason the want of a container alone;
/// - the second is not judged, its reason the field that does not read alone, with no word of the want of a container.
#[test]
fn an_exhaustive_contract_with_no_container_is_refused_for_it_only_where_each_field_reads() {
    let contract = "[importlinter]\nroot_package = shop\n\n[importlinter:contract:layered]\nname = Layered\ntype = layers\nlayers =\n    shop.web\n    shop.db\nexhaustive = True\n";

    let alone = verdict(contract);
    let loud = verdict(&format!(
        "{contract}unmatched_ignore_imports_alerting = loud\n"
    ));

    assert_eq!(
        alone,
        Verdict::NotJudged(
            "its options are invalid: exhaustive: The exhaustive option is not supported for contracts without containers.".to_owned()
        )
    );
    assert_eq!(
        loud,
        Verdict::NotJudged(
            "its options are invalid: unmatched_ignore_imports_alerting: Invalid value 'loud': expected 'none', 'warn' or 'error'.".to_owned()
        )
    );
}
