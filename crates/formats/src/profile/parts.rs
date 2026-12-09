// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots that a profile was read under, with the stated roots dropped and what was passed over: the part as a reader holds it, its JSON value, and how it is read.
//!
//! `projects.rs` holds the list by project, which is read here among the
//! roots, and `held.rs` what holds across the lists of a part once each
//! is read.

use serde_json::{Map, Value, json};

use super::held;
use super::listed::Bounded;
use super::projects::{Project, by_project};
use super::read::{ProfileError, object, refuse};

/// How a root was found (9.1 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RootSource {
    /// It was given.
    Given,
    /// A project's file states it.
    Stated {
        /// The path of the file that states it.
        file: String,
    },
    /// It was inferred from a project's files.
    Inferred,
}

/// A root that the graph was read under, with how it was found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsedRoot {
    /// The root, the path of a folder from the top, or `.` for the top.
    pub folder: String,
    /// How it was found.
    pub source: RootSource,
}

/// Why a project, or a `pyproject.toml` that founds none, was passed over (9.2 and 9.10 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// Its file is of a form that this version does not read, as these words of what read it say which thing makes it one.
    Form {
        /// The words that say which thing, cut as an output cuts a text.
        detail: String,
    },
    /// Its file is invalid, as these words of what read it say.
    Invalid {
        /// The words that say why, cut as an output cuts a text.
        detail: String,
    },
    /// The `pyproject.toml` stands at a path through a link, where it founds no project (1.75 and 1.76 of `docs/spec/graph.md`).
    Link {
        /// The path at which the tree lists the file whose bytes it holds.
        listed_at: String,
    },
}

impl Why {
    /// The word of a file of a form that is not read.
    pub const FORM: &'static str = "form";
    /// The word of an invalid file.
    pub const INVALID: &'static str = "invalid";
    /// The word of a file at a path through a link.
    pub const LINK: &'static str = "link";
    /// The key under which a file at a path through a link says where the tree lists the file whose bytes it holds.
    pub const LISTED_AT: &'static str = "listed_at";
}

/// A `pyproject.toml` passed over, by its path, with why: a project's, or one at a path through a link, which founds none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassedOver {
    /// The path of the `pyproject.toml`.
    pub file: String,
    /// Why it was passed over.
    pub why: Why,
}

/// A root that a project's file states, dropped: the codebase holds no file at the path judged for it, and the project keeps its other stated roots (9.3 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DroppedRoot {
    /// The root, the path of a folder from the top.
    pub folder: String,
    /// The path of the `pyproject.toml` that states it.
    pub file: String,
    /// The path judged for the root, where it is not the root itself: a path under the root.
    pub judged: Option<String>,
}

/// The roots that the graph was read under, the stated roots dropped, and the projects passed over (section 9 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Roots {
    /// The roots, in the codebase's order (1.7 of `docs/spec/graph.md`).
    pub used: Bounded<UsedRoot>,
    /// The stated roots dropped, in the order of their files' paths and then in the order stated.
    pub dropped: Bounded<DroppedRoot>,
    /// The projects passed over, in the order of their files' paths.
    pub passed_over: Bounded<PassedOver>,
    /// Each project with its own roots, the top first and then in the order of the projects' folders.
    pub by_project: Bounded<Project>,
}

/// Returns `root`, a root that the graph was read under, as a JSON value: its `folder`, its `source`, and its `file` where it is stated.
pub(crate) fn used_value(root: &UsedRoot) -> Value {
    let mut fields = Map::new();
    fields.insert("folder".to_owned(), json!(root.folder));
    let (source, file) = match &root.source {
        RootSource::Given => ("given", None),
        RootSource::Stated { file } => ("stated", Some(file)),
        RootSource::Inferred => ("inferred", None),
    };
    fields.insert("source".to_owned(), json!(source));
    if let Some(file) = file {
        fields.insert("file".to_owned(), json!(file));
    }
    Value::Object(fields)
}

/// Returns `dropped`, a root dropped, as a JSON value: its `folder`, its `file`, and its `judged` where it has one.
pub(super) fn dropped_value(dropped: &DroppedRoot) -> Value {
    let mut fields = Map::new();
    fields.insert("folder".to_owned(), json!(dropped.folder));
    fields.insert("file".to_owned(), json!(dropped.file));
    if let Some(judged) = &dropped.judged {
        fields.insert("judged".to_owned(), json!(judged));
    }
    Value::Object(fields)
}

