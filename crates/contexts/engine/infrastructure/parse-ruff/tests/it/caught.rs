// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which `try` clauses catch an import's failure, read from the handlers of
//! their statements, and whether an import is caught, for each class that
//! its failure may raise. Each expected answer is read off the source by
//! Python's own rule for a handler: handlers are tried in order, a bare
//! `except` catches everything, a class catches its instances and those of
//! its subclasses, a tuple catches what one of its own items catches and
//! raises `TypeError` where an item is a tuple, and both failures of an
//! import, `ModuleNotFoundError` and a plain `ImportError`, are instances of
//! `ImportError`, `Exception` and `BaseException`.

use std::fmt::Write as _;

use facts::{Facts, Imported, Raised};

use crate::given::read;

/// Caught whatever the failure raises.
const BOTH: [bool; 2] = [true, true];

/// Caught where the failure raises `ModuleNotFoundError` alone.
const NOT_FOUND: [bool; 2] = [true, false];

/// Caught by nothing.
const NONE: [bool; 2] = [false, false];

/// Returns the module of each import of `facts`, with whether the import is
/// caught where its failure raises `ModuleNotFoundError` and where it
/// raises a plain `ImportError`, in the order written.
fn caught(facts: &Facts) -> Vec<(&str, [bool; 2])> {
    facts
        .imports
        .iter()
        .map(|import| {
            let name = match &import.imported {
                Imported::Module { module, .. } => module.as_str(),
                Imported::Name { name, .. } => name.as_str(),
                Imported::Star { .. } => "",
            };
            let raised = [Raised::ModuleNotFoundError, Raised::ImportError];
            (
                name,
                raised.map(|raised| facts.caught(import.within, raised)),
            )
        })
        .collect()
}

/// A `try` clause catches where a handler of its statement names a built-in that an import's failure is, bare or among a tuple's own items, or has no type, and `ModuleNotFoundError` catches that class alone.
///
/// Scenario: a file of sixteen `try` statements, each importing one module in its `try` clause: their handlers are `ImportError`, `ModuleNotFoundError`, `Exception`, `BaseException`, a bare `except`, `(ValueError, ImportError)`, `((KeyError, (ImportError,)),)`, `except* ImportError`, `ValueError` before a bare `except`, `ModuleNotFoundError` before `(KeyError, (ImportError,))`, and `(KeyError, (ImportError,))` before `ImportError`; then `ValueError`, `errors.ImportError`, `[ImportError]`, `OSError`, and `ImportError` in the `except` clause, whose import is in the handler.
///
/// Expected behavior:
/// - the imports under `ImportError`, `Exception`, `BaseException`, a bare `except`, the flat tuple, `except*` and the bare `except` after `ValueError` are caught whatever the failure raises;
/// - those under `ModuleNotFoundError`, alone and before the tuple that holds a tuple, are caught where the failure raises it alone;
/// - that under `((KeyError, (ImportError,)),)` is not: its one item is a tuple, and Python raises `TypeError` there;
/// - nor that under `(KeyError, (ImportError,))` before `ImportError`: Python raises `TypeError` at the first handler, and the second is never tried;
/// - those of the next four are not: a class that an import's failure is no instance of, an attribute, a list, which Python refuses to match by, and `OSError`;
/// - the import in a handler that names `ImportError` is not: the handler does not catch its own failure.
#[test]
fn a_try_clause_catches_where_a_handler_names_a_built_in_that_an_import_s_failure_is() {
    let handlers = [
        "except ImportError:",
        "except ModuleNotFoundError:",
        "except Exception:",
        "except BaseException:",
        "except:",
        "except (ValueError, ImportError):",
        "except ((KeyError, (ImportError,)),):",
        "except* ImportError:",
        "except ValueError:\n    pass\nexcept:",
        "except ModuleNotFoundError:\n    pass\nexcept (KeyError, (ImportError,)):",
        "except (KeyError, (ImportError,)):\n    pass\nexcept ImportError:",
        "except ValueError:",
        "except errors.ImportError:",
        "except [ImportError]:",
        "except OSError:",
    ];
    let mut source = String::new();
    for (at, handler) in handlers.iter().enumerate() {
        let _ = write!(source, "try:\n    import m{at}\n{handler}\n    pass\n");
    }
    source.push_str("try:\n    pass\nexcept ImportError:\n    import inner\n");
    let modules: Vec<String> = (0..handlers.len()).map(|at| format!("m{at}")).collect();

    let facts = read(&source);

    let answers = [
        BOTH, NOT_FOUND, BOTH, BOTH, BOTH, BOTH, NONE, BOTH, BOTH, NOT_FOUND, NONE, NONE, NONE,
        NONE, NONE,
    ];
    let mut expected: Vec<(&str, [bool; 2])> =
        modules.iter().map(String::as_str).zip(answers).collect();
    expected.push(("inner", NONE));
    assert_eq!(caught(&facts), expected);
}

