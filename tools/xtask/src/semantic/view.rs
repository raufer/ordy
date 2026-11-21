// SPDX-License-Identifier: MIT OR Apache-2.0
//! The view: what perch is shown of one file, as a repository of its own
//! under the target directory.
//!
//! perch scans a git repository at its last commit, so the view is one. It
//! holds four things: the rules that the file is put to, each as
//! [`Rule::shown`](super::rules::Rule::shown) gives it for that path alone,
//! written by a writer of JSON, which is YAML's flow form; a file of git's
//! attributes ([`READ_ALL`]); the file at its path; and each rule's document
//! at its own path. Its folder is named for a digest of all that, so that
//! two files asked at once never share one, and it is removed when its scan
//! has ended ([`remove`]).
//!
//! perch leaves out, in silence, a file that it takes for a generated or a
//! vendored one: by a marker in its first lines, by its name, or by a
//! folder above it. [`READ_ALL`] declares every file of the view neither,
//! which lifts all of that for a rule of whole files, and the markers and
//! the names for a rule of methods or of tests; under a folder that perch
//! skips, no method and no test is read whatever a view declares
//! ([`super::perch::skips`]).
//!
//! A view holds only files that lie inside it, each once. The one function
//! that writes a view ([`View::commit`]) refuses, whoever calls it, a path
//! that leaves the view's folder or names a part `.git`, and a path given
//! twice: nothing is then written, and the tool has failed.
//!
//! Every program started for a view is given the view as its repository and
//! its work tree ([`confined`]), so that neither git nor perch can reach
//! the repository that the view's folder lies in, and nothing is written
//! into the tree.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::finding::ToolFailure;
use crate::semantic::answers::digest;
use crate::system::{Invocation, RunError, System};

/// Where the rules of a view are written, from its root.
pub const RULES: &str = ".perch/rules/asked.yaml";

/// Where the attributes of a view are written, from its root.
pub const ATTRIBUTES: &str = ".gitattributes";

/// The attributes of a view: no file of it is generated, and none is
/// vendored, so perch reads each.
pub const READ_ALL: &str = "* -linguist-generated -linguist-vendored\n";

/// The variables of git that would point a program at another repository.
const UNSET: [&str; 4] = [
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
];

/// Holds what one view is made of: each file's path from the view's root,
/// and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The files, the rules' own and the attributes among them.
    pub files: Vec<(String, String)>,
}

impl View {
    /// Returns the view of the file at `path` that reads `text`, under
    /// `rules`, each as it is shown for that path, with `documents`, each a
    /// path and its text. A path that the view already holds is not taken
    /// a second time.
    #[must_use]
    pub fn of(rules: Vec<Value>, path: &str, text: &str, documents: &[(String, String)]) -> Self {
        let mut files = vec![
            (RULES.to_owned(), format!("{}\n", Value::Array(rules))),
            (ATTRIBUTES.to_owned(), READ_ALL.to_owned()),
            (path.to_owned(), text.to_owned()),
        ];
        for document in documents {
            if !files.iter().any(|(held, _)| *held == document.0) {
                files.push(document.clone());
            }
        }
        Self { files }
    }

    /// Returns the view's folder under `scratch`, named for its files.
    #[must_use]
    pub fn folder(&self, scratch: &Path) -> PathBuf {
        let parts: Vec<&str> = self
            .files
            .iter()
            .flat_map(|(path, text)| [path.as_str(), text.as_str()])
            .collect();
        scratch.join("views").join(digest(&parts))
    }

