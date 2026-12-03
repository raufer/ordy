// SPDX-License-Identifier: MIT OR Apache-2.0
//! The statements at a module's top level that change `__all__`,
//! `__lazy_modules__` or pytest's plugin list, `pytest_plugins`. Each expected change is what the statement does to a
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

/// A method that takes several arguments is read with every one of them, and a change that the text does not spell is read as setting the list in part.
///
/// Scenario: a file of nine statements on `__lazy_modules__`, one to a line: `.update(["a"], ["b"])`; `.update(["c"], more)`; `.update(["d"], *rest)`; `.difference_update({"e"}, {"f"})`; `.intersection_update({"g"})`; `.symmetric_difference_update({"h"})`; `.replace("i")`, a method that this reading does not know; `.sort()`, which leaves what a list holds; and `.append("j", "k")`, which gives `append` one argument too many.
///
/// Expected behavior:
/// - the two literal arguments of `update` are both read, whole;
/// - an argument that is a name, and one that is starred, leave the literals of the others, in part;
/// - `difference_update` removes the literals of both its arguments, whole;
/// - `intersection_update`, `symmetric_difference_update` and the method that is not known each set the list to no literal, in part: a change of unknown effect;
/// - `.sort()` on line 8 is not read;
/// - `append` with two arguments extends by no literal, in part.
#[test]
fn a_method_is_read_with_every_argument_and_an_unknown_change_sets_in_part() {
    let source = "__lazy_modules__.update([\"a\"], [\"b\"])\n__lazy_modules__.update([\"c\"], more)\n__lazy_modules__.update([\"d\"], *rest)\n__lazy_modules__.difference_update({\"e\"}, {\"f\"})\n__lazy_modules__.intersection_update({\"g\"})\n__lazy_modules__.symmetric_difference_update({\"h\"})\n__lazy_modules__.replace(\"i\")\n__lazy_modules__.sort()\n__lazy_modules__.append(\"j\", \"k\")\n";

    let facts = read(source);

    assert_eq!(
        facts.lazy_modules,
        [
            names(1, Change::Extends, &["a", "b"], Extent::Whole),
            names(2, Change::Extends, &["c"], Extent::Partial),
            names(3, Change::Extends, &["d"], Extent::Partial),
            names(4, Change::Removes, &["e", "f"], Extent::Whole),
            names(5, Change::Sets, &[], Extent::Partial),
            names(6, Change::Sets, &[], Extent::Partial),
            names(7, Change::Sets, &[], Extent::Partial),
            names(9, Change::Extends, &[], Extent::Partial),
        ]
    );
}

/// Whatever binds `__all__` at the top level otherwise than an assignment that is read sets it in part.
///
/// Scenario: a file sets `__all__` to a list on line 1 and then binds the name twelve other ways, one to a statement: `from io import (__all__, open)`; `import io as __all__`; `from io import a as __all__`; `for __all__ in z:`; `with z as __all__:`; `(__all__ := [])`; `def __all__():`; `class __all__:`; a `try` whose handler is `except E as __all__:`; a `match` whose pattern is `case [*__all__]:`; one whose pattern is `case {**__all__}:` and one `case 1 as __all__:`; and `type __all__ = int`.
///
/// Expected behavior:
/// - the first statement sets the list to its one literal, whole, at line 1;
/// - each of the thirteen others sets it to no literal, in part, at the line where its statement, its handler or its `case` starts: lines 2, 3, 4, 5, 7, 9, 10, 12, 16, 19, 22, 25 and 27;
/// - the `for`, the `with`, the `except` and the three `case` blocks hold nothing that changes the list again.
#[test]
fn whatever_binds_all_otherwise_than_a_read_assignment_sets_it_in_part() {
    let source = "__all__ = [\"a\"]\nfrom io import (__all__, open)\nimport io as __all__\nfrom io import a as __all__\nfor __all__ in z:\n    pass\nwith z as __all__:\n    pass\n(__all__ := [])\ndef __all__():\n    pass\nclass __all__:\n    pass\ntry:\n    pass\nexcept E as __all__:\n    pass\nmatch v:\n    case [*__all__]:\n        pass\nmatch v:\n    case {**__all__}:\n        pass\nmatch v:\n    case 1 as __all__:\n        pass\ntype __all__ = int\n";

    let facts = read(source);

    let lines: Vec<u32> = facts
        .all
        .iter()
        .map(|names| names.place.line.get())
        .collect();
    let unknown: Vec<bool> = facts
        .all
        .iter()
        .skip(1)
        .map(|names| {
            names.change == Change::Sets
                && names.names.is_empty()
                && names.extent == Extent::Partial
        })
        .collect();
    assert_eq!(
        facts.all.first(),
        Some(&names(1, Change::Sets, &["a"], Extent::Whole))
    );
    assert_eq!(lines, [1, 2, 3, 4, 5, 7, 9, 10, 12, 16, 19, 22, 25, 27]);
    assert_eq!(unknown, [true; 13]);
}

