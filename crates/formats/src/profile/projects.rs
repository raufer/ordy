// SPDX-License-Identifier: MIT OR Apache-2.0
//! The list by project of a profile: each project with the roots that it gave and those that it dropped, as a reader holds it, its JSON value, and how it is read (9.7 to 9.9 of `docs/spec/profile.md`).

use serde_json::{Map, Value, json};

use super::listed::Bounded;
use super::parts::{
    DroppedRoot, RootSource, UsedRoot, Why, bounded, dropped_root, dropped_value, optional,
    used_root, used_value, why, why_into,
};
use super::read::{ProfileError, refuse};

/// The list by project, by its path in a profile.
const FIELD: &str = "roots.by_project";

/// A project of the list by project, with what it gave as the roots were found (9.7 to 9.9 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    /// The path of the project's `pyproject.toml`: none for the top that holds none.
    pub file: Option<String>,
    /// The roots that the project gave, each with the source by which this project found it: those that its file states and that are not dropped, in the order stated, or its one inferred root.
    pub used: Bounded<UsedRoot>,
    /// The roots that its file states and that are dropped, in the order stated.
    pub dropped: Bounded<DroppedRoot>,
    /// Why it was passed over: none where it was not.
    pub why: Option<Why>,
}

impl Project {
    /// Returns the project as a JSON value: its `file` where it has one, `used`, `dropped`, and `why` with `detail` where it was passed over.
    pub(super) fn value(&self) -> Value {
        let mut fields = Map::new();
        if let Some(file) = &self.file {
            fields.insert("file".to_owned(), json!(file));
        }
        fields.insert("used".to_owned(), self.used.value("roots", used_value));
        fields.insert(
            "dropped".to_owned(),
            self.dropped.value("roots", dropped_value),
        );
        if let Some(why) = &self.why {
            why_into(&mut fields, why);
        }
        Value::Object(fields)
    }

    /// Returns the project's folder as the list is ordered by it: none for the top, whether it holds a file or not, and else the path of its file less the file's name.
    fn folder(&self) -> Option<&str> {
        let file = self.file.as_deref()?;
        file.rsplit_once('/').map(|(folder, _)| folder)
    }

    /// Returns whether the project's roots hold together: one at least, each folder once, none `given`, each `stated` one by the project's own file, and an `inferred` one alone, so that they are of one source.
    fn gives(&self) -> bool {
        let roots = self.used.items();
        let own = |root: &UsedRoot| match &root.source {
            RootSource::Given => false,
            RootSource::Stated { file } => self.file.as_ref() == Some(file),
            RootSource::Inferred => self.used.total() == 1,
        };
        let once = roots.iter().enumerate().all(|(place, root)| {
            roots
                .iter()
                .skip(place + 1)
                .all(|other| other.folder != root.folder)
        });
        self.used.total() >= 1 && once && roots.iter().all(own)
    }

    /// Returns whether the project's one root is inferred.
    fn inferred(&self) -> bool {
        matches!(
            self.used.items(),
            [UsedRoot {
                source: RootSource::Inferred,
                ..
            }]
        )
    }

    /// Returns whether the project's roots dropped hold together with it: each stated by the project's own file, and, where its roots are stated, none of a folder that it gives.
    fn drops(&self) -> bool {
        let own = |dropped: &DroppedRoot| self.file.as_ref() == Some(&dropped.file);
        let given = |dropped: &DroppedRoot| {
            self.used
                .items()
                .iter()
                .any(|root| root.folder == dropped.folder)
        };
        self.dropped
            .items()
            .iter()
            .all(|dropped| own(dropped) && (self.inferred() || !given(dropped)))
    }

    /// Returns whether what the project carries of being passed over holds together: no `why` where it has no file, and, where it carries one, its one inferred root and no root dropped.
    fn passed(&self) -> bool {
        self.why
            .as_ref()
            .is_none_or(|_| self.file.is_some() && self.inferred() && self.dropped.total() == 0)
    }
}

/// Returns the project that `fields` state: none where its `file` is no text or is empty, where `used` or `dropped` is no list that holds together, each of its items a root or a root dropped as the flat lists read one, where `why` is another word or lacks its `detail`, or where a `detail` stands with no `why`.
fn project(fields: &Map<String, Value>) -> Option<Project> {
    let file = optional(fields, "file").ok()?;
    let used = bounded(fields.get("used")?.as_object()?, "roots", FIELD, used_root).ok()?;
    let dropped = bounded(
        fields.get("dropped")?.as_object()?,
        "roots",
        FIELD,
        dropped_root,
    )
    .ok()?;
    let why = match (fields.get("why"), fields.get("detail")) {
        (None, None) => None,
        (Some(_), _) => Some(why(fields)?),
        (None, Some(_)) => return None,
    };
    Some(Project {
        file,
        used,
        dropped,
        why,
    })
}

/// Returns the list by project that `part` states, held together by itself: its projects each once, the top first and then in the order of their folders' paths, only the first without a `file`; and each project with roots, roots dropped and a `why` that hold together with it.
pub(super) fn by_project(part: &Map<String, Value>) -> Result<Bounded<Project>, ProfileError> {
    let projects = bounded(part, "projects", FIELD, project)?;
    let ordered = projects
        .items()
        .windows(2)
        .all(|pair| matches!(pair, [before, after] if before.folder() < after.folder()));
    // A project with no file has no folder, as the top's has none: so the strict order leaves one of them at most, and it is first.
    if !ordered {
        return Err(refuse(
            FIELD,
            "projects each once, the top first and then in the order of their folders' paths, only the first without a `file`",
        ));
    }
    if !projects.items().iter().all(Project::gives) {
        return Err(refuse(
            FIELD,
            "projects that each give one root or more, each once, none `given`, each `stated` by the project's own `file`, and an `inferred` one alone",
        ));
    }
    if !projects.items().iter().all(Project::drops) {
        return Err(refuse(
            FIELD,
            "projects whose roots dropped are each stated by the project's own `file`, none of a folder that the project gives as `stated`",
        ));
    }
    if !projects.items().iter().all(Project::passed) {
        return Err(refuse(
            FIELD,
            "projects that carry `why` only with a `file`, their one `inferred` root and no root dropped",
        ));
    }
    Ok(projects)
}
