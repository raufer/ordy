// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `--all` makes of the changed set: unknown to the stages that
//! choose by it, and kept for those that judge a change against its base.

use super::whole;
use crate::changed::{Change, Changed};
use crate::context::Context;

const METADATA: &str = r#"{"packages":[{"name":"xtask","manifest_path":"/r/tools/xtask/Cargo.toml"}],
    "workspace_root":"/r","target_directory":"/r/target","version":1}"#;

/// `--all` hides the changed set from the stages that choose by it, and
/// keeps it for the stages that judge a change against its base.
///
/// Scenario: one document changed against `main`, and `--all` is asked.
///
/// Expected behavior:
/// - before `--all`, a stage that judges the change against its base
///   reads the changed set itself;
/// - after it, the changed set is unknown, in a sentence that names
///   `--all`, the base, the commit and the count of paths;
/// - the stage that judges the change against its base still reads the
///   change against `main`, with its one path.
#[test]
fn all_makes_the_changed_set_unknown_and_keeps_the_change_against_the_base() {
    let mut context = Context::from_metadata(METADATA, "cargo").expect("the metadata is whole");
    let measured = Change::Known {
        base: "main".to_owned(),
        from: "0123456789ab".to_owned(),
        paths: vec![Changed {
            path: "README.md".to_owned(),
            deleted: false,
        }],
    };
    context.change = measured.clone();
    assert_eq!(context.against(), &measured);

    whole(&mut context);

    assert_eq!(
        context.change,
        Change::Unknown(
            "`--all` asks for every stage over the whole workspace; the change against `main`, from `0123456789ab`, holds 1 path(s), which the stages that judge a change against its base read."
                .to_owned()
        )
    );
    assert_eq!(context.against(), &measured);
}

/// `--all` keeps why a changed set that cannot be read is unknown.
///
/// Scenario: the changed set is unknown, as outside a git repository,
/// and `--all` is asked.
///
/// Expected behavior:
/// - the changed set stays unknown, for the same reason;
/// - a stage that judges the change against its base reads that it is
///   unknown, with that reason.
#[test]
fn all_keeps_why_an_unknown_changed_set_is_unknown() {
    let mut context = Context::from_metadata(METADATA, "cargo").expect("the metadata is whole");
    let unknown = Change::Unknown("`/r` is not in a git repository.".to_owned());
    context.change = unknown.clone();

    whole(&mut context);

    assert_eq!(context.change, unknown);
    assert_eq!(context.against(), &unknown);
}
