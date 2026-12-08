// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `check` returns: the check of the folder asked, or its refusal, with the next actions.

use ::run::Engine;
use formats::{Outcome, Refusal};
use serde_json::{Map, Value};

use crate::check::args::{COMPAT, asked, compatible, file};
use crate::check::leaf::PATH;
use crate::{Asking, Ran, Tree};

/// Returns whether a check's `result` says that a contract is not kept, or that an id is given twice: import-linter then exits 1 (5.2 of `docs/spec/compat.md`).
pub(crate) fn failing(result: &Value) -> bool {
    let counted = |key: &str| result.get(key).and_then(Value::as_u64).unwrap_or(0);
    let twice = result
        .get("twice")
        .and_then(Value::as_array)
        .is_some_and(|twice| !twice.is_empty());
    counted("broken") + counted("not_judged") > 0 || twice
}

/// Returns the check that `engine` answers of the folder that the words of `asking` name, in the compatible reading that `--compat` chooses, with the file that its `--config` names, as an outcome with `args`, and the next actions: the leaf's description and the list of the tree. Where `--compat` is not given, no file is read, and the check is refused `no_reading`: it chooses no reading by what the folder holds.
pub(crate) fn run(engine: &dyn Engine, asking: Asking<'_>, args: Map<String, Value>) -> Ran {
    let next = vec![Tree::describing(PATH), Tree::listing()];
    if !compatible(asking.options) {
        let refusal = Refusal::no_reading(COMPAT);
        return (
            Outcome::Refusal {
                args: Some(args),
                refusal,
            },
            next,
        );
    }
    let asked = asked(asking.words);
    let outcome = match ::run::check(engine, &asked, file(asking.options), asking.version) {
        Ok(checked) => Outcome::Result {
            args,
            result: checked.value(),
        },
        Err(refused) => Outcome::Refusal {
            args: Some(args),
            refusal: refused.refusal,
        },
    };
    (outcome, next)
}
