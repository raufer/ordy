// SPDX-License-Identifier: MIT OR Apache-2.0
//! A missing import whose file would stand at a path that the repository's own ignore rules ignore: a possible breach of the default rule, with the path and the rule that ignores it, which fails no check (2.63 of `docs/spec/graph.md`, 11.3 of `docs/spec/rules.md`, 4.1 of `docs/spec/check.md`).

use std::num::NonZeroU32;

use ports::{MemoryProjects, MemoryTree, Revision, TreePath};

use super::{engine_of, history, judged, tree};
use crate::check::{IgnoredPath, Verdict};
use crate::question::Sure;

/// A package whose `__init__.py` imports `shop.helpers.versions`, a module
/// that the build writes, which no file holds and `shop/helpers/.gitignore`
/// ignores.
const HEAD: [(&str, &str); 3] = [
    (
        "shop/__init__.py",
        "from shop.helpers.versions import version\n",
    ),
    ("shop/helpers/__init__.py", ""),
    ("shop/helpers/.gitignore", "/versions.py\n"),
];

/// Returns the working tree of [`HEAD`], whose rules say nothing.
fn working() -> MemoryTree {
    tree(Revision::Working, &HEAD)
}

/// Returns the working tree of [`HEAD`], whose rules ignore the module's
/// path by line 1 of `shop/helpers/.gitignore`.
fn ignoring() -> MemoryTree {
    let path = TreePath::new("shop/helpers/versions.py").unwrap();
    working().ignoring(path, "shop/helpers/.gitignore", NonZeroU32::MIN)
}

/// A missing import whose file would stand at an ignored path is a possible new breach, with the path, the rule that ignores it and its own fix.
///
/// Scenario: the base, `c1`, holds `README.md` alone; the head, the working tree, holds `HEAD`, and its rules ignore `shop/helpers/versions.py` by line 1 of `shop/helpers/.gitignore`. The check is asked.
///
/// Expected behavior:
/// - the missing rule's one new breach is `shop/__init__.py`'s missing import, possible, its one hop possible;
/// - it names `shop/helpers/versions.py`, `shop/helpers/.gitignore` and line 1, and says to commit the file or import a module that exists;
/// - the rule is possibly broken, with one possible new breach and no certain one.
#[test]
fn a_missing_import_at_an_ignored_path_is_a_possible_breach_that_names_the_rule() {
    let engine = engine_of(
        ignoring(),
        history(&[("README.md", "# shop\n")], &HEAD),
        MemoryProjects::new(),
    );

    let judged = judged(&engine).unwrap();

    let [missing] = &judged.new[..] else {
        panic!("one new breach: {:?}", judged.new);
    };
    assert_eq!(missing.code, "ordy/no-missing-import");
    assert_eq!(
        (missing.sure, missing.chain[0].sure),
        (Sure::Possible, Sure::Possible)
    );
    assert_eq!(missing.chain[0].file, "shop/__init__.py");
    assert_eq!(
        missing.ignored,
        Some(IgnoredPath {
            path: "shop/helpers/versions.py".to_owned(),
            file: "shop/helpers/.gitignore".to_owned(),
            line: 1,
        })
    );
    assert_eq!(missing.fix, rules::AT_AN_IGNORED_PATH);
    let rule = &judged.rules[1];
    assert_eq!(
        (rule.verdict, rule.new.certain, rule.new.possible),
        (Some(Verdict::PossiblyBroken), 0, 1)
    );
}

/// The same missing import, at a path that no rule ignores, is a certain breach with the rule's own fix.
///
/// Scenario: as above, the head's rules ignoring nothing.
///
/// Expected behavior:
/// - the missing rule's one new breach is certain, names no ignored path and carries the rule's fix;
/// - the rule is broken.
#[test]
fn the_same_missing_import_at_a_path_that_no_rule_ignores_is_certain() {
    let engine = engine_of(
        working(),
        history(&[("README.md", "# shop\n")], &HEAD),
        MemoryProjects::new(),
    );

    let judged = judged(&engine).unwrap();

    let [missing] = &judged.new[..] else {
        panic!("one new breach: {:?}", judged.new);
    };
    assert_eq!(
        (missing.sure, missing.ignored.clone()),
        (Sure::Certain, None)
    );
    assert_eq!(missing.fix, rules::defaults()[1].fix);
    assert_eq!(judged.rules[1].verdict, Some(Verdict::Broken));
}