    /// Writes the view into `folder` and commits it.
    ///
    /// # Errors
    ///
    /// Returns a failure of `xtask` for a path that does not lie inside
    /// the view or is given twice, before anything is written, and for a
    /// file that cannot be written; and of `git` when it cannot make the
    /// view's repository.
    pub fn commit(&self, system: &dyn System, folder: &Path) -> Result<(), ToolFailure> {
        for (at, (path, _)) in self.files.iter().enumerate() {
            let twice = (self.files.iter().take(at)).any(|(held, _)| held == path);
            let why = match (inside(path), twice) {
                (false, _) => "leaves the view's folder or names a part `.git`",
                (true, true) => "is given twice",
                (true, false) => continue,
            };
            return Err(ToolFailure::new(
                "xtask",
                &format!(
                    "A view holds only files that lie inside it, each once, and `{path}` {why}: nothing of the view was written."
                ),
                "Correct the path where it is stated: a planted text's `path`, a case's `target` or a rule's `context`.",
            ));
        }
        for (path, text) in &self.files {
            system.write(&folder.join(path), text).map_err(|why| {
                ToolFailure::new(
                    "xtask",
                    &format!("`{}` cannot be written: {why}", folder.join(path).display()),
                    "Make the target directory writable, and run the command again.",
                )
            })?;
        }
        let mut add = vec!["add", "--force", "--"];
        add.extend(self.files.iter().map(|(path, _)| path.as_str()));
        run(system, folder, &["init", "--quiet"])?;
        run(system, folder, &add)?;
        // The commit is made with git's plumbing, which runs no hook and
        // signs nothing, whatever the machine's own configuration says.
        let tree = run(system, folder, &["write-tree"])?;
        let commit = run(system, folder, &["commit-tree", &tree, "-m", "view"])?;
        run(system, folder, &["update-ref", "HEAD", &commit])?;
        Ok(())
    }
}

/// Returns whether `path` lies inside a view: it opens with no drive,
/// each of its parts, between `/` or `\`, is a name, so that it comes from
/// no root, and none is `..`, `.` or, in any spelling of capitals, `.git`.
#[must_use]
pub fn inside(path: &str) -> bool {
    let mut parts = path.split(['/', '\\']);
    let drive = (path.split(['/', '\\']).next()).is_some_and(|first| first.contains(':'));
    !drive
        && parts.all(|part| {
            !part.is_empty() && part != "." && part != ".." && !part.eq_ignore_ascii_case(".git")
        })
}

/// Removes the view at `folder`, with all that perch and git wrote in it.
///
/// # Errors
///
/// Returns a failure of `xtask` when the folder stays.
pub fn remove(system: &dyn System, folder: &Path) -> Result<(), ToolFailure> {
    system.remove_folder(folder).map_err(|why| {
        ToolFailure::new(
            "xtask",
            &format!(
                "The view `{}` cannot be removed after its scan: {why}",
                folder.display()
            ),
            "Remove the folder `xtask/semantic/views` under the target directory, and run the command again.",
        )
    })
}

/// Who the commit of a view is by: git asks for a name, and the machine may
/// have none.
const BY: [(&str, &str); 4] = [
    ("GIT_AUTHOR_NAME", "xtask"),
    ("GIT_AUTHOR_EMAIL", "xtask@localhost"),
    ("GIT_COMMITTER_NAME", "xtask"),
    ("GIT_COMMITTER_EMAIL", "xtask@localhost"),
];

/// Returns `invocation` confined to the repository at `view`: git, and
/// every program that starts git, reads `view` as the repository and as the
/// work tree, whatever folder lies above it and whatever the environment
/// names.
#[must_use]
pub fn confined(invocation: Invocation, view: &Path) -> Invocation {
    let git_dir = view.join(".git");
    let mut confined = invocation
        .with_env("GIT_DIR", &git_dir.to_string_lossy())
        .with_env("GIT_WORK_TREE", &view.to_string_lossy());
    for (name, value) in BY {
        confined = confined.with_env(name, value);
    }
    for name in UNSET {
        confined = confined.without_env(name);
    }
    confined
}

/// Runs git in the view at `folder`, confined to it, and returns the one
/// line that it printed. A git that fails is never run again outside the
/// view: its own words are the failure's.
fn run(system: &dyn System, folder: &Path, args: &[&str]) -> Result<String, ToolFailure> {
    let invocation = confined(Invocation::new("git", args, folder), folder);
    let names = matches!(args.first(), Some(&("write-tree" | "commit-tree")));
    let said = match system.run(&invocation) {
        Ok(output) if output.succeeded() && !(names && output.stdout.trim().is_empty()) => {
            return Ok(output.stdout.trim().to_owned());
        }
        Ok(output) if output.succeeded() => "It named no object.".to_owned(),
        Ok(output) => format!("It printed: {}", output.last_words()),
        Err(RunError::NotFound) => "The program `git` was not found on `PATH`.".to_owned(),
        Err(RunError::Refused(why)) => format!("The program could not start: {why}"),
    };
    Err(ToolFailure::new(
        "git",
        &format!(
            "`{}` failed while a view for perch was made in `{}`. {said}",
            invocation.short(),
            folder.display()
        ),
        "Run the command again; if git fails the same way, remove the folder `xtask/semantic` under the target directory.",
    ))
}

#[cfg(test)]
mod tests;
