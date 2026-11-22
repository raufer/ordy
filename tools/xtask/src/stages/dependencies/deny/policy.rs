// SPDX-License-Identifier: MIT OR Apache-2.0
//! The policy itself, as cargo-deny logs what it made of the path it was
//! given. Where the path names no file, cargo-deny says so and judges every
//! crate by its own defaults; where the file is not TOML, or the path is a
//! folder, it says why and judges nothing. Each is one finding at
//! `deny.toml`, under the stage's own id: never a finding for each crate
//! that the defaults refuse, never a failed tool, and never a clean run.
//!
//! A path that the system does not let cargo-deny read for any other reason,
//! such as a file without permission, is no fault of the tree, since git
//! carries no such state: no fault is read here, and the stage's run is a
//! failed tool that carries the system's words. A policy of TOML that is not
//! of the policy's shape is no fault here either: cargo-deny prints a
//! diagnostic at each line it refuses, and each of those is a finding of its
//! own.

use serde_json::Value;
use toml::de::DeTable;

use crate::context::Context;
use crate::finding::Finding;
use crate::map::table::line_of;
use crate::stages::dependencies::deny::{OWN, POLICY};
use crate::system::System;

/// What cargo-deny logs, after the path it was given, when the path names no
/// file.
const MISSING: &str = "doesn't exist, falling back to default config";

/// What cargo-deny logs, before the path it was given and its reason, when
/// the file there is not TOML.
const UNPARSED: &str = "failed to parse config from ";

/// What cargo-deny logs, before the path it was given and the system's
/// reason, when it cannot read the path as a file.
const UNREAD: &str = "failed to read config from ";

/// How the system's reason opens when the path is a folder: of the system's
/// reasons, the one that the tree itself can hold.
const A_FOLDER: &str = "Is a directory";

/// Names what cargo-deny made of the policy's path, where it read no policy
/// there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The path names no file, and cargo-deny judged by its own defaults.
    Missing,
    /// The file is not TOML, or the path is a folder: nothing is read as the
    /// policy, for the reason that cargo-deny gives.
    Unread(String),
}

/// Returns the fault of the policy that a line of what cargo-deny printed on
/// `stderr` states, if one states it.
#[must_use]
pub fn fault(stderr: &str) -> Option<Fault> {
    stderr
        .lines()
        // cargo-deny prints lines of its own between its messages, and a line
        // that is not JSON states no fault.
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find_map(|value| {
            let message = value.pointer("/fields/message").and_then(Value::as_str)?;
            if message.ends_with(MISSING) {
                return Some(Fault::Missing);
            }
            let why = reason(message, UNPARSED)
                .or_else(|| reason(message, UNREAD).filter(|why| why.starts_with(A_FOLDER)))?;
            Some(Fault::Unread(why.to_owned()))
        })
}

/// The reason that a line of cargo-deny's log gives after `said` and the
/// path it was given: what follows the first colon and space.
fn reason<'m>(message: &'m str, said: &str) -> Option<&'m str> {
    message
        .strip_prefix(said)?
        .split_once(": ")
        .map(|(_, why)| why)
}

