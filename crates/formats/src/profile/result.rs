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

/// Which state of the files a profile read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Revision {
    /// A revision that a history holds, by the id that the history gives it.
    Fixed {
        /// The revision's id.
        id: String,
    },
    /// The files as they stand in a folder: nothing names that state.
    Working,
}

impl Revision {
    /// The key of a revision that a history holds.
    pub const FIXED: &'static str = "fixed";
    /// The key of the files as they stand in a folder.
    pub const WORKING: &'static str = "working";

    /// Returns the revision as a JSON value: one object whose one key names which state it is.
    pub(crate) fn value(&self) -> Value {
        match self {
            Self::Fixed { id } => json!({ Self::FIXED: { "id": id } }),
            Self::Working => json!({ Self::WORKING: {} }),
        }
    }
}

/// What `profile` returns: what wrote it and which state of the files it read, how many files of each kind the graph holds, its cycles at import, and what was not read.
///
/// # Examples
///
/// ```
/// use ordy_formats::{Cycles, Files, LeftOut, Listed, Profile, Revision, Unread};
///
/// let profile = Profile {
///     producer: "ordy 0.1.0".to_owned(),
///     revision: Revision::Working,
///     files: Files { source: 2, test: 1 },
///     cycles: Cycles { count: 0, largest: None },
///     unread: Unread {
///         not_admitted: Listed::of(&["legacy.py".to_owned()]),
///         capped: Listed::of(&[]),
///         missing_imports: 4,
///         left_out: LeftOut {
///             links: Listed::of(&["venv".to_owned()]),
///             nested: Listed::of(&[]),
///             not_text: Listed::of(&[]),
///         },
///         stated_roots: Listed::of(&["pyproject.toml".to_owned()]),
///     },
/// };
///
/// assert_eq!(
///     profile.value().to_string(),
///     r#"{"format_version":0,"producer":"ordy 0.1.0","revision":{"working":{}},"files":{"source":2,"test":1},"cycles":{"when":"at-import","count":0},"unread":{"not_admitted":{"count":1,"total":1,"truncated":false,"files":["legacy.py"]},"capped":{"count":0,"total":0,"truncated":false,"files":[]},"missing_imports":4,"left_out":{"links":{"count":1,"total":1,"truncated":false,"files":["venv"]},"nested":{"count":0,"total":0,"truncated":false,"files":[]},"not_text":{"count":0,"total":0,"truncated":false,"files":[]}},"stated_roots":{"count":1,"total":1,"truncated":false,"files":["pyproject.toml"]}}}"#
/// );
/// assert_eq!(Profile::read(&profile.value()), Ok(profile));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    /// What wrote the profile: the program's name and its version, one space apart.
    pub producer: String,
    /// Which state of the files was read.
    pub revision: Revision,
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
    /// The files of which a part was left out at a cap.
    pub capped: Listed,
    /// How many missing imports the codebase as read keeps, one for each file, name and hop word (5.4 of `docs/spec/profile.md`).
    pub missing_imports: u64,
    /// What the tree holds and the codebase leaves out.
    pub left_out: LeftOut,
    /// The `pyproject.toml` of each project, whose statement of the project's roots was not read, so that each project's root was inferred.
    pub stated_roots: Listed,
}

/// What a tree holds and its codebase leaves out, each entry by its written path: its links, its nested trees, and its files whose name ends in `.py` and whose path is no text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    /// The links, which are not read through.
    pub links: Listed,
    /// The nested trees, which are not entered.
    pub nested: Listed,
    /// The files whose name ends in `.py` and whose path is no text.
    pub not_text: Listed,
}

impl LeftOut {
    /// Returns what was left out as a JSON value: `links`, `nested` and `not_text`, each a list.
    pub(crate) fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("links".to_owned(), self.links.value());
        fields.insert("nested".to_owned(), self.nested.value());
        fields.insert("not_text".to_owned(), self.not_text.value());
        Value::Object(fields)
    }
}

impl Profile {
    /// Returns the profile as a JSON value, its fields in the page's order: the `result` of `profile`.
    #[must_use]
    pub fn value(&self) -> Value {
        let mut cycles = Map::new();
        cycles.insert("when".to_owned(), json!(WHEN));
        cycles.insert("count".to_owned(), json!(self.cycles.count));
        if let Some(largest) = &self.cycles.largest {
            cycles.insert("largest".to_owned(), largest.value());
        }
        let mut unread = Map::new();
        unread.insert("not_admitted".to_owned(), self.unread.not_admitted.value());
        unread.insert("capped".to_owned(), self.unread.capped.value());
        unread.insert(
            "missing_imports".to_owned(),
            json!(self.unread.missing_imports),
        );
        unread.insert("left_out".to_owned(), self.unread.left_out.value());
        unread.insert("stated_roots".to_owned(), self.unread.stated_roots.value());
        let mut fields = Map::new();
        fields.insert("format_version".to_owned(), json!(PROFILE_VERSION));
        fields.insert("producer".to_owned(), json!(self.producer));
        fields.insert("revision".to_owned(), self.revision.value());
        fields.insert(
            "files".to_owned(),
            json!({ "source": self.files.source, "test": self.files.test }),
        );
        fields.insert("cycles".to_owned(), Value::Object(cycles));
        fields.insert("unread".to_owned(), Value::Object(unread));
        Value::Object(fields)
    }
}
