// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which `try` clauses catch an import's failure, read from the handlers of
//! their statements, and whether an import is caught. Each expected answer
//! is read off the source by Python's own rule for a handler: a bare
//! `except` catches everything, a class catches its instances, a tuple
//! catches what one of its items catches, and `ModuleNotFoundError`, the
//! failure of an import, is an instance of `ImportError`, `Exception` and
//! `BaseException`.

use std::fmt::Write as _;

use facts::{Facts, Imported};

use crate::given::read;

/// Returns the module of each import of `facts`, with whether the import is
/// caught, in the order written.
fn caught(facts: &Facts) -> Vec<(&str, bool)> {
    facts
        .imports
        .iter()
        .map(|import| {
            let name = match &import.imported {
                Imported::Module { module, .. } => module.as_str(),
                Imported::Name { name, .. } => name.as_str(),
                Imported::Star { .. } => "",
            };
            (name, facts.caught(import.within))
        })
        .collect()
}

/// A `try` clause catches where a handler of its statement names a built-in that an import's failure is, bare, in a tuple at any depth, or has no type.
///
/// Scenario: a file of fourteen `try` statements, each importing one module in its `try` clause: their handlers are `ImportError`, `ModuleNotFoundError`, `Exception`, `BaseException`, a bare `except`, `(ValueError, ImportError)`, `((KeyError, (ImportError,)),)`, `except* ImportError`, and `ValueError` before a bare `except`; then `ValueError`, `errors.ImportError`, `[ImportError]`, `OSError`, and `ImportError` in the `except` clause, whose import is in the handler.
///
/// Expected behavior:
/// - the imports of the first nine statements are caught;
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

    let mut expected: Vec<(&str, bool)> = modules
        .iter()
        .zip(0..)
        .map(|(module, at)| (module.as_str(), at < 9))
        .collect();
    expected.push(("inner", false));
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
            ("guarded", true),
            ("classy", true),
            ("method", false),
            ("function", false),
            ("nested", true),
            ("handler", true),
            ("top", false),
        ]
    );
}

/// A built-in that the file binds itself, in any scope, catches nothing, and a statement that is not read may bind any.
///
/// Scenario: a file whose function binds `ImportError` holds three `try` statements whose handlers name `ImportError`, `(ImportError, Exception)` and nothing; then a file whose handler names `ImportError`, after a statement nested past the bound, 1,025 brackets deep, that is not read.
///
/// Expected behavior:
/// - in the first file, the import under `ImportError` is not caught, that under `(ImportError, Exception)` is, by `Exception`, which the file does not bind, and that under the bare `except` is;
/// - in the second, the import is not caught, and the file has a cap.
#[test]
fn a_built_in_that_the_file_binds_itself_catches_nothing() {
    let bound = "def f():\n    ImportError = OSError\ntry:\n    import named\nexcept ImportError:\n    pass\ntry:\n    import either\nexcept (ImportError, Exception):\n    pass\ntry:\n    import bare\nexcept:\n    pass\n";
    let deep = format!(
        "x = {}{}\ntry:\n    import after\nexcept ImportError:\n    pass\n",
        "[".repeat(1_025),
        "]".repeat(1_025)
    );

    let facts = read(bound);
    let past = read(&deep);

    assert_eq!(
        caught(&facts),
        [("named", false), ("either", true), ("bare", true)]
    );
    assert_eq!(caught(&past), [("after", false)]);
    assert_eq!(past.header.caps.len(), 1);
}
