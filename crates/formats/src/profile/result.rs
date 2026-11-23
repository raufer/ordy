// SPDX-License-Identifier: MIT OR Apache-2.0
//! A profile and its parts, as a reader holds them, and the JSON value that a line carries.

use serde_json::{Map, Value, json};

use super::listed::Listed;

/// The version of the profile's format, which every profile carries as `format_version`.
///
/// It is also the number in the name of the profile's committed schema.
/// Adding a field never raises it; a change that an older reader would
/// misread does.
pub const PROFILE_VERSION: u32 = 0;

/// The point up to which a profile's cycles follow the edges, as a profile spells it under `when`.
pub const WHEN: &str = "at-import";

/// What `profile` returns: how many files of each kind the graph holds, its cycles at import, and what was not read.
///
/// # Examples
///
/// ```
/// use ordy_formats::{Cycles, Files, Listed, Profile, Unread};
///
/// let profile = Profile {
///     files: Files { source: 2, test: 1 },
///     cycles: Cycles { count: 0, largest: None },
///     unread: Unread {
///         not_admitted: Listed::of(&["legacy.py".to_owned()]),
///         capped: Listed::of(&[]),
///         missing_imports: 4,
///     },
/// };
///
/// assert_eq!(
///     profile.value().to_string(),
///     r#"{"format_version":0,"files":{"source":2,"test":1},"cycles":{"when":"at-import","count":0},"unread":{"not_admitted":{"count":1,"files":["legacy.py"],"truncated":false},"capped":{"count":0,"files":[],"truncated":false},"missing_imports":4}}"#
/// );
/// assert_eq!(Profile::read(&profile.value()), Ok(profile));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    /// How many files of each kind the graph holds.
    pub files: Files,
    /// The graph's cycles at import.
    pub cycles: Cycles,
    /// What was not read, so that no count is taken for more than it is.
    pub unread: Unread,
}

/// How many files of each kind a graph holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Files {
    /// How many source files.
    pub source: u64,
    /// How many test files.
    pub test: u64,
}

/// A graph's cycles at import: how many there are, and the largest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cycles {
    /// How many cycles the graph holds.
    pub count: u64,
    /// The files of the largest cycle; none when the graph holds no cycle.
    pub largest: Option<Listed>,
}

/// What a profile did not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    /// The files that the grammar does not admit.
    pub not_admitted: Listed,
    /// The files whose reading stopped at a cap.
    pub capped: Listed,
    /// How many import statements name something that does not exist.
    pub missing_imports: u64,
}

impl Profile {
    /// Returns the profile as a JSON value, its fields in the page's order: the `result` of `profile`.
    #[must_use]
    pub fn value(&self) -> Value {
        let mut cycles = Map::new();
        cycles.insert("when".to_owned(), json!(WHEN));
        cycles.insert("count".to_owned(), json!(self.cycles.count));
        if let Some(largest) = &self.cycles.largest {
            cycles.insert("largest".to_owned(), largest.value("size"));
        }
        let mut unread = Map::new();
        unread.insert(
            "not_admitted".to_owned(),
            self.unread.not_admitted.value("count"),
        );
        unread.insert("capped".to_owned(), self.unread.capped.value("count"));
        unread.insert(
            "missing_imports".to_owned(),
            json!(self.unread.missing_imports),
        );
        let mut fields = Map::new();
        fields.insert("format_version".to_owned(), json!(PROFILE_VERSION));
        fields.insert(
            "files".to_owned(),
            json!({ "source": self.files.source, "test": self.files.test }),
        );
        fields.insert("cycles".to_owned(), Value::Object(cycles));
        fields.insert("unread".to_owned(), Value::Object(unread));
        Value::Object(fields)
    }
}
