// SPDX-License-Identifier: MIT OR Apache-2.0
//! The page's example profile, as the tests read it: its line, the profile that it states, and the line changed for a planted case.

use serde_json::Value;

use crate::{Cycles, Files, LeftOut, Listed, PROFILE_SCHEMA, Profile, Revision, Unread};

/// The profile of the page's example, as one line: 6 source files and 1 test file, a cycle of three files and one of two, one file that the grammar does not admit, one link left out, and the top's `pyproject.toml`, whose statement of roots was not read.
pub(super) const EXAMPLE: &str = r#"{"format_version":0,"producer":"ordy 0.1.0","revision":{"working":{}},"files":{"source":6,"test":1},"cycles":{"when":"at-import","count":2,"largest":{"count":3,"total":3,"truncated":false,"files":["billing/invoice.py","billing/ledger.py","billing/totals.py"]}},"unread":{"not_admitted":{"count":1,"total":1,"truncated":false,"files":["legacy/old.py"]},"capped":{"count":0,"total":0,"truncated":false,"files":[]},"missing_imports":2,"left_out":{"links":{"count":1,"total":1,"truncated":false,"files":["venv"]},"nested":{"count":0,"total":0,"truncated":false,"files":[]},"not_text":{"count":0,"total":0,"truncated":false,"files":[]}},"stated_roots":{"count":1,"total":1,"truncated":false,"files":["pyproject.toml"]}}}"#;

/// A change that a test makes to the example's profile.
pub(super) type Plant = fn(&mut Value);

/// Returns `names` as owned paths, in the order given.
pub(super) fn paths(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Returns the profile that [`EXAMPLE`] states, field by field.
pub(super) fn example() -> Profile {
    Profile {
        producer: "ordy 0.1.0".to_owned(),
        revision: Revision::Working,
        files: Files { source: 6, test: 1 },
        cycles: Cycles {
            count: 2,
            largest: Some(Listed::of(&paths(&[
                "billing/invoice.py",
                "billing/ledger.py",
                "billing/totals.py",
            ]))),
        },
        unread: Unread {
            not_admitted: Listed::of(&paths(&["legacy/old.py"])),
            capped: Listed::of(&[]),
            missing_imports: 2,
            left_out: LeftOut {
                links: Listed::of(&paths(&["venv"])),
                nested: Listed::of(&[]),
                not_text: Listed::of(&[]),
            },
            stated_roots: Listed::of(&paths(&["pyproject.toml"])),
        },
    }
}

/// Returns [`EXAMPLE`] as JSON, changed by `plant`.
pub(super) fn planted(plant: impl FnOnce(&mut Value)) -> Value {
    let mut value: Value = serde_json::from_str(EXAMPLE).unwrap();
    plant(&mut value);
    value
}

/// Returns whether `value` meets the committed schema of a profile.
pub(super) fn meets(value: &Value) -> bool {
    let schema: Value = serde_json::from_str(PROFILE_SCHEMA).unwrap();
    jsonschema::validator_for(&schema).unwrap().is_valid(value)
}

/// Returns the field at which the reader refuses the example's profile changed by `plant`, or `None` when it reads it or refuses it otherwise.
pub(super) fn refused_at(plant: impl FnOnce(&mut Value)) -> Option<&'static str> {
    refused_in(&planted(plant))
}

/// Returns the field at which the reader refuses `value`, or `None` when it reads it or refuses it otherwise.
pub(super) fn refused_in(value: &Value) -> Option<&'static str> {
    match Profile::read(value) {
        Err(crate::ProfileError::Field { field, .. }) => Some(field),
        Ok(_) | Err(crate::ProfileError::NotAnObject | crate::ProfileError::UnknownVersion(_)) => {
            None
        }
    }
}
