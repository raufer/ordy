// SPDX-License-Identifier: MIT OR Apache-2.0
//! The statements at a module's top level that change `__all__` or
//! `__lazy_modules__`. Each expected change is what the statement does to a
//! list or a set in Python: an assignment sets it, `+=`, `|=`, `extend`,
//! `update`, `append`, `add` and `insert` add to it, `-=`, `remove`,
//! `discard`, `difference_update` and `pop` take from it, `clear` empties
//! it and `del` unbinds it.

use facts::{Change, Clause, Extent, Guard, Names};

use crate::given::{at, read};

/// Returns a statement at `line`, column 1, in no guard, that makes
/// `change` with `names`, the whole of what it gives or a part.
fn names(line: u32, change: Change, names: &[&str], extent: Extent) -> Names {
    Names {
        place: at(line, 1),
        guards: Vec::new(),
        change,
        names: names.iter().map(|name| (*name).to_owned()).collect(),
        extent,
    }
}

/// Each statement that changes `__all__` is read with its change, its string literals and whether they are the whole of it.
///
/// Scenario: a file of twenty-three statements on `__all__`, one to a line from line 1: `= ["a", "b"]`; `+= ["c"]`; `+= other.__all__`; `= ["d", *rest]`; `= ("e",) + tuple(more)`; `.extend(["f", "g"])`; `.append("h")`; `.insert(0, "i")`; `.remove("j")`; `.pop()`; `.clear()`; `: list[str] = ["k"]`; `del __all__`; `*= 2`; `__all__, x = y`; `__all__[0] = "t"`; `del __all__[0]`; `.append(name)`; `.sort()`; `__all__: list[str]`; `= sorted(["u"])`; `= ["v"] + ["w"]`; and `= "x" "y",`.
///
/// Expected behavior:
/// - the file's statements of `__all__` are exactly the twenty-one below, in the order written, each at column 1 of its line and in no guard;
/// - a statement whose every name is a string literal is whole, and one that also gives a name, a call or a starred value is partial, with the literals that it writes;
/// - a `pop`, an operator other than `+=`, `|=` and `-=`, an unpacking and an item assigned or deleted give no literal, in part;
/// - `.sort()` on line 19 and the annotation with no value on line 20 change no list, and are not read;
/// - no statement of `__lazy_modules__` is read.
#[test]
fn each_statement_that_changes_all_is_read_with_its_change_and_its_literals() {
    let source = "__all__ = [\"a\", \"b\"]\n__all__ += [\"c\"]\n__all__ += other.__all__\n__all__ = [\"d\", *rest]\n__all__ = (\"e\",) + tuple(more)\n__all__.extend([\"f\", \"g\"])\n__all__.append(\"h\")\n__all__.insert(0, \"i\")\n__all__.remove(\"j\")\n__all__.pop()\n__all__.clear()\n__all__: list[str] = [\"k\"]\ndel __all__\n__all__ *= 2\n__all__, x = y\n__all__[0] = \"t\"\ndel __all__[0]\n__all__.append(name)\n__all__.sort()\n__all__: list[str]\n__all__ = sorted([\"u\"])\n__all__ = [\"v\"] + [\"w\"]\n__all__ = \"x\" \"y\",\n";

    let facts = read(source);

    assert_eq!(
        facts.all,
        [
            names(1, Change::Sets, &["a", "b"], Extent::Whole),
            names(2, Change::Extends, &["c"], Extent::Whole),
            names(3, Change::Extends, &[], Extent::Partial),
            names(4, Change::Sets, &["d"], Extent::Partial),
            names(5, Change::Sets, &["e"], Extent::Partial),
            names(6, Change::Extends, &["f", "g"], Extent::Whole),
            names(7, Change::Extends, &["h"], Extent::Whole),
            names(8, Change::Extends, &["i"], Extent::Whole),
            names(9, Change::Removes, &["j"], Extent::Whole),
            names(10, Change::Removes, &[], Extent::Partial),
            names(11, Change::Sets, &[], Extent::Whole),
            names(12, Change::Sets, &["k"], Extent::Whole),
            names(13, Change::Deletes, &[], Extent::Whole),
            names(14, Change::Sets, &[], Extent::Partial),
            names(15, Change::Sets, &[], Extent::Partial),
            names(16, Change::Sets, &[], Extent::Partial),
            names(17, Change::Sets, &[], Extent::Partial),
            names(18, Change::Extends, &[], Extent::Partial),
            names(21, Change::Sets, &[], Extent::Partial),
            names(22, Change::Sets, &["v", "w"], Extent::Whole),
            names(23, Change::Sets, &["xy"], Extent::Whole),
        ]
    );
    assert_eq!(facts.lazy_modules, []);
}

