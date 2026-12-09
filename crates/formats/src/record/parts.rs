// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of the parts that a check writes in a record: the base, the configuration, a rule's counts and what it left undecided, a bounded part, and the head's profile in a few lines.

use serde_json::{Map, Value};

use super::read::{refuse, text};
use crate::profile::{bounded, count, cycles, listed, object, used_root};
use crate::{
    Base, BaseFrom, Configuration, Counts, Files, Lines, Missing, Paid, RecordError, Shown, Split,
    Undecided,
};

/// What a bounded part of a record must hold, said once for each.
const SHOWN_PART: &str = "`count`, how many items it names, the lesser of `total` and 20; `total`, how many there are; `truncated`, whether `total` is more than `count`; and the items";

/// What the head's profile in a few lines must hold.
const LINES: &str = "the head's profile in a few lines: `files`, `roots.used`, `imports.missing`, `cycles`, and `unread`'s `not_admitted`, `capped` and `left_out.environments`, each as a profile holds it";

/// Returns the whole number at `key` of `fields`, which is not negative.
fn whole(fields: &Map<String, Value>, key: &str, field: &'static str) -> Result<u64, RecordError> {
    fields
        .get(key)
        .and_then(Value::as_u64)
        .ok_or(refuse(field, "a whole number that is not negative"))
}

/// Returns the bounded part `part`, whose items stand under `key`, each read by `item`.
pub(super) fn shown<T>(
    part: &Value,
    key: &str,
    field: &'static str,
    item: impl Fn(&Value) -> Result<T, RecordError>,
) -> Result<Shown<T>, RecordError> {
    let refused = || refuse(field, SHOWN_PART);
    let fields = part.as_object().ok_or_else(refused)?;
    let items = fields
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(refused)?
        .iter()
        .map(item)
        .collect::<Result<Vec<T>, RecordError>>()?;
    let truncated = fields
        .get("truncated")
        .and_then(Value::as_bool)
        .ok_or_else(refused)?;
    let number = |key: &str| fields.get(key).and_then(Value::as_u64).ok_or_else(refused);
    Shown::read(number("count")?, number("total")?, items)
        .filter(|shown| shown.truncated() == truncated)
        .ok_or_else(refused)
}

/// Returns the base that `part` states.
pub(super) fn base(part: &Value) -> Result<Base, RecordError> {
    let fields = part.as_object().ok_or(refuse("base", "an object"))?;
    let from = text(fields, "from", "base.from")?;
    let commits = fields
        .get("commits")
        .and_then(Value::as_array)
        .filter(|commits| !commits.is_empty())
        .ok_or(refuse("base.commits", "a list of one text or more"))?
        .iter()
        .map(|commit| {
            commit
                .as_str()
                .filter(|commit| !commit.is_empty())
                .map(str::to_owned)
                .ok_or(refuse("base.commits", "a list of one text or more"))
        })
        .collect::<Result<Vec<String>, RecordError>>()?;
    Ok(Base {
        asked: text(fields, "asked", "base.asked")?,
        from: BaseFrom::named(&from).ok_or(refuse("base.from", "`option` or `default`"))?,
        commits,
        shallow: fields
            .get("shallow")
            .and_then(Value::as_bool)
            .ok_or(refuse("base.shallow", "`true` or `false`"))?,
    })
}

/// Returns the configuration that `part` states.
pub(super) fn configuration(part: &Value) -> Result<Configuration, RecordError> {
    let fields = part
        .as_object()
        .ok_or(refuse("configuration", "an object"))?;
    let table = match fields.get("table") {
        None => None,
        Some(_) => Some(text(fields, "table", "configuration.table")?),
    };
    Ok(Configuration {
        file: text(fields, "file", "configuration.file")?,
        table,
    })
}