/// A name list bound in the test of an `elif`, or in the pattern or the guard of a `case`, is changed at the start of that clause.
///
/// Scenario: a file holds an `if` on line 1 whose first `elif`, on line 3, binds `__all__` by `:=` in its test, and whose second, on line 5, binds `__lazy_modules__` so; then a `match` on line 7 whose first `case`, on line 8, binds `__all__` by `:=` in its guard, and whose second, on line 10, binds `__lazy_modules__` as a capture of its pattern.
///
/// Expected behavior:
/// - `__all__` is set to no literal, in part, twice: at line 3 column 1, where the `elif` starts, and at line 8 column 5, where the `case` starts, each in no guard;
/// - `__lazy_modules__` is set so twice: at line 5 column 1, and at line 10 column 5.
#[test]
fn a_name_list_bound_in_an_elif_or_a_case_is_changed_at_the_clause_s_start() {
    let source = "if a:\n    pass\nelif (__all__ := [\"a\"]):\n    pass\nelif (__lazy_modules__ := {\"b\"}):\n    pass\nmatch v:\n    case [x] if (__all__ := []):\n        pass\n    case {\"k\": __lazy_modules__}:\n        pass\n";

    let facts = read(source);

    let unknown = |line, column| Names {
        place: at(line, column),
        guards: Vec::new(),
        change: Change::Sets,
        names: Vec::new(),
        extent: Extent::Partial,
    };
    assert_eq!(facts.all, [unknown(3, 1), unknown(8, 5)]);
    assert_eq!(facts.lazy_modules, [unknown(5, 1), unknown(10, 5)]);
}

/// A name list's value gives the literals that it writes, whole only where it is written out.
///
/// Scenario: the members are the two lists, `__all__` and `__lazy_modules__`. For each, a file assigns the list fourteen values, one to a line from line 1: a conditional expression, `["t"] if flag else []`; a list comprehension; a set comprehension; a call; a name; `other or ["t"]`; `["t"] * 2`; `["t"] + other`; `["t", *other]`; then a list, a tuple in parentheses, a tuple with none, and a set, each of `"t"` and `"u"`; and `["t"] + ("u",)`.
///
/// Expected behavior:
/// - the first seven set the list to no literal, in part;
/// - `["t"] + other` and `["t", *other]` set it to `t`, in part;
/// - the last five set it to `t` and `u`, whole;
/// - each statement is at column 1 of its line, in no guard, and the other list is not changed.
#[test]
fn a_name_list_s_value_gives_its_literals_whole_only_where_written_out() {
    let values = [
        "[\"t\"] if flag else []",
        "[n for n in names]",
        "{n for n in names}",
        "make()",
        "other",
        "other or [\"t\"]",
        "[\"t\"] * 2",
        "[\"t\"] + other",
        "[\"t\", *other]",
        "[\"t\", \"u\"]",
        "(\"t\", \"u\")",
        "\"t\", \"u\"",
        "{\"t\", \"u\"}",
        "[\"t\"] + (\"u\",)",
    ];
    let partial = |line| names(line, Change::Sets, &[], Extent::Partial);
    let seen = |line| names(line, Change::Sets, &["t"], Extent::Partial);
    let whole = |line| names(line, Change::Sets, &["t", "u"], Extent::Whole);
    let expected = [
        partial(1),
        partial(2),
        partial(3),
        partial(4),
        partial(5),
        partial(6),
        partial(7),
        seen(8),
        seen(9),
        whole(10),
        whole(11),
        whole(12),
        whole(13),
        whole(14),
    ];

    for list in ["__all__", "__lazy_modules__"] {
        let mut source = String::new();
        for value in values {
            for part in [list, " = ", value, "\n"] {
                source.push_str(part);
            }
        }
        let facts = read(&source);
        let (changed, other) = if list == "__all__" {
            (&facts.all, &facts.lazy_modules)
        } else {
            (&facts.lazy_modules, &facts.all)
        };
        assert_eq!(changed, &expected, "{list}");
        assert_eq!(other, &[], "{list}");
    }
}