/// Writes `why` into `fields`: its word under `why`, and beside it its words under `detail`, or, for a file at a path through a link, the path at which the tree lists the file under `listed_at`.
pub(super) fn why_into(fields: &mut Map<String, Value>, why: &Why) {
    let (word, key, said) = match why {
        Why::Form { detail } => (Why::FORM, "detail", detail),
        Why::Invalid { detail } => (Why::INVALID, "detail", detail),
        Why::Link { listed_at } => (Why::LINK, Why::LISTED_AT, listed_at),
    };
    fields.insert("why".to_owned(), json!(word));
    fields.insert(key.to_owned(), json!(said));
}

impl Roots {
    /// Returns the part as a JSON value: `used`, `dropped`, `passed_over` and `by_project`.
    pub(crate) fn value(&self) -> Value {
        let passed_over = self.passed_over.value("projects", |passed| {
            let mut fields = Map::new();
            fields.insert("file".to_owned(), json!(passed.file));
            why_into(&mut fields, &passed.why);
            Value::Object(fields)
        });
        let mut fields = Map::new();
        fields.insert("used".to_owned(), self.used.value("roots", used_value));
        fields.insert(
            "dropped".to_owned(),
            self.dropped.value("roots", dropped_value),
        );
        fields.insert("passed_over".to_owned(), passed_over);
        fields.insert(
            "by_project".to_owned(),
            self.by_project.value("projects", Project::value),
        );
        Value::Object(fields)
    }
}

/// What a bounded list must hold, said once for every reader of one.
const BOUNDED: &str = "`count`, how many items it names, the lesser of `total` and 100; `total`, how many there are; `truncated`, whether `total` is more than `count`; and the items";

/// Returns the items under `key` of `part`, a bounded list, each read by `item`, held together.
pub(crate) fn bounded<T>(
    part: &Map<String, Value>,
    key: &str,
    field: &'static str,
    item: impl Fn(&Map<String, Value>) -> Option<T>,
) -> Result<Bounded<T>, ProfileError> {
    let refused = || refuse(field, BOUNDED);
    let whole = |key: &str| part.get(key).and_then(Value::as_u64).ok_or_else(refused);
    let items = part
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(refused)?
        .iter()
        .map(|each| each.as_object().and_then(&item))
        .collect::<Option<Vec<T>>>()
        .ok_or_else(refused)?;
    let truncated = part
        .get("truncated")
        .and_then(Value::as_bool)
        .ok_or_else(refused)?;
    Bounded::read(whole("count")?, whole("total")?, items)
        .filter(|list| list.truncated() == truncated)
        .ok_or_else(refused)
}

/// Returns what stands at `key` of `fields`: `Ok(None)` where nothing does, `Ok(Some)` with a text that is not empty, and `Err` where anything else does, an empty text, another kind or `null` among it.
pub(super) fn optional(fields: &Map<String, Value>, key: &str) -> Result<Option<String>, ()> {
    fields.get(key).map_or(Ok(None), |value| {
        value
            .as_str()
            .filter(|text| !text.is_empty())
            .map(|text| Some(text.to_owned()))
            .ok_or(())
    })
}

