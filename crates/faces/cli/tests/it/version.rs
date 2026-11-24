// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program's version through the public surface: its line against the committed schema, and its next action.

use formats::{OUTPUT_SCHEMA, Outcome};
use ordy_cli::answer;
use serde_json::Value;

/// The line of the program's version meets the committed schema of an output, and its next action runs as it is written.
///
/// Scenario: `--version` is answered on the program's tree for a program at `1.2.3`, and the words of its one next action, after the program's name, are answered in turn.
///
/// Expected behavior:
/// - the line is valid against the committed schema of an output;
/// - its one next action is `ordy describe`, which is answered with a result;
/// - the line nests 3 levels.
#[test]
fn the_line_of_the_version_meets_the_schema_and_its_next_action_runs() {
    let tree = crate::profile::program();
    let answered = answer(&tree, &["--version".to_owned()], None, "1.2.3");

    let schema: Value = serde_json::from_str(OUTPUT_SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    assert!(validator.is_valid(&answered.output().value()));
    let next: Vec<&str> = answered
        .output()
        .next_actions()
        .iter()
        .map(|next| next.command.as_str())
        .collect();
    assert_eq!(next, ["ordy describe"]);
    let followed = answer(&tree, &["describe".to_owned()], None, "1.2.3");
    assert!(matches!(
        followed.output().outcome(),
        Outcome::Result { .. }
    ));
    assert_eq!(answered.output().depth(), 3);
}
