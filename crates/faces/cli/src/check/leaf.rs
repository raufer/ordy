// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `check` declares: its template, its parameters, its result, its examples and its refusals.

use std::sync::Arc;

use ::run::Engine;
use formats::{Effect, Leaf, Reason, compatible_schema};
use serde_json::json;

use crate::Command;
use crate::check::args::{self, COMPAT, CONFIG};
use crate::check::run::failing;
use crate::line::ECHO;

/// The path of the leaf in the tree.
pub(crate) const PATH: &str = "check";

/// The command lines that the leaf states will be refused, each with its reason: `check` with no reading chosen; with `--compat`, the folders that `profile`'s lines name, `nope`, `/tmp`, `shop/billing`, `shop.git`, `locked`, `torn` and `odd`; `shop`, a repository that holds no file of contracts; `app.py`, which `--config` names, a file that does not read as one; `--config` with no file; `--nope`, an option that the leaf does not take; `ORDY_OUTPUT=loud`, a value that the variable does not take; and the word `$'a\\xff'`, as a shell spells its bytes `a` and `0xff`, which is no text.
const REFUSING: [(Reason, &str); 14] = [
    (Reason::NoReading, "ordy check"),
    (Reason::UnknownFolder, "ordy check --compat nope"),
    (Reason::NoRepository, "ordy check --compat /tmp"),
    (Reason::InsideRepository, "ordy check --compat shop/billing"),
    (Reason::BareRepository, "ordy check --compat shop.git"),
    (Reason::UnreadableFolder, "ordy check --compat locked"),
    (Reason::NotATree, "ordy check --compat torn"),
    (Reason::UnbuiltGraph, "ordy check --compat odd"),
    (Reason::NoContractFile, "ordy check --compat shop"),
    (
        Reason::InvalidContractFile,
        "ordy check --compat --config app.py",
    ),
    (Reason::InvalidOptionUse, "ordy check --compat --config"),
    (Reason::UnknownOption, "ordy check --nope"),
    (
        Reason::InvalidSetting,
        "ORDY_OUTPUT=loud ordy check --compat",
    ),
    (Reason::InvalidWord, "ordy check --compat $'a\\xff'"),
];

/// Returns the leaf `check` as a command of a tree, which asks `engine`.
#[must_use]
pub fn command(engine: Arc<dyn Engine>) -> Command {
    let parameters = json!({
        "type": "object",
        "properties": {
            "folder": {
                "description": "The top of the repository whose contracts are checked; the current folder when none is given.",
                "type": "string",
                "minLength": 1,
                "maxLength": ECHO + 1
            },
            "compat": {
                "description": "Check in the compatible reading, as import-linter 2.15 judges the contracts: the one reading of this version, which the command line must choose.",
                "type": "boolean"
            },
            "config": {
                "description": "The file of import-linter's contracts, by its path from the top; else the first of `setup.cfg`, `.importlinter` and `pyproject.toml` that holds them.",
                "type": "string",
                "maxLength": ECHO + 1
            }
        },
        "additionalProperties": false
    });
    let leaf = Leaf {
        path: PATH.to_owned(),
        description: "Check a repository's import-linter contracts on its graph, as import-linter judges them, and exit 1 where one is not kept.".to_owned(),
        template: "ordy check --compat [<folder>] [--config <file>]".to_owned(),
        parameters: serde_json::from_value(parameters).unwrap_or_default(),
        result: serde_json::from_value(compatible_schema()).unwrap_or_default(),
        examples: vec![
            "ordy check --compat".to_owned(),
            "ordy check --compat --config .importlinter".to_owned(),
        ],
        effect: Effect::Read,
        errors: REFUSING.iter().map(|(reason, _)| *reason).collect(),
    };
    REFUSING.iter().fold(
        Command::asking(leaf, args::resolve, move |asking, args| {
            super::run::run(engine.as_ref(), asking, args)
        })
        .taking(&[CONFIG])
        .switching(&[COMPAT])
        .failing(failing),
        |command, (reason, line)| command.refusing(*reason, line),
    )
}
