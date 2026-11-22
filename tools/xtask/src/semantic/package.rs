// SPDX-License-Identifier: MIT OR Apache-2.0
//! The pin of perch, which `cargo xtask doctor` holds by reading files: it
//! fetches nothing, and starts no program but `node --version`.
//!
//! perch is a package of the npm registry. It runs on other packages, and
//! on parsers that its parser pack fetches from a release of its own. So
//! its pin is four things that agree:
//!
//! - `perch` under `[package.metadata.pins]` of this crate's manifest: the
//!   version;
//! - `perch/package.json` in this crate's folder, which names perch at
//!   exactly that version;
//! - `perch/package-lock.json`, which npm writes for it: every package that
//!   perch runs on, each fixed by its integrity;
//! - `perch/parsers.json`, in the parser pack's own form: the address and
//!   the SHA-256 of the pack's bundle of parsers for each platform, for the
//!   version of the pack that the lock holds, and the languages taken out
//!   of it, [`LANGUAGES`].
//!
//! [`agree`] says where they do not, each a finding of `PIN-001` at its
//! file's line, and [`held`] adds the Node in use, held to the oldest that
//! the lock says perch runs on. What installs from these files is
//! [`super::install`], the command's own first step.
//!
//! Not judged: that the lock is whole for `package.json`, which npm itself
//! refuses to install from otherwise.

use serde_json::Value;

use crate::context::Context;
use crate::doctor::{LINT, line_of, version};
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::json;
use crate::semantic::answers::digest;
use crate::semantic::perch::{PACKAGE, TOOL};
use crate::system::{Invocation, RunError, System};

/// The folder of the three files, in this crate's folder.
pub const FOLDER: &str = "perch";

/// The parser pack, as the lock names it.
pub const PACK: &str = "@xberg-io/tree-sitter-language-pack";

/// The languages whose parsers are taken out of the pack's bundle: those
/// that a rule of methods or of tests is asked of.
pub const LANGUAGES: [&str; 2] = ["python", "rust"];

/// The table of the manifest that holds the pin.
const PINS: &str = "[package.metadata.pins]";

/// What mends a pin whose parts do not agree.
const MEND: &str = "Set the pin and `@lakeday/perch` in `package.json` to one version, write the lock again with `npm install --package-lock-only --ignore-scripts` in the folder of `package.json`, and set `parsers.json` to the version and the digests of the release of the parser pack that the lock holds.";

/// Holds one file of the pin: its path from the root, and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// The path, from the repository's root.
    pub path: String,
    /// The text.
    pub text: String,
}

/// Holds the three files of the pin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files {
    /// `package.json`: perch, at its version.
    pub package: File,
    /// `package-lock.json`: every package, with its integrity.
    pub lock: File,
    /// `parsers.json`: the parsers' bundles, with their digests.
    pub parsers: File,
}

impl Files {
    /// Reads the three files of the repository that `context` describes.
    ///
    /// # Errors
    ///
    /// Returns a failure of `xtask` that names the first file that cannot
    /// be read.
    pub fn read(context: &Context, system: &dyn System) -> Result<Self, ToolFailure> {
        let file = |name: &str| {
            let path = format!("{}/{FOLDER}/{name}", context.home);
            match system.read(&context.root.join(&path)) {
                Ok(text) => Ok(File { path, text }),
                Err(why) => Err(ToolFailure::new(
                    "xtask",
                    &format!("`{path}`, a file of the pin of `{TOOL}`, cannot be read: {why}"),
                    "Restore the file as the repository holds it.",
                )),
            }
        };
        Ok(Self {
            package: file("package.json")?,
            lock: file("package-lock.json")?,
            parsers: file("parsers.json")?,
        })
    }

    /// Returns a digest of the three texts: what an install is named for.
    #[must_use]
    pub fn digest(&self) -> String {
        digest(&[&self.package.text, &self.lock.text, &self.parsers.text])
    }
}