/// Each statement that changes `pytest_plugins` is read as one of `__all__` is, and one string literal assigned alone gives the names that pytest reads in it, split at its commas.
///
/// Scenario: a file of nine statements on `pytest_plugins`, one to a line: `= "app.plugin"`, a string alone; `= ["a.b", "c.d"]`; `+= ["e"]`; `: str = "f.g"`, annotated; `= "h" "i"`, joined by the parser; `= name`; `= "k.one,k.two"`, two names in one string; `= "m, n,"`, with a space after a comma and a comma at the end; and `= ""`; then a function whose body assigns `pytest_plugins = "j"`; then `del pytest_plugins` under an `if`. pytest splits a string at each comma and trims nothing, and reads no name in an empty one.
///
/// Expected behavior:
/// - the plugin lists are exactly the ten statements at the top, in the order written: set to `app.plugin` whole; set to `a.b` and `c.d` whole; extended with `e`; set to `f.g` whole; set to `hi` whole; set to no name in part; set to `k.one` and `k.two` whole; set to `m`, ` n` and the empty name whole, as written between the commas; set to no name whole; and deleted, in the `if`;
/// - the assignment in the function's body is not read;
/// - no statement of `__all__` or of `__lazy_modules__` is read.
#[test]
fn each_statement_that_changes_pytest_plugins_is_read_a_lone_string_split_at_its_commas() {
    let source = "pytest_plugins = \"app.plugin\"\npytest_plugins = [\"a.b\", \"c.d\"]\npytest_plugins += [\"e\"]\npytest_plugins: str = \"f.g\"\npytest_plugins = \"h\" \"i\"\npytest_plugins = name\npytest_plugins = \"k.one,k.two\"\npytest_plugins = \"m, n,\"\npytest_plugins = \"\"\ndef f():\n    pytest_plugins = \"j\"\nif x:\n    del pytest_plugins\n";

    let facts = read(source);

    let mut deleted = names(13, Change::Deletes, &[], Extent::Whole);
    deleted.place = at(13, 5);
    deleted.guards = vec![Guard::If];
    assert_eq!(
        facts.pytest_plugins,
        [
            names(1, Change::Sets, &["app.plugin"], Extent::Whole),
            names(2, Change::Sets, &["a.b", "c.d"], Extent::Whole),
            names(3, Change::Extends, &["e"], Extent::Whole),
            names(4, Change::Sets, &["f.g"], Extent::Whole),
            names(5, Change::Sets, &["hi"], Extent::Whole),
            names(6, Change::Sets, &[], Extent::Partial),
            names(7, Change::Sets, &["k.one", "k.two"], Extent::Whole),
            names(8, Change::Sets, &["m", " n", ""], Extent::Whole),
            names(9, Change::Sets, &[], Extent::Whole),
            deleted,
        ]
    );
    assert_eq!((facts.all.len(), facts.lazy_modules.len()), (0, 0));
}
