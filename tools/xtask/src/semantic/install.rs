// SPDX-License-Identifier: MIT OR Apache-2.0
//! Installs perch from its lock, once for the lock's contents, into a
//! folder under the target directory: the command's own first step, taken
//! only when a question is owed.
//!
//! The folder is named for a digest of the three files of the pin
//! ([`super::package`]), and holds a copy of each. Two programs fill it:
//!
//! 1. `npm ci --ignore-scripts`, which installs exactly what the lock
//!    holds, each package checked against its integrity, and runs no
//!    script of any package;
//! 2. Node, with one line that has the parser pack take the parsers of
//!    [`LANGUAGES`] out of its bundle for this platform. The pack is given
//!    the copy of `parsers.json` as its manifest, so the bundle it fetches
//!    is the one whose SHA-256 that file states, and no other.
//!
//! Then a file, [`MARKER`], says that the install is whole, and a later run
//! starts neither program. An install whose perch is not at the pin is
//! refused. Each failure is a failed tool of the command, exit `2`.
//!
//! perch is started from the folder, and every scan is [`sealed`]: the
//! pack reads its parsers from the folder and its manifest from the copy,
//! so that a scan resolves nothing, and a language that the manifest does
//! not name is refused by the pack itself.
//!
//! [`sealed`]: Installed::sealed

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::finding::ToolFailure;
use crate::semantic::package::{Files, LANGUAGES};
use crate::semantic::perch::{PACKAGE, TOOL};
use crate::system::{Invocation, Output, RunError, System};

/// The file of an install's folder that says the install is whole.
pub const MARKER: &str = "installed";

/// The variable that tells the parser pack where its parsers are kept.
pub const CACHE: &str = "TREE_SITTER_LANGUAGE_PACK_CACHE_DIR";

/// The variable that tells the parser pack where its manifest is.
pub const MANIFEST: &str = "TREE_SITTER_LANGUAGE_PACK_MANIFEST_URL";

/// The program that Node runs for the parsers: it has the pack take the
/// languages named after it out of the bundle, and fails, with one line
/// that says why, when the pack refuses or one of them is not there
/// afterwards.
const PARSERS: &str = "const pack=require('@xberg-io/tree-sitter-language-pack');const want=process.argv.slice(1);try{pack.download(want);const have=pack.downloadedLanguages();const lacking=want.filter(name=>!have.includes(name));if(lacking.length)throw new Error('no parser of '+lacking.join(', ')+' is there after the download')}catch(error){console.error(String(error.message||error));process.exit(1)}";

/// What to do about an install that failed.
const AGAIN: &str = "Run `cargo xtask doctor` to see that the pin's files agree and that Node is there; then run the command again. With no network, npm installs only what its own cache holds.";

/// Holds where perch is installed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    folder: PathBuf,
}

impl Installed {
    /// Returns the program to start: perch, as npm links it in the install.
    #[must_use]
    pub fn program(&self) -> PathBuf {
        self.folder.join("node_modules").join(".bin").join(TOOL)
    }

    /// Returns `invocation` with the parser pack kept to the install: its
    /// parsers are read from the install's folder, and its manifest is the
    /// folder's copy of `parsers.json`.
    #[must_use]
    pub fn sealed(&self, invocation: Invocation) -> Invocation {
        let manifest = format!("file://{}", self.folder.join("parsers.json").display());
        invocation
            .with_env(CACHE, &self.folder.to_string_lossy())
            .with_env(MANIFEST, &manifest)
    }
}

/// Returns the install of the lock that `files` holds, under `scratch`, the
/// command's folder of the target directory, making it first when its
/// folder does not hold it whole.
///
/// # Errors
///
/// Returns the failure of the program that could not install, or of
/// `perch` when what is installed is not at `pin`.
pub fn ensure(
    scratch: &Path,
    system: &dyn System,
    pin: &str,
    files: &Files,
) -> Result<Installed, ToolFailure> {
    let folder = scratch.join(TOOL).join(files.digest());
    let installed = Installed { folder };
    let folder = &installed.folder;
    if system.read(&folder.join(MARKER)).is_err() {
        for (name, file) in [
            ("package.json", &files.package),
            ("package-lock.json", &files.lock),
            ("parsers.json", &files.parsers),
        ] {
            written(system, &folder.join(name), &file.text)?;
        }
        let npm = Invocation::new(
            "npm",
            &["ci", "--ignore-scripts", "--no-audit", "--no-fund"],
            folder,
        );
        ran(system, &npm, "npm", folder)?;
        let mut args = vec!["-e", PARSERS];
        args.extend(LANGUAGES);
        let parsers = installed.sealed(Invocation::new("node", &args, folder));
        ran(system, &parsers, "node", folder)?;
        written(system, &folder.join(MARKER), &files.digest())?;
    }
    let at = system
        .read(
            &folder
                .join("node_modules")
                .join(PACKAGE)
                .join("package.json"),
        )
        .ok()
        // An installed manifest that is not JSON states no version, and the
        // pin is installed again.
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|package| Some(package.get("version")?.as_str()?.to_owned()));
    if at.as_deref() == Some(pin) {
        return Ok(installed);
    }
    Err(ToolFailure::new(
        TOOL,
        &format!(
            "The install in `{}` holds `{PACKAGE}` at {}, and the pin is {pin}.",
            folder.display(),
            at.as_deref().unwrap_or("no version that can be read")
        ),
        "Remove the folder `xtask/semantic/perch` under the target directory, run `cargo xtask doctor`, and run the command again.",
    ))
}

/// Writes `text` to the file at `path`, as a failure of `xtask` when it
/// cannot.
fn written(system: &dyn System, path: &Path, text: &str) -> Result<(), ToolFailure> {
    system.write(path, text).map_err(|why| {
        ToolFailure::new(
            "xtask",
            &format!("`{}` cannot be written: {why}", path.display()),
            "Make the target directory writable, and run the command again.",
        )
    })
}

/// What a program of the install last said: npm's own lines of error, save
/// the one that names its log, since its last line is that one; else the
/// program's last words.
fn words(output: &Output) -> String {
    let said: Vec<&str> = output
        .stderr
        .lines()
        .filter_map(|line| line.strip_prefix("npm error "))
        .filter(|line| !line.starts_with("A complete log of this run"))
        .collect();
    if said.is_empty() {
        output.last_words()
    } else {
        said.join(" ")
    }
}

/// Runs one program of the install in `folder`, as a failure of `tool`
/// when it cannot start or does not succeed.
fn ran(
    system: &dyn System,
    invocation: &Invocation,
    tool: &str,
    folder: &Path,
) -> Result<Output, ToolFailure> {
    let said = match system.run(invocation) {
        Ok(output) if output.succeeded() => return Ok(output),
        Ok(output) => format!("It printed: {}", words(&output)),
        Err(RunError::NotFound) => {
            format!("The program `{tool}` was not found on `PATH`.")
        }
        Err(RunError::Refused(why)) => format!("The program `{tool}` could not start: {why}"),
    };
    Err(ToolFailure::new(
        tool,
        &format!(
            "`{}` failed while `{TOOL}` was installed from its lock in `{}`. {said}",
            invocation.short(),
            folder.display()
        ),
        AGAIN,
    ))
}
