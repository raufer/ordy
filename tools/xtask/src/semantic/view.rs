// SPDX-License-Identifier: MIT OR Apache-2.0
//! The view: what perch is shown of one file, as a repository of its own
//! under the target directory.
//!
//! perch scans a git repository at its last commit, so the view is one: it
//! holds the file at its path, the rules that the file is put to, each
//! written for that path alone ([`Rule::shown`](super::rules::Rule::shown)),
//! and each rule's document at its own path. Its folder is named for a
//! digest of all that, so that two files asked at once never share one.
//!
//! Every program started for a view is given the view as its repository and
//! its work tree ([`confined`]), so that neither git nor perch can reach
//! the repository that the view's folder lies in, and nothing is written
//! into the tree.

use std::path::{Path, PathBuf};

use crate::finding::ToolFailure;
use crate::semantic::answers::digest;
use crate::system::{Invocation, RunError, System};

/// Where the rules of a view are written, from its root.
pub const RULES: &str = ".perch/rules/asked.yaml";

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
    /// The files, the rules' own among them.
    pub files: Vec<(String, String)>,
}

impl View {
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

    /// Writes the view under `scratch` and commits it, and returns its
    /// folder.
    ///
    /// # Errors
    ///
    /// Returns a failure of `xtask` for a file that cannot be written, and
    /// of `git` when it cannot make the view's repository.
    pub fn commit(&self, system: &dyn System, scratch: &Path) -> Result<PathBuf, ToolFailure> {
        let folder = self.folder(scratch);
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
        run(system, &folder, &["init", "--quiet"])?;
        run(system, &folder, &add)?;
        // The commit is made with git's plumbing, which runs no hook and
        // signs nothing, whatever the machine's own configuration says.
        let tree = run(system, &folder, &["write-tree"])?;
        let commit = run(system, &folder, &["commit-tree", &tree, "-m", "view"])?;
        run(system, &folder, &["update-ref", "HEAD", &commit])?;
        Ok(folder)
    }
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