/// Returns the text at `key` of `fields`, where it is a text that is not empty.
pub(super) fn text(fields: &Map<String, Value>, key: &str) -> Option<String> {
    fields
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// Returns whether `judged` is a path under `folder`, both from the folder's top, `.` for the top: each part after the folder's is a name, none empty and none `.` or `..`.
fn under(folder: &str, judged: &str) -> bool {
    let rest = if folder == "." {
        Some(judged)
    } else {
        judged
            .strip_prefix(folder)
            .and_then(|rest| rest.strip_prefix('/'))
    };
    rest.is_some_and(|rest| rest.split('/').all(|part| !matches!(part, "" | "." | "..")))
}

/// Returns the root dropped that `fields` state, with the path judged for it where they give one: none where they lack a folder or a file, or give a path judged that is no text, is empty or is no path under the folder, the folder itself among them.
pub(super) fn dropped_root(fields: &Map<String, Value>) -> Option<DroppedRoot> {
    let folder = text(fields, "folder")?;
    let judged = optional(fields, "judged").ok()?;
    let file = text(fields, "file")?;
    judged
        .as_ref()
        .is_none_or(|judged| under(&folder, judged))
        .then_some(DroppedRoot {
            folder,
            file,
            judged,
        })
}

/// Returns whether no two of `dropped` are one root of one file with one path judged: a root is dropped once for each path judged for it (1.32 of `docs/spec/graph.md`).
pub(super) fn each_once(dropped: &[DroppedRoot]) -> bool {
    dropped
        .iter()
        .enumerate()
        .all(|(place, root)| dropped.iter().skip(place + 1).all(|other| other != root))
}

/// Returns the root that `fields` state, with how it was found: none where they lack a folder, give another source, or give a `file` where the source is not `stated` or none where it is.
pub(crate) fn used_root(fields: &Map<String, Value>) -> Option<UsedRoot> {
    let folder = text(fields, "folder")?;
    let file = optional(fields, "file").ok()?;
    let source = match (fields.get("source").and_then(Value::as_str)?, file) {
        ("given", None) => RootSource::Given,
        ("stated", Some(file)) => RootSource::Stated { file },
        ("inferred", None) => RootSource::Inferred,
        _ => return None,
    };
    Some(UsedRoot { folder, source })
}

/// Returns why `fields` say a `pyproject.toml` was passed over, with what its `why` calls for beside it: none where they give another `why`, lack the `detail` of a `form` or an `invalid` or the `listed_at` of a `link`, or carry the one where the `why` calls for the other.
pub(super) fn why(fields: &Map<String, Value>) -> Option<Why> {
    let detail = fields.get("detail");
    let listed_at = fields.get(Why::LISTED_AT);
    let said = |key: &str| text(fields, key);
    match (
        fields.get("why").and_then(Value::as_str)?,
        detail,
        listed_at,
    ) {
        (Why::FORM, Some(_), None) => Some(Why::Form {
            detail: said("detail")?,
        }),
        (Why::INVALID, Some(_), None) => Some(Why::Invalid {
            detail: said("detail")?,
        }),
        (Why::LINK, None, Some(_)) => Some(Why::Link {
            listed_at: said(Why::LISTED_AT)?,
        }),
        _ => None,
    }
}

/// Returns the roots that `fields` state: those used, each a folder once with its source; the stated roots dropped, each with its file; the projects passed over, each with why, in the order of their files' paths, each once, a file at a path through a link listed at another path than its own; and each project with its own roots, held together with the three.
pub(super) fn roots(fields: &Map<String, Value>) -> Result<Roots, ProfileError> {
    let used = bounded(
        object(fields, "used", "roots.used")?,
        "roots",
        "roots.used",
        used_root,
    )?;
    let once = used.items().iter().enumerate().all(|(place, root)| {
        used.items()
            .iter()
            .skip(place + 1)
            .all(|other| other.folder != root.folder)
    });
    if !once {
        return Err(refuse("roots.used", "roots each named once"));
    }
    let dropped = bounded(
        object(fields, "dropped", "roots.dropped")?,
        "roots",
        "roots.dropped",
        dropped_root,
    )?;
    let in_order = dropped
        .items()
        .windows(2)
        .all(|pair| matches!(pair, [before, after] if before.file <= after.file));
    if !in_order {
        return Err(refuse(
            "roots.dropped",
            "roots dropped in the order of their files' paths",
        ));
    }
    if !each_once(dropped.items()) {
        return Err(refuse(
            "roots.dropped",
            "roots dropped each once for a file and a path judged",
        ));
    }
    let passed_over = bounded(
        object(fields, "passed_over", "roots.passed_over")?,
        "projects",
        "roots.passed_over",
        |passed| {
            Some(PassedOver {
                file: text(passed, "file")?,
                why: why(passed)?,
            })
        },
    )?;
    let ordered = passed_over
        .items()
        .windows(2)
        .all(|pair| matches!(pair, [before, after] if before.file < after.file));
    if !ordered {
        return Err(refuse(
            "roots.passed_over",
            "projects in the order of their files' paths, each once",
        ));
    }
    let elsewhere = |passed: &PassedOver| !matches!(&passed.why, Why::Link { listed_at } if *listed_at == passed.file);
    if !passed_over.items().iter().all(elsewhere) {
        return Err(refuse(
            "roots.passed_over",
            "a `listed_at` that is another path than the `file`, beside a `why` of `link`",
        ));
    }
    let roots = Roots {
        used,
        dropped,
        passed_over,
        by_project: by_project(object(fields, "by_project", "roots.by_project")?)?,
    };
    held::roots(&roots)?;
    Ok(roots)
}
