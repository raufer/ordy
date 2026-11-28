// SPDX-License-Identifier: MIT OR Apache-2.0
//! A profile in the page's form, as the tests read it: its line, the profile that it states, and the line changed for a planted case.

use serde_json::Value;

use crate::{
    Bounded, Cycles, DroppedRoot, External, Files, Imports, LeftOut, Listed, Missing,
    PROFILE_SCHEMA, Package, PassedOver, Possible, Profile, Revision, RootSource, Roots, Unread,
    UsedRoot, Why,
};

/// A profile in the page's form, as one line: 6 source files and 1 test file; the root `src`, which the top's `pyproject.toml` states beside `plugins`, which holds no file and is dropped, and `tools`, inferred for the project `tools`, passed over for a form that is not read; 5 statements into two external packages, `requests` by 3 and `yaml` by 2, neither of the standard library, and one statement writing two missing imports; a cycle of three files and one of two, and none that only possible edges close; one file that is not admitted; and one link left out.
pub(super) const EXAMPLE: &str = r#"{"format_version":0,"producer":"ordy 0.1.0","revision":{"working":{}},"files":{"source":6,"test":1},"roots":{"used":{"count":2,"total":2,"truncated":false,"roots":[{"folder":"src","source":"stated","file":"pyproject.toml"},{"folder":"tools","source":"inferred"}]},"dropped":{"count":1,"total":1,"truncated":false,"roots":[{"folder":"plugins","file":"pyproject.toml"}]},"passed_over":{"count":1,"total":1,"truncated":false,"projects":[{"file":"tools/pyproject.toml","why":"form"}]}},"imports":{"external":{"statements":5,"packages":{"count":2,"total":2,"truncated":false,"names":[{"name":"requests","statements":3,"standard_library":false},{"name":"yaml","statements":2,"standard_library":false}]}},"missing":{"statements":1,"names":2}},"cycles":{"when":"at-import","count":2,"largest":{"count":3,"total":3,"truncated":false,"files":["billing/invoice.py","billing/ledger.py","billing/totals.py"]},"possible":{"count":0}},"unread":{"not_admitted":{"count":1,"total":1,"truncated":false,"files":["legacy/old.py"]},"capped":{"count":0,"total":0,"truncated":false,"files":[]},"left_out":{"links":{"count":1,"total":1,"truncated":false,"files":["venv"]},"nested":{"count":0,"total":0,"truncated":false,"files":[]},"not_text":{"count":0,"total":0,"truncated":false,"files":[]}}}}"#;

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
        roots: Roots {
            used: Bounded::of(vec![
                UsedRoot {
                    folder: "src".to_owned(),
                    source: RootSource::Stated {
                        file: "pyproject.toml".to_owned(),
                    },
                },
                UsedRoot {
                    folder: "tools".to_owned(),
                    source: RootSource::Inferred,
                },
            ]),
            dropped: Bounded::of(vec![DroppedRoot {
                folder: "plugins".to_owned(),
                file: "pyproject.toml".to_owned(),
                judged: None,
            }]),
            passed_over: Bounded::of(vec![PassedOver {
                file: "tools/pyproject.toml".to_owned(),
                why: Why::Form,
            }]),
        },
        imports: Imports {
            external: External {
                statements: 5,
                packages: Bounded::of(vec![
                    Package {
                        name: "requests".to_owned(),
                        statements: 3,
                        standard_library: false,
                    },
                    Package {
                        name: "yaml".to_owned(),
                        statements: 2,
                        standard_library: false,
                    },
                ]),
            },
            missing: Missing {
                statements: 1,
                names: 2,
            },
        },
        cycles: Cycles {
            count: 2,
            largest: Some(Listed::of(&paths(&[
                "billing/invoice.py",
                "billing/ledger.py",
                "billing/totals.py",
            ]))),
            possible: Possible {
                count: 0,
                largest: None,
            },
        },
        unread: Unread {
            not_admitted: Listed::of(&paths(&["legacy/old.py"])),
            capped: Listed::of(&[]),
            left_out: LeftOut {
                links: Listed::of(&paths(&["venv"])),
                nested: Listed::of(&[]),
                not_text: Listed::of(&[]),
            },
        },
    }
}

/// Returns a package as a profile's line writes one that is not of the standard library: `name`, named by `statements` statements.
pub(super) fn package(name: &str, statements: u64) -> Value {
    serde_json::json!({ "name": name, "statements": statements, "standard_library": false })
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
