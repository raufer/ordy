// SPDX-License-Identifier: MIT OR Apache-2.0
//! The actions that a workflow held by the credentials' lists may use, each
//! by its full commit, and the one form of `with` that each takes.

use serde_json::Value;

/// The checkout, by its full commit, which a step uses with
/// `persist-credentials: false` alone.
pub(crate) const CHECKOUT: &str = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1";

/// The action that keeps an artefact with the run, by its full commit: a
/// step uses it with `name`, `path`, `retention-days: 1` and
/// `if-no-files-found: error`, and nothing else.
pub(crate) const UPLOAD: &str = "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9";

/// The action that fetches an artefact of the run, by its full commit: a
/// step uses it with `artifact-ids` and `path`, and nothing else.
pub(crate) const DOWNLOAD: &str =
    "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333";

/// Returns whether `with` is the one form that the list gives `action`:
/// exactly `persist-credentials: false` for the checkout; `name` and `path`
/// as texts, `retention-days: 1` and `if-no-files-found: error` for keeping
/// an artefact; and `artifact-ids` and `path` as texts for fetching one.
pub(crate) fn fits(action: &str, with: Option<&Value>) -> bool {
    let Some(with) = with.and_then(Value::as_object) else {
        return false;
    };
    let mut keys: Vec<&str> = with.keys().map(String::as_str).collect();
    keys.sort_unstable();
    let text = |key: &str| with.get(key).is_some_and(Value::is_string);
    match action {
        CHECKOUT => {
            with.get("persist-credentials") == Some(&Value::Bool(false))
                && keys == ["persist-credentials"]
        }
        UPLOAD => {
            keys == ["if-no-files-found", "name", "path", "retention-days"]
                && text("name")
                && text("path")
                && with.get("retention-days") == Some(&Value::from(1))
                && with.get("if-no-files-found") == Some(&Value::from("error"))
        }
        DOWNLOAD => keys == ["artifact-ids", "path"] && text("artifact-ids") && text("path"),
        _ => false,
    }
}