/// Returns the one finding of a fault of the policy, at `deny.toml`: at the
/// line where the file stops being TOML, when it is read and is not TOML, and
/// else at its first line.
#[must_use]
pub fn finding(fault: &Fault, context: &Context, system: &dyn System) -> Finding {
    match fault {
        Fault::Missing => Finding::new(
            OWN,
            POLICY,
            1,
            &format!(
                "The repository's root holds no `{POLICY}`, the one file that the stage `deny` gives cargo-deny as the policy, so cargo-deny judged every crate by its own defaults, and the workspace's policy held nothing"
            ),
            &format!(
                "Restore `{POLICY}` at the repository's root. The stage gives cargo-deny that path alone, so a policy under another name, such as `.{POLICY}` or `.cargo/{POLICY}`, is never read"
            ),
        ),
        Fault::Unread(why) => {
            let line = system
                .read(&context.root.join(POLICY))
                .ok()
                .and_then(|text| {
                    let error = DeTable::parse(&text).err()?;
                    Some(line_of(&text, error.span()?.start))
                })
                .unwrap_or(1);
            Finding::new(
                OWN,
                POLICY,
                line,
                &format!(
                    "`{POLICY}` cannot be read as the policy, so cargo-deny judged nothing by it: {why}"
                ),
                &format!(
                    "Restore `{POLICY}` at the repository's root as a file of TOML that states the policy"
                ),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Fault, fault};

    /// What cargo-deny 0.21.0 logged, in turn, for a tree with no
    /// `deny.toml`, for a `deny.toml` whose table `[sources` is never closed,
    /// and for a folder of that name; the path it printed written from `/r`.
    const LOGGED: [&str; 3] = [
        r#"{"fields":{"level":"WARN","message":"config path '/r/deny.toml' doesn't exist, falling back to default config","timestamp":"2026-11-20T18:00:51.023821Z"},"type":"log"}"#,
        r#"{"fields":{"level":"ERROR","message":"failed to parse config from '/r/deny.toml': expected a right bracket, found a newline","timestamp":"2026-11-20T18:01:22.308709Z"},"type":"log"}"#,
        r#"{"fields":{"level":"ERROR","message":"failed to read config from /r/deny.toml: Is a directory (os error 21)","timestamp":"2026-11-20T18:01:22.451328Z"},"type":"log"}"#,
    ];

    /// What cargo-deny 0.21.0 logged for a `deny.toml` of mode 000, which
    /// the system did not let it read; the path it printed written from `/r`.
    const WITHOUT_PERMISSION: &str = r#"{"fields":{"level":"ERROR","message":"failed to read config from /r/deny.toml: Permission denied (os error 13)","timestamp":"2026-11-20T18:01:22.731267Z"},"type":"log"}"#;

    /// What cargo-deny 0.21.0 printed for a `deny.toml` with a table that
    /// the policy does not have: a diagnostic at the table's line, then a
    /// line of its log; the path it printed written from `/r`.
    const NOT_THE_SHAPE: &str = concat!(
        r#"{"fields":{"code":"unexpected-keys","labels":[{"column":2,"line":64,"message":"","span":"nonsense"}],"message":"found 1 unexpected keys, expected: [\"advisories\", \"bans\", \"licenses\", \"sources\", \"graph\", \"targets\", \"exclude\", \"features\", \"all-features\", \"no-default-features\", \"exclude-dev\", \"output\", \"feature-depth\"]","severity":"error"},"type":"diagnostic"}"#,
        "\n",
        r#"{"fields":{"level":"ERROR","message":"failed to deserialize config from '/r/deny.toml'","timestamp":"2026-11-20T18:01:22.346998Z"},"type":"log"}"#,
        "\n"
    );

    /// A missing policy, one that is not TOML and a folder are each read as a fault.
    ///
    /// Scenario: the members are the three lines of `LOGGED`, in this file, which cargo-deny logged for a path that names no file, for a file that is not TOML, and for a folder; each is read alone.
    ///
    /// Expected behavior:
    /// - the first is the missing policy;
    /// - the second is a policy that is not read, with the reason "expected a right bracket, found a newline";
    /// - the third is a policy that is not read, with the system's reason, "Is a directory (os error 21)";
    /// - neither reason holds the path that cargo-deny printed.
    #[test]
    fn a_missing_policy_one_that_is_not_toml_and_a_folder_are_each_read_as_a_fault() {
        let read = LOGGED.map(fault);

        assert_eq!(
            read,
            [
                Some(Fault::Missing),
                Some(Fault::Unread(
                    "expected a right bracket, found a newline".to_owned()
                )),
                Some(Fault::Unread("Is a directory (os error 21)".to_owned())),
            ]
        );
    }

    /// A path that the system does not let cargo-deny read is no fault of the policy.
    ///
    /// Scenario: the line that cargo-deny logged for a `deny.toml` of mode 000, which ends with the system's "Permission denied (os error 13)", is read.
    ///
    /// Expected behavior:
    /// - it states no fault, so that the stage's run is a failed tool.
    #[test]
    fn a_path_that_the_system_does_not_let_cargo_deny_read_is_no_fault_of_the_policy() {
        assert_eq!(fault(WITHOUT_PERMISSION), None);
    }

    /// A policy of TOML that is not of the policy's shape is no fault of the path.
    ///
    /// Scenario: cargo-deny printed a diagnostic for a table that the policy does not have, then logged that it failed to deserialize the file; and, apart, a run that printed nothing is read.
    ///
    /// Expected behavior:
    /// - the first states no fault, so that the stage goes on to read the diagnostic as a finding at its own line;
    /// - the second states none.
    #[test]
    fn a_policy_that_is_not_of_the_policy_s_shape_is_no_fault_of_the_path() {
        assert_eq!(fault(NOT_THE_SHAPE), None);
        assert_eq!(fault(""), None);
    }
}