/// Returns what is not as the pin of perch asks: its parts where they do
/// not agree, and the Node in use. `manifest` is this crate's manifest,
/// from the root, and `text` its text.
#[must_use]
pub fn held(context: &Context, system: &dyn System, manifest: &str, text: &str) -> Outcome {
    let Some(pin) = context.pin(TOOL) else {
        return Outcome::found(vec![Finding::new(
            LINT,
            manifest,
            line_of(text, PINS, None),
            &format!("The tool `{TOOL}` has no pin."),
            &format!(
                "Add `{TOOL} = \"<version>\"` under `{PINS}` in `{manifest}`, with the version that `{FOLDER}/package.json` names."
            ),
        )]);
    };
    let files = match Files::read(context, system) {
        Ok(files) => files,
        Err(failure) => return Outcome::failed(failure),
    };
    let mut outcome = Outcome::found(agree(pin, &files));
    match oldest_node(&files.lock.text) {
        Node::Unstated => {}
        Node::From(oldest) => outcome.absorb(node_in_use(context, system, oldest, &files.lock)),
        Node::Unread(range) => outcome.findings.push(found(
            &files.lock,
            &format!("node_modules/{PACKAGE}\""),
            &format!(
                "The lock says that `{TOOL}` runs on Node `{range}`, a range that `doctor` does not read, so the Node in use is held to nothing."
            ),
        )),
    }
    outcome
}

/// The line of `text` that first holds `needle`, counted from 1; 1 when
/// none does.
fn line_holding(text: &str, needle: &str) -> u32 {
    let at = text.lines().position(|line| line.contains(needle));
    u32::try_from(at.map_or(1, |at| at + 1)).unwrap_or(u32::MAX)
}

/// The entry of the package `name` in a lock.
fn locked<'l>(lock: &'l Value, name: &str) -> Option<&'l Value> {
    lock.get("packages")?.get(format!("node_modules/{name}"))
}

/// A finding of the pin in `file`, at the line that first holds `needle`.
fn found(file: &File, needle: &str, message: &str) -> Finding {
    Finding::new(
        LINT,
        &file.path,
        line_holding(&file.text, needle),
        message,
        MEND,
    )
}

/// Returns a finding for each place where the pin, `package.json`, the
/// lock and the parsers' manifest do not agree, in the order of the files.
#[must_use]
pub fn agree(pin: &str, files: &Files) -> Vec<Finding> {
    let read = |file: &File| json::read(&file.text);
    let (Ok(package), Ok(lock), Ok(parsers)) = (
        read(&files.package),
        read(&files.lock),
        read(&files.parsers),
    ) else {
        return [&files.package, &files.lock, &files.parsers]
            .into_iter()
            .filter_map(|file| {
                let why = read(file).err()?;
                Some(found(
                    file,
                    "\u{0}",
                    &format!("The file cannot be read: {why}"),
                ))
            })
            .collect();
    };
    let text = |value: Option<&Value>| value.and_then(Value::as_str).map(str::to_owned);
    let mut findings = Vec::new();
    let named = text(package.get("dependencies").and_then(|all| all.get(PACKAGE)));
    if named.as_deref() != Some(pin) {
        let named = named.unwrap_or_else(|| "no version".to_owned());
        findings.push(found(
            &files.package,
            PACKAGE,
            &format!("The file names `{PACKAGE}` at {named}, and the pin is {pin}."),
        ));
    }
    let at = text(locked(&lock, PACKAGE).and_then(|entry| entry.get("version")));
    if at.as_deref() != Some(pin) {
        let at = at.unwrap_or_else(|| "no version".to_owned());
        findings.push(found(
            &files.lock,
            &format!("node_modules/{PACKAGE}\""),
            &format!("The lock holds `{PACKAGE}` at {at}, and the pin is {pin}."),
        ));
    }
    let packages = lock.get("packages").and_then(Value::as_object);
    for (name, entry) in packages.into_iter().flatten() {
        let fixed = text(entry.get("integrity")).is_some_and(|sum| sum.starts_with("sha512-"));
        if !name.is_empty() && !fixed {
            findings.push(found(
                &files.lock,
                &format!("\"{name}\""),
                &format!("The lock fixes `{name}` by no SHA-512 integrity."),
            ));
        }
    }
    findings.extend(parsers_agree(&lock, &parsers, &files.parsers));
    findings
}