/// An import is caught through a class's body and guards, and not through a function's body.
///
/// Scenario: a `try` statement whose handler names `ImportError` holds in its `try` clause an import in an `if`, an import in a class's body, an import in a `def` inside that class, an import in a `def` at its level, and a nested `try` whose handler names `KeyError`, holding an import in its `try` clause and one in its `except` clause; an import follows at the top.
///
/// Expected behavior:
/// - the imports in the `if`, the class's body, and both clauses of the nested `try` are caught, the nested handler letting the failure on to the outer one;
/// - those in the two `def`s are not, since a function's body runs when it is called;
/// - the import at the top is not.
#[test]
fn an_import_is_caught_through_a_class_s_body_and_guards_and_not_through_a_function_s() {
    let source = "try:\n    if x:\n        import guarded\n    class C:\n        import classy\n        def m(self):\n            import method\n    def f():\n        import function\n    try:\n        import nested\n    except KeyError:\n        import handler\nexcept ImportError:\n    pass\nimport top\n";

    let facts = read(source);

    assert_eq!(
        caught(&facts),
        [
            ("guarded", BOTH),
            ("classy", BOTH),
            ("method", NONE),
            ("function", NONE),
            ("nested", BOTH),
            ("handler", BOTH),
            ("top", NONE),
        ]
    );
}

/// A built-in that the module rebinds at its top level before the `try` catches nothing; one bound anywhere else, or by a statement that is not read, is still the built-in.
///
/// Scenario: a file that assigns `KeyError` to `ImportError` at its top, takes `Exception` as a function's parameter and makes `BaseException` a class's attribute, then holds five `try` statements whose handlers name `ImportError`, `Exception`, `BaseException`, `ModuleNotFoundError as ModuleNotFoundError` and `ModuleNotFoundError`, and last assigns `None` to `ModuleNotFoundError`; then a file whose handler names `ImportError`, after a statement nested past the bound, 1,025 brackets deep, that is not read.
///
/// Expected behavior:
/// - under `ImportError`, rebound before the `try`, the import is not caught: Python reads `KeyError` there;
/// - under `Exception`, a parameter, and `BaseException`, an attribute, it is caught whatever the failure raises: Python reads the built-ins at the top;
/// - under `ModuleNotFoundError as ModuleNotFoundError`, and under `ModuleNotFoundError` with the assignment after the `try`, it is caught where the failure raises it: neither binds the name before the handler is read;
/// - in the second file, the import is caught, a statement that is not read deciding nothing, and the file has a cap.
#[test]
fn a_built_in_rebound_at_the_top_before_the_try_catches_nothing() {
    let bound = "ImportError = KeyError\ndef f(Exception):\n    return Exception\nclass K:\n    BaseException = 1\ntry:\n    import top\nexcept ImportError:\n    pass\ntry:\n    import parameter\nexcept Exception:\n    pass\ntry:\n    import attribute\nexcept BaseException:\n    pass\ntry:\n    import own\nexcept ModuleNotFoundError as ModuleNotFoundError:\n    pass\ntry:\n    import later\nexcept ModuleNotFoundError:\n    pass\nModuleNotFoundError = None\n";
    let deep = format!(
        "x = {}{}\ntry:\n    import after\nexcept ImportError:\n    pass\n",
        "[".repeat(1_025),
        "]".repeat(1_025)
    );

    let facts = read(bound);
    let past = read(&deep);

    assert_eq!(
        caught(&facts),
        [
            ("top", NONE),
            ("parameter", BOTH),
            ("attribute", BOTH),
            ("own", NOT_FOUND),
            ("later", NOT_FOUND)
        ]
    );
    assert_eq!(caught(&past), [("after", BOTH)]);
    assert_eq!(past.header.caps.len(), 1);
}
