// SPDX-License-Identifier: MIT OR Apache-2.0
//! A name is the join of its plain assignments in the scope that Python
//! looks it up in, and any string where that scope binds it otherwise.

use super::{known, open, stated, values};
use crate::given::{at, class, function, method, read};

/// A name is the join of every plain assignment of it in the scope that Python looks it up in.
///
/// Scenario: a module assigns `A = "a.one"`, and `A = "a.two"` under an `if`, and writes `f"{A}.x"`; a function `f` assigns its own `A = "f.local"` and returns `f"{A}.y"`; a function `g` returns `f"{A}.z"`; a class `C` assigns `A = "c.attr"` and `B = f"{A}.w"`, and its method `m` returns `f"{A}.v"`.
///
/// Expected behavior:
/// - at the top, `A` is both of the module's: `a.one.x` and `a.two.x`;
/// - in `f`, `A` is its own: `f.local.y`; in `g`, which binds none, the module's;
/// - in the class's body, `A` is the body's, or the module's where it is read before the body binds it: `a.one.w`, `a.two.w` and `c.attr.w`;
/// - in the method, the class's body is passed over: the module's two;
/// - each is at its line and column, in the body that it stands in.
#[test]
fn a_name_is_the_join_of_its_plain_assignments_in_the_scope_that_python_looks_it_up_in() {
    let source = "A = \"a.one\"\nif flag:\n    A = \"a.two\"\nf\"{A}.x\"\ndef f():\n    A = \"f.local\"\n    return f\"{A}.y\"\ndef g():\n    return f\"{A}.z\"\nclass C:\n    A = \"c.attr\"\n    B = f\"{A}.w\"\n    def m(self):\n        return f\"{A}.v\"\n";

    let found = stated(&read(source));

    assert_eq!(
        found,
        [
            (None, known(&["a.one.x", "a.two.x"]), at(4, 1), vec![]),
            (None, known(&["f.local.y"]), at(7, 12), vec![function("f")]),
            (
                None,
                known(&["a.one.z", "a.two.z"]),
                at(9, 12),
                vec![function("g")]
            ),
            (
                None,
                known(&["a.one.w", "a.two.w", "c.attr.w"]),
                at(12, 9),
                vec![class("C")]
            ),
            (
                None,
                known(&["a.one.v", "a.two.v"]),
                at(14, 16),
                vec![class("C"), method("m")]
            ),
        ]
    );
}

/// A name that its scope binds in any way but a plain assignment is any string.
///
/// Scenario: a function binds `p` and `q` as parameters, `i` by `for`, `w` by `with`, `k` by an assignment and then `+=`, `n` by `:=`, `e` by `except`, and `x` and `y` by unpacking, and writes an f-string of each followed by a suffix; the module assigns `G`, which a function declares `global` and assigns; a function assigns `N`, which an inner function declares `nonlocal` and assigns; a comprehension and a `lambda` read their own names; and the module assigns `id`, a builtin's name, and reads it.
///
/// Expected behavior:
/// - no folded string is kept: each is any string followed by its suffix.
#[test]
fn a_name_bound_in_any_other_way_is_any_string() {
    let source = "def h(p, q=\"d.e\"):\n    for i in items:\n        pass\n    with ctx as w:\n        pass\n    k = \"k.k\"\n    k += \"x\"\n    (n := \"n.n\")\n    try:\n        pass\n    except E as e:\n        pass\n    x, y = \"x.x\", \"y.y\"\n    return (f\"{p}.a\", f\"{q}.b\", f\"{i}.c\", f\"{w}.d\", f\"{k}.e\", f\"{n}.f\", f\"{e}.g\", f\"{x}.h\")\nG = \"g.g\"\ndef set_g():\n    global G\n    G = \"other.o\"\nf\"{G}.i\"\ndef outer():\n    N = \"n.n\"\n    def inner():\n        nonlocal N\n        N = \"m.m\"\n    return f\"{N}.j\"\n[f\"{v}.k\" for v in vs]\nlambda L: f\"{L}.l\"\nid = \"id.x\"\nf\"{id}.m\"\n";

    let found = values(source);

    assert_eq!(found, []);
}

/// A cycle of names is cut where a name is met again while its own value is folded, and a chain of names is followed 64 steps deep and no further.
///
/// Scenario: a module assigns `A = "p." + B` and `B = A + "x"`, and writes `f"{A}"`; a second module assigns `N0 = "deep.x"` and each `N<k> = N<k-1>` up to `N70`, and writes `f"{N70}.b"`; a third does the same up to `N50`, and writes `f"{N50}.a"`.
///
/// Expected behavior:
/// - in the first, `"p." + B`, read first, folds `B`, inside which `B` is met again while `A` is folded: `A` there is `p.` followed by any string, `B` that followed by `x`, and `"p." + B` the prefix `p.p.` and the suffix `x`;
/// - `A + "x"` reads `A` as it was folded then, with the prefix `p.` and the suffix `x`, and `f"{A}"` `A` itself, of the prefix `p.`: each value admits every string that Python's could be, Python's being none, as `B` is read before it is bound;
/// - in the second, the chain is past the bound, and its value is any string followed by `.b`, which is not kept;
/// - in the third, the chain is within it: `deep.x.a`.
#[test]
fn a_cycle_of_names_is_cut_and_a_chain_is_followed_to_its_bound() {
    let chain = |deepest: usize, tail: &str| {
        let links: Vec<String> = (1..=deepest)
            .map(|index| format!("N{index} = N{}\n", index - 1))
            .collect();
        format!(
            "N0 = \"deep.x\"\n{}f\"{{N{deepest}}}.{tail}\"\n",
            links.concat()
        )
    };

    let cycle = values("A = \"p.\" + B\nB = A + \"x\"\nf\"{A}\"\n");
    let past = values(&chain(70, "b"));
    let within = values(&chain(50, "a"));

    assert_eq!(
        cycle,
        [
            (None, open("p.p.", "x")),
            (None, open("p.", "x")),
            (None, open("p.", "")),
        ]
    );
    assert_eq!(past, []);
    assert_eq!(within, [(None, known(&["deep.x.a"]))]);
}

/// A file that may bind its module's names where the text does not say reads each of them as any string, and a function's names as before.
///
/// Scenario: each of five modules assigns `A = "a.b"`, writes `f"{A}.c"`, and defines `f`, which assigns `L = "l.m"` and returns `f"{L}.n"`; the second writes `globals()["A"] = x`, the third `from star import *`, the fourth `exec(code)`, and the fifth `exec(code, {})`, which gives the code a namespace of its own.
///
/// Expected behavior:
/// - in the first and the fifth, `A` is `a.b`: `a.b.c`, and `l.m.n` in `f`;
/// - in the other three, `A` is any string, and `f`'s `l.m.n` alone is kept.
#[test]
fn a_file_that_may_bind_its_names_unseen_reads_them_as_any_string() {
    let base = "A = \"a.b\"\nf\"{A}.c\"\ndef f():\n    L = \"l.m\"\n    return f\"{L}.n\"\n";
    let with = |line: &str| values(&format!("{line}\n{base}"));

    let plain = with("");
    let written = with("globals()[\"A\"] = x");
    let starred = with("from star import *");
    let executed = with("exec(code)");
    let apart = with("exec(code, {})");

    let both = [(None, known(&["a.b.c"])), (None, known(&["l.m.n"]))];
    let local = [(None, known(&["l.m.n"]))];
    assert_eq!(plain, both);
    assert_eq!(written, local);
    assert_eq!(starred, local);
    assert_eq!(executed, local);
    assert_eq!(apart, both);
}
