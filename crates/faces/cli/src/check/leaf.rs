// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `check` declares: its template, its parameters, its result, its examples and its refusals.

use std::sync::Arc;

use ::run::Engine;
use formats::{Effect, Leaf, Reason, compatible_schema};
use serde_json::json;

use crate::Command;
use crate::check::args::{self, CONFIG};
use crate::check::run::failing;
use crate::line::ECHO;

/// The path of the leaf in the tree.
pub(crate) const PATH: &str = "check";

/// The command lines that the leaf states will be refused, each with its reason: those of `profile`, of the same folders; `shop`, a repository that holds no file of contracts; `app.py`, which `--config` names, a file that does not read as one; and `--config` with no file.
const REFUSING: [(Reason, &str); 13] = [
    (Reason::UnknownFolder, "ordy check nope"),
    (Reason::NoRepository, "ordy check /tmp"),
    (Reason::InsideRepository, "ordy check shop/billing"),
    (Reason::BareRepository, "ordy check shop.git"),
    (Reason::UnreadableFolder, "ordy check locked"),
    (Reason::NotATree, "ordy check torn"),
    (Reason::UnbuiltGraph, "ordy check odd"),
    (Reason::NoContractFile, "ordy check shop"),
    (Reason::InvalidContractFile, "ordy check --config app.py"),
    (Reason::InvalidOptionUse, "ordy check --config"),
    (Reason::UnknownOption, "ordy check --nope"),
    (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy check"),
    (Reason::InvalidWord, "ordy check $'a\\xff'"),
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
        template: "ordy check [<folder>] [--config <file>]".to_owned(),
        parameters: serde_json::from_value(parameters).unwrap_or_default(),
        result: serde_json::from_value(compatible_schema()).unwrap_or_default(),
        examples: vec![
            "ordy check".to_owned(),
            "ordy check --config .importlinter".to_owned(),
        ],
        effect: Effect::Read,
        errors: REFUSING.iter().map(|(reason, _)| *reason).collect(),
    };
    REFUSING.iter().fold(
        Command::asking(leaf, args::resolve, move |asking, args| {
            super::run::run(engine.as_ref(), asking, args)
        })
        .taking(&[CONFIG])
        .failing(failing),
        |command, (reason, line)| command.refusing(*reason, line),
    )
}
