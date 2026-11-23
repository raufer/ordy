// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a profile: it ignores a field that it does not know, and refuses a version that it does not know and a profile that does not hold together.

use std::fmt;

use serde_json::{Map, Value};

use super::listed::Listed;
use super::result::{Cycles, Files, PROFILE_VERSION, Profile, Revision, Unread, WHEN};
use crate::version::reads_as;

/// Why a value was not read as a profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileError {
    /// The value is JSON and not an object.
    NotAnObject,
    /// The profile's `format_version` is not the one this reader reads; it holds what the profile gave, as JSON, or `nothing`.
    UnknownVersion(String),
    /// A field is missing, or does not hold what the format gives it.
    Field {
        /// The field, by its path in the profile.
        field: &'static str,
        /// What the reader expected there, in plain words.
        expected: &'static str,
    },
}

impl fmt::Display for ProfileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnObject => write!(
                formatter,
                "The value is JSON and not an object. Give the reader the `result` of `profile`."
            ),
            Self::UnknownVersion(found) => write!(
                formatter,
                "The profile states `format_version` {found}, and this reader reads version {PROFILE_VERSION}. Read the profile with a reader of its own version."
            ),
            Self::Field { field, expected } => write!(
                formatter,
                "The profile's `{field}` is not {expected}. Give the reader a profile of version {PROFILE_VERSION}."
            ),
        }
    }
}

impl std::error::Error for ProfileError {}

/// Returns the refusal of the field at `field`, where the reader expected `expected`.
const fn refuse(field: &'static str, expected: &'static str) -> ProfileError {
    ProfileError::Field { field, expected }
}

/// Returns the object at `key` of `fields`.
fn object<'v>(
    fields: &'v Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<&'v Map<String, Value>, ProfileError> {
    fields
        .get(key)
        .and_then(Value::as_object)
        .ok_or(refuse(field, "an object"))
}

/// Returns the whole number at `key` of `fields`, which is not negative.
fn count(fields: &Map<String, Value>, key: &str, field: &'static str) -> Result<u64, ProfileError> {
    fields
        .get(key)
        .and_then(Value::as_u64)
        .ok_or(refuse(field, "a whole number that is not negative"))
}

/// Returns the files that `part` names, with how many it counts under `counted`, held to its own `truncated`.
fn listed(
    part: &Map<String, Value>,
    counted: &str,
    field: &'static str,
) -> Result<Listed, ProfileError> {
    let expected = "how many files there are, `files` with the paths of the first 100 of them at most, and `truncated`, which says whether there are more";
    let refused = || refuse(field, expected);
    let total = part
        .get(counted)
        .and_then(Value::as_u64)
        .ok_or_else(refused)?;
    let files = part
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(refused)?
        .iter()
        .map(|path| path.as_str().map(str::to_owned))
        .collect::<Option<Vec<String>>>()
        .filter(|paths| paths.iter().all(|path| !path.is_empty()))
        .ok_or_else(refused)?;
    let truncated = part
        .get("truncated")
        .and_then(Value::as_bool)
        .ok_or_else(refused)?;
    Listed::read(total, files)
        .filter(|listed| listed.truncated() == truncated)
        .ok_or_else(refused)
}

/// Returns which state of the files `fields` say was read: the one whose key the object under `revision` holds, and it alone.
fn revision(fields: &Map<String, Value>) -> Result<Revision, ProfileError> {
    let expected = "one object whose one key is `working`, with an object, or `fixed`, with an object whose `id` is a text that is not empty";
    let refused = || refuse("revision", expected);
    let stated = fields
        .get("revision")
        .and_then(Value::as_object)
        .ok_or_else(refused)?;
    let fixed = stated.get(Revision::FIXED);
    let working = stated.get(Revision::WORKING);
    match (fixed, working) {
        (Some(Value::Object(fixed)), None) => fixed
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .map(|id| Revision::Fixed { id: id.to_owned() })
            .ok_or_else(refused),
        (None, Some(Value::Object(_))) => Ok(Revision::Working),
        (None | Some(_), None | Some(_)) => Err(refused()),
    }
}

/// Returns the cycles that `fields` state: the point, how many, and the largest exactly when there is one.
fn cycles(fields: &Map<String, Value>) -> Result<Cycles, ProfileError> {
    if fields.get("when").and_then(Value::as_str) != Some(WHEN) {
        return Err(refuse("cycles.when", "`at-import`"));
    }
    let count = count(fields, "count", "cycles.count")?;
    let expected =
        "an object when `cycles.count` is 1 or more, of 2 files or more, and absent when it is 0";
    let largest = match (fields.get("largest"), count) {
        (None, 0) => None,
        (Some(Value::Object(part)), 1..) => Some(
            listed(part, "size", "cycles.largest")
                .ok()
                .filter(|largest| largest.total() >= 2)
                .ok_or(refuse("cycles.largest", expected))?,
        ),
        (None | Some(_), _) => return Err(refuse("cycles.largest", expected)),
    };
    Ok(Cycles { count, largest })
}

impl Profile {
    /// Reads `result`, the result of `profile`, as a profile.
    ///
    /// A field that this version does not know is ignored, wherever it
    /// stands, so that a later writer can add one.
    ///
    /// # Errors
    ///
    /// [`ProfileError::NotAnObject`] for a value that is no object;
    /// [`ProfileError::UnknownVersion`], before any other field is read,
    /// when `format_version` is not [`PROFILE_VERSION`] in its plain
    /// spelling; [`ProfileError::Field`] for the first field that is
    /// missing or does not hold what the page gives it.
    pub fn read(result: &Value) -> Result<Self, ProfileError> {
        let fields = result.as_object().ok_or(ProfileError::NotAnObject)?;
        let version = fields.get("format_version");
        if !reads_as(version, PROFILE_VERSION) {
            return Err(ProfileError::UnknownVersion(
                version.map_or_else(|| "nothing".to_owned(), Value::to_string),
            ));
        }
        let producer = fields
            .get("producer")
            .and_then(Value::as_str)
            .filter(|producer| !producer.is_empty())
            .ok_or(refuse("producer", "a text that is not empty"))?;
        let revision = revision(fields)?;
        let files = object(fields, "files", "files")?;
        let unread = object(fields, "unread", "unread")?;
        Ok(Self {
            producer: producer.to_owned(),
            revision,
            files: Files {
                source: count(files, "source", "files.source")?,
                test: count(files, "test", "files.test")?,
            },
            cycles: cycles(object(fields, "cycles", "cycles")?)?,
            unread: Unread {
                not_admitted: listed(
                    object(unread, "not_admitted", "unread.not_admitted")?,
                    "count",
                    "unread.not_admitted",
                )?,
                capped: listed(
                    object(unread, "capped", "unread.capped")?,
                    "count",
                    "unread.capped",
                )?,
                missing_imports: count(unread, "missing_imports", "unread.missing_imports")?,
            },
        })
    }
}