/// Returns a finding for each place where the parsers' manifest is not of
/// the parser pack that the lock holds, or fixes a platform's bundle by no
/// digest.
fn parsers_agree(lock: &Value, parsers: &Value, file: &File) -> Vec<Finding> {
    let pack = locked(lock, PACK)
        .and_then(|entry| entry.get("version"))
        .and_then(Value::as_str)
        .unwrap_or("no version");
    let of = parsers
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("no version");
    let mut findings = Vec::new();
    if of != pack {
        findings.push(found(
            file,
            "\"version\"",
            &format!(
                "The parsers' manifest is of version {of}, and the lock holds `{PACK}` at {pack}."
            ),
        ));
    }
    let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
    let platforms = parsers.get("platforms").and_then(Value::as_object);
    if platforms.is_none_or(serde_json::Map::is_empty) {
        findings.push(found(
            file,
            "\"platforms\"",
            "The parsers' manifest states no platform.",
        ));
    }
    for (name, entry) in platforms.into_iter().flatten() {
        let sum = entry.get("sha256").and_then(Value::as_str);
        if !sum.is_some_and(|sum| sum.len() == 64 && sum.chars().all(hex)) {
            findings.push(found(
                file,
                &format!("\"{name}\""),
                &format!(
                    "The parsers' manifest fixes the bundle of `{name}` by no SHA-256 of 64 hexadecimal digits in small letters."
                ),
            ));
        }
    }
    findings
}

/// Names what the lock says of the Node that perch runs on.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Node {
    /// Nothing: perch's entry states no range.
    Unstated,
    /// This major version or a later one: a range of the form `>=22`.
    From(u32),
    /// A range of another form, which this reader does not read.
    Unread(String),
}

/// Returns what the lock says of the Node that perch runs on: the `node`
/// of the `engines` in perch's own entry.
fn oldest_node(lock: &str) -> Node {
    // A lock that is not JSON is `agree`'s finding; here it states no Node.
    let stated = serde_json::from_str::<Value>(lock).ok().and_then(|lock| {
        let range = locked(&lock, PACKAGE)?.get("engines")?.get("node")?;
        range.as_str().map(str::to_owned)
    });
    let Some(range) = stated else {
        return Node::Unstated;
    };
    let major = range
        .trim()
        .strip_prefix(">=")
        .and_then(|number| number.trim().split('.').next()?.parse().ok());
    major.map_or(Node::Unread(range), Node::From)
}

/// Holds the Node in use to `oldest`, the oldest major version that the
/// lock says perch runs on.
fn node_in_use(context: &Context, system: &dyn System, oldest: u32, lock: &File) -> Outcome {
    let install =
        format!("Install Node {oldest} or a later one, and put `node` and `npm` on `PATH`.");
    let asks = Invocation::new("node", &["--version"], &context.root);
    let failed = |message: String| Outcome::failed(ToolFailure::new("node", &message, &install));
    let said = match system.run(&asks) {
        Ok(output) if output.succeeded() => output.stdout,
        Ok(output) => {
            return failed(format!(
                "`{}` failed. It printed: {}",
                asks.shown(),
                output.last_words()
            ));
        }
        Err(RunError::NotFound) => {
            return failed("The program `node` was not found on `PATH`.".to_owned());
        }
        Err(RunError::Refused(why)) => {
            return failed(format!("The program `node` could not start: {why}"));
        }
    };
    let Some(in_use) = version(&said) else {
        return failed(format!(
            "`{}` reported no version. It printed: {}",
            asks.shown(),
            said.trim()
        ));
    };
    let major = in_use
        .split('.')
        .next()
        .and_then(|major| major.parse::<u32>().ok());
    if major.is_some_and(|major| major >= oldest) {
        return Outcome::default();
    }
    Outcome::found(vec![Finding::new(
        LINT,
        &lock.path,
        line_holding(&lock.text, &format!("node_modules/{PACKAGE}\"")),
        &format!(
            "`{}` reports {in_use}, and the lock says that `{TOOL}` runs on Node {oldest} or a later one.",
            asks.shown()
        ),
        &install,
    )])
}

#[cfg(test)]
mod tests;
