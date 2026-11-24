// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file defines: each `class`, each `def` and each name that an
//! assignment binds, as Python's grammar says which statements bind a name.

use facts::{Defined, Definition, Guard, Place, Within};

use crate::given::{around, at, class, guard, read};

/// One definition as the test states it: what defines the name, the name,
/// where it is written, and what its statement stands in, from the outside
/// in.
type Stated = (Defined, String, Place, Vec<Within>);

/// Returns the definition of `name` by `defined`, written at `line` and
/// `column`, in `within`.
fn definition(defined: Defined, name: &str, line: u32, column: u32, within: Vec<Within>) -> Stated {
    (defined, name.to_owned(), at(line, column), within)
}

/// Returns each definition of the file whose text is `source`, as the test
/// states one.
fn definitions(source: &str) -> Vec<Stated> {
    let facts = read(source);
    let stated = |each: &Definition| {
        let within = around(&facts, each.within);
        (each.defined, each.name.clone(), each.place, within)
    };
    facts.definitions.iter().map(stated).collect()
}

/// Each class, each function and each name that an assignment binds, at the top level or in a class body, is a definition, where its name is written.
///
/// Scenario: a file of twenty-two lines: `x = 1`; `a = b = 2`; `c, (d, *e) = f`; `[g, h] = i`; `j: int = 3`; `k: int`, an annotation with no value; `l += 1`; `m.n = 4` and `o[0] = 5`, whose targets are no names; a class `P` with an assignment to `q` and a `def r`, whose body assigns `s`; an `async def t`; an `if` whose branch assigns `v`; `(w := 9)`, a `for y in z` and `type A = int`, which are no assignment statements; and `__all__ = []`.
///
/// Expected behavior:
/// - the definitions are exactly the sixteen below, in the order written: each assigned name at its own column, the names of an unpacking each alone, the class at the name after `class` and each function at the name after `def`;
/// - `q` and `r` stand in the class `P`, and `v` in an `if`;
/// - `s`, which the body of the method `r` assigns, is the method's own, and no definition;
/// - `k`, `m`, `n`, `o`, `w`, `y` and `A` are no definitions.
#[test]
fn each_class_function_and_assigned_name_is_a_definition_where_it_is_written() {
    let source = "x = 1\na = b = 2\nc, (d, *e) = f\n[g, h] = i\nj: int = 3\nk: int\nl += 1\nm.n = 4\no[0] = 5\nclass P:\n    q = 6\n    def r(self):\n        s = 7\nasync def t():\n    pass\nif u:\n    v = 8\n(w := 9)\nfor y in z:\n    pass\ntype A = int\n__all__ = []\n";

    let found = definitions(source);

    let assigned = |name, line, column| definition(Defined::Assignment, name, line, column, vec![]);
    assert_eq!(
        found,
        [
            assigned("x", 1, 1),
            assigned("a", 2, 1),
            assigned("b", 2, 5),
            assigned("c", 3, 1),
            assigned("d", 3, 5),
            assigned("e", 3, 9),
            assigned("g", 4, 2),
            assigned("h", 4, 5),
            assigned("j", 5, 1),
            assigned("l", 7, 1),
            definition(Defined::Class, "P", 10, 7, vec![]),
            definition(Defined::Assignment, "q", 11, 5, vec![class("P")]),
            definition(Defined::Function, "r", 12, 9, vec![class("P")]),
            definition(Defined::Function, "t", 14, 11, vec![]),
            definition(Defined::Assignment, "v", 17, 5, vec![guard(Guard::If)]),
            assigned("__all__", 22, 1),
        ]
    );
}

/// A name that the body of a function or a method binds is no definition, however it is bound there.
///
/// Scenario: a file whose function `f` holds an assignment, a class `Local` with an assignment and a method, and a nested function; and whose class `C` holds a method `m` that assigns a name and defines a function.
///
/// Expected behavior:
/// - the definitions are `f`, at the top; the class `C`; and its method `m`, in the class `C`;
/// - nothing that stands in the body of `f` or of `m` is a definition: not the assignments, the class `Local` and what it holds, nor the nested functions.
#[test]
fn a_name_that_the_body_of_a_function_binds_is_no_definition() {
    let source = "def f():\n    a = 1\n    class Local:\n        b = 2\n        def n(self):\n            pass\n    def inner():\n        pass\nclass C:\n    def m(self):\n        c = 3\n        def inner():\n            pass\n";

    let found = definitions(source);

    assert_eq!(
        found,
        [
            definition(Defined::Function, "f", 1, 5, vec![]),
            definition(Defined::Class, "C", 9, 7, vec![]),
            definition(Defined::Function, "m", 10, 9, vec![class("C")]),
        ]
    );
}
