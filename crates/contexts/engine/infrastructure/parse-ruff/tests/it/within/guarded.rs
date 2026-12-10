// SPDX-License-Identifier: MIT OR Apache-2.0
//! The main guards: the body of an `if` at the module's top level whose
//! test is, whole, `__name__ == "__main__"`, either way round, the text in
//! either quote. Each expected answer is read off the source by Python's
//! own rule: importing a module binds its `__name__` to the module's name,
//! never `"__main__"`, so that body runs only where the file runs as the
//! program; and the `elif` and `else` of that `if` run where it is
//! imported.

use facts::{Facts, Imported};

use crate::given::read;

/// Returns the module of each import of `facts`, with whether it stands in
/// a main guard's body, in the order written.
fn guarded(facts: &Facts) -> Vec<(&str, bool)> {
    facts
        .imports
        .iter()
        .map(|import| {
            let name = match &import.imported {
                Imported::Module { module, .. } => module.as_str(),
                Imported::Name { name, .. } => name.as_str(),
                Imported::Star { .. } => "",
            };
            (name, facts.in_main_guard(import.within))
        })
        .collect()
}

/// A statement in the body of a top-level `if` whose test is the main guard's stands in a main guard, at any depth and whichever way round the test is written; its `elif` and `else` do not.
///
/// Scenario: a file imports `a` under `if __name__ == "__main__":`, `b` in a function inside that body, and `c` under an `if TYPE_CHECKING:` inside it; then `d` in that `if`'s `elif`, and `e` in its `else`; then `f` under `if '__main__' == __name__:`, and `g` at the top level after it.
///
/// Expected behavior:
/// - `a`, `b`, `c` and `f` stand in a main guard;
/// - `d`, `e` and `g` do not;
/// - the facts keep two main guards, the two bodies, in the order of their indices.
#[test]
fn a_top_level_if_on_the_main_name_is_a_main_guard_and_its_other_branches_are_not() {
    let source = "from typing import TYPE_CHECKING\nif __name__ == \"__main__\":\n    import a\n    def run():\n        import b\n    if TYPE_CHECKING:\n        import c\nelif flag:\n    import d\nelse:\n    import e\nif '__main__' == __name__:\n    import f\nimport g\n";

    let facts = read(source);

    assert_eq!(
        guarded(&facts),
        [
            ("TYPE_CHECKING", false),
            ("a", true),
            ("b", true),
            ("c", true),
            ("d", false),
            ("e", false),
            ("f", true),
            ("g", false),
        ]
    );
    assert_eq!(facts.main_guards.len(), 2);
    assert!(facts.main_guards.is_sorted_by(|one, next| one < next));
}

/// No other test is read as the main guard's, and an `if` on it that does not stand at the module's top level is none.
///
/// Scenario: a file imports `a` under `if __name__ != "__main__":`, `b` under `if __name__ == "__main__" and flag:`, `c` under `if name == "__main__":`, `d` under `if __name__ == "main":`, `e` under `if __name__ == b"__main__":`, `f` under `if __name__ is "__main__":`, `g` under `if __name__ == "__main__" == x:`; then `h` under the main guard's test inside a `def`, `i` under it inside a class, `j` under it inside a top-level `try`, and `k` in an `elif __name__ == "__main__":` of a top-level `if`.
///
/// Expected behavior:
/// - none of `a` to `k` stands in a main guard, and the facts keep none.
#[test]
fn no_other_test_and_no_if_below_the_top_level_is_a_main_guard() {
    let source = "if __name__ != \"__main__\":\n    import a\nif __name__ == \"__main__\" and flag:\n    import b\nif name == \"__main__\":\n    import c\nif __name__ == \"main\":\n    import d\nif __name__ == b\"__main__\":\n    import e\nif __name__ is \"__main__\":\n    import f\nif __name__ == \"__main__\" == x:\n    import g\ndef run():\n    if __name__ == \"__main__\":\n        import h\nclass K:\n    if __name__ == \"__main__\":\n        import i\ntry:\n    if __name__ == \"__main__\":\n        import j\nexcept ImportError:\n    pass\nif flag:\n    pass\nelif __name__ == \"__main__\":\n    import k\n";

    let facts = read(source);

    let names = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"];
    assert_eq!(guarded(&facts), names.map(|name| (name, false)));
    assert_eq!(facts.main_guards, Vec::<u32>::new());
}
