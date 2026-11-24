// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaf `profile` declares: its template, its parameters, its result, its examples and its refusals.

use std::sync::Arc;

use ::run::Engine;
use formats::{Effect, Leaf, Reason, profile_schema};
use serde_json::json;

use crate::Command;
use crate::line::ECHO;
use crate::profile::args;

/// The path of the leaf in the tree.
pub(crate) const PATH: &str = "profile";

/// The command lines that the leaf states will be refused, each with its reason: of the folders that they name, `nope` is not there, `/tmp` is in no repository, `shop/billing` lies inside a repository, `shop.git` has no working tree, `locked` cannot be read, `rootless` states a root that holds no file, `broken` holds a project's file that cannot be read, and `odd` gives no graph; and the word `$'a\\xff'`, as a shell spells its bytes `a` and `0xff`, is no text.
const REFUSING: [(Reason, &str); 11] = [
    (Reason::UnknownFolder, "ordy profile nope"),
    (Reason::NoRepository, "ordy profile /tmp"),
    (Reason::InsideRepository, "ordy profile shop/billing"),
    (Reason::BareRepository, "ordy profile shop.git"),
    (Reason::UnreadableFolder, "ordy profile locked"),
    (Reason::UnknownRoot, "ordy profile rootless"),
    (Reason::UnreadableProject, "ordy profile broken"),
    (Reason::UnbuiltGraph, "ordy profile odd"),
    (Reason::UnknownOption, "ordy profile --nope"),
    (Reason::InvalidSetting, "ORDY_OUTPUT=loud ordy profile"),
    (Reason::InvalidWord, "ordy profile $'a\\xff'"),
];

/// Returns the leaf `profile` as a command of a tree, which asks `engine`.
///
/// # Examples
///
/// ```
/// use std::sync::Arc;
///
/// use ordy_cli::{Tree, answer, profile};
/// use run::{Asked, Files, InMemory, Profile, Unread};
///
/// let held = Profile::working(
///     Files { source: 2, test: 1 },
///     Vec::new(),
///     Unread::default(),
/// );
/// let engine = InMemory::new().with_profile(Asked::HERE, held);
/// let tree = Tree::new(vec![profile(Arc::new(engine))]);
///
/// let answered = answer(&tree, &["profile".to_owned(), "--human".to_owned()], None, "1.2.3");
/// assert!(answered.text().starts_with("3 files, no cycle at import\n"));
/// assert_eq!(answered.exit(), 0);
/// ```
#[must_use]
pub fn command(engine: Arc<dyn Engine>) -> Command {
    let parameters = json!({
        "type": "object",
        "properties": {
            "folder": {
                "description": "The folder whose files are read; the current folder when none is given.",
                "type": "string",
                "minLength": 1,
                "maxLength": ECHO + 1
            }
        },
        "additionalProperties": false
    });
    let leaf = Leaf {
        path: PATH.to_owned(),
        description: "Count what the graph of a folder's files holds: its files of each kind, its cycles at import, and what was not read.".to_owned(),
        template: "ordy profile [<folder>]".to_owned(),
        parameters: serde_json::from_value(parameters).unwrap_or_default(),
        result: serde_json::from_value(profile_schema()).unwrap_or_default(),
        examples: vec!["ordy profile".to_owned(), "ordy profile src".to_owned()],
        effect: Effect::Read,
        errors: REFUSING.iter().map(|(reason, _)| *reason).collect(),
    };
    REFUSING.iter().fold(
        Command::asking(leaf, args::resolve, move |asking, args| {
            super::run::run(engine.as_ref(), asking, args)
        }),
        |command, (reason, line)| command.refusing(*reason, line),
    )
}