/// Returns the split at `key` of `fields`.
fn split(
    fields: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<Split, RecordError> {
    let part = fields
        .get(key)
        .and_then(Value::as_object)
        .ok_or(refuse(field, "an object of `certain` and `possible`"))?;
    Ok(Split {
        certain: whole(part, "certain", field)?,
        possible: whole(part, "possible", field)?,
    })
}

/// Returns the counts of a rule's record, `fields`: none where it carries none of the three, and a refusal where it carries some and not all.
pub(super) fn counts(fields: &Map<String, Value>) -> Result<Option<Counts>, RecordError> {
    let given = ["new", "owed", "paid"].map(|key| fields.contains_key(key));
    match given {
        [false, false, false] => Ok(None),
        [true, true, true] => Ok(Some(Counts {
            new: split(fields, "new", "rules.new")?,
            owed: split(fields, "owed", "rules.owed")?,
            paid: split(fields, "paid", "rules.paid")?,
        })),
        [_, _, _] => Err(refuse(
            "rules.new",
            "given with `owed` and `paid`, or none of the three",
        )),
    }
}

/// Returns what a rule left undecided, as `part` states it.
pub(super) fn undecided(part: &Value) -> Result<Undecided, RecordError> {
    let field = "rules.undecided";
    let fields = part.as_object().ok_or(refuse(field, "an object"))?;
    let installers = fields
        .get("installers")
        .ok_or(refuse("rules.undecided.installers", SHOWN_PART))?;
    Ok(Undecided {
        total: whole(fields, "total", field)?,
        installed: whole(fields, "installed", field)?,
        caught: whole(fields, "caught", field)?,
        in_a_module: whole(fields, "in_a_module", field)?,
        no_module_name: whole(fields, "no_module_name", field)?,
        installers: shown(installers, "files", "rules.undecided.installers", |file| {
            file.as_str()
                .filter(|file| !file.is_empty())
                .map(str::to_owned)
                .ok_or(refuse("rules.undecided.installers", SHOWN_PART))
        })?,
    })
}

/// Returns the head's profile in a few lines, as `part` states it.
pub(super) fn lines(part: &Value) -> Result<Lines, RecordError> {
    let refused = |_| refuse("profile", LINES);
    let fields = part.as_object().ok_or(refuse("profile", LINES))?;
    let files = object(fields, "files", "profile.files").map_err(refused)?;
    let used = object(fields, "roots", "profile.roots")
        .and_then(|roots| object(roots, "used", "profile.roots.used"))
        .map_err(refused)?;
    let missing = object(fields, "imports", "profile.imports")
        .and_then(|imports| object(imports, "missing", "profile.imports.missing"))
        .map_err(refused)?;
    let unread = object(fields, "unread", "profile.unread").map_err(refused)?;
    Ok(Lines {
        files: Files {
            source: count(files, "source", "profile.files.source").map_err(refused)?,
            test: count(files, "test", "profile.files.test").map_err(refused)?,
            through_links: count(files, "through_links", "profile.files.through_links")
                .map_err(refused)?,
        },
        cycles: object(fields, "cycles", "profile.cycles")
            .and_then(cycles)
            .map_err(refused)?,
        missing: Missing {
            statements: count(missing, "statements", "profile.imports.missing").map_err(refused)?,
            names: count(missing, "names", "profile.imports.missing").map_err(refused)?,
        },
        roots: bounded(used, "roots", "profile.roots.used", used_root).map_err(refused)?,
        not_admitted: object(unread, "not_admitted", "profile.unread.not_admitted")
            .and_then(|part| listed(part, "profile.unread.not_admitted"))
            .map_err(refused)?,
        capped: object(unread, "capped", "profile.unread.capped")
            .and_then(|part| listed(part, "profile.unread.capped"))
            .map_err(refused)?,
        environments: object(unread, "left_out", "profile.unread.left_out")
            .and_then(|left| object(left, "environments", "profile.unread.left_out"))
            .and_then(|part| listed(part, "profile.unread.left_out.environments"))
            .map_err(refused)?,
    })
}

/// Returns the breach that `item`, of the list `paid`, names: its code and its fingerprint.
pub(super) fn paid(item: &Value) -> Result<Paid, RecordError> {
    let refused = || {
        refuse(
            "paid",
            "a list of objects, each a `code` and a `fingerprint`",
        )
    };
    let fields = item.as_object().ok_or_else(refused)?;
    let fingerprint = fields
        .get("fingerprint")
        .and_then(Value::as_array)
        .ok_or_else(refused)?
        .iter()
        .map(|name| {
            name.as_str()
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .ok_or_else(refused)
        })
        .collect::<Result<Vec<String>, RecordError>>()?;
    Ok(Paid {
        code: text(fields, "code", "paid.code")?,
        fingerprint,
    })
}