/// Each statement that changes `__lazy_modules__` is read as one of `__all__` is, a set's own ways among them.
///
/// Scenario: a file of seven statements on `__lazy_modules__`, one to a line: `= {"l", "m"}`; `|= {"n"}`; `-= {"o"}`; `.add("p")`; `.update(["q"])`; `.discard("r")`; and `.difference_update({"s"})`.
///
/// Expected behavior:
/// - the statements of `__lazy_modules__` are exactly the seven below: set, extended, removed from, extended twice, and removed from twice, each with its one or two literals, whole;
/// - no statement of `__all__` is read.
#[test]
fn each_statement_that_changes_lazy_modules_is_read_a_set_s_ways_among_them() {
    let source = "__lazy_modules__ = {\"l\", \"m\"}\n__lazy_modules__ |= {\"n\"}\n__lazy_modules__ -= {\"o\"}\n__lazy_modules__.add(\"p\")\n__lazy_modules__.update([\"q\"])\n__lazy_modules__.discard(\"r\")\n__lazy_modules__.difference_update({\"s\"})\n";

    let facts = read(source);

    assert_eq!(
        facts.lazy_modules,
        [
            names(1, Change::Sets, &["l", "m"], Extent::Whole),
            names(2, Change::Extends, &["n"], Extent::Whole),
            names(3, Change::Removes, &["o"], Extent::Whole),
            names(4, Change::Extends, &["p"], Extent::Whole),
            names(5, Change::Extends, &["q"], Extent::Whole),
            names(6, Change::Removes, &["r"], Extent::Whole),
            names(7, Change::Removes, &["s"], Extent::Whole),
        ]
    );
    assert_eq!(facts.all, []);
}

/// A statement of a name list is read at the top level alone, with the guards that it stands in.
///
/// Scenario: a file sets `__all__` under an `if`, on line 2; extends it in the `try` clause of a statement with a `finally`, on line 4; sets it in a function, on line 8, and in a class body, on line 10; and appends a name to it under a `for`, on line 12.
///
/// Expected behavior:
/// - three statements are read: the one under the `if`, with that guard; the one in the `try` clause, with that clause of a statement with a `finally`; and the one under the `for`, with that guard and no literal, in part; each at column 5;
/// - the statements in the function and in the class body are not read: a name set there is no name of the module.
#[test]
fn a_statement_of_a_name_list_is_read_at_the_top_level_alone_with_its_guards() {
    let source = "if x:\n    __all__ = [\"a\"]\ntry:\n    __all__ += [\"b\"]\nfinally:\n    pass\ndef f():\n    __all__ = [\"c\"]\nclass C:\n    __all__ = [\"d\"]\nfor n in ns:\n    __all__.append(n)\n";

    let facts = read(source);

    let guarded = |line, guard, change, names: &[&str], extent| Names {
        place: at(line, 5),
        guards: vec![guard],
        change,
        names: names.iter().map(|name| (*name).to_owned()).collect(),
        extent,
    };
    assert_eq!(
        facts.all,
        [
            guarded(2, Guard::If, Change::Sets, &["a"], Extent::Whole),
            guarded(
                4,
                Guard::Try(Clause::Try { finally: true }),
                Change::Extends,
                &["b"],
                Extent::Whole
            ),
            guarded(12, Guard::For, Change::Extends, &[], Extent::Partial),
        ]
    );
}
