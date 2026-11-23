// SPDX-License-Identifier: MIT OR Apache-2.0
//! The user whose own exclude file a working tree honours.

use std::path::{Path, PathBuf};

use gix::config::file::{Metadata, includes, init};
use gix::config::path::interpolate::Context;

use super::repository::EXCLUDES;

/// Says where a user's own git configuration stands, of which one setting
/// is read: which file is the user's exclude file.
///
/// In a working tree git ignores what the repository's own files name and
/// what the user's own exclude file names: the file that
/// `core.excludesFile` states in the user's configuration, or `git/ignore`
/// under the user's configuration folder where nothing states one. Many
/// keep a virtual environment's and an editor's folders there alone, so a
/// working tree that did not read it would list them as the project's
/// files. That one setting is read, from the user's configuration files as
/// git finds them and the files that they include outright; nothing else
/// of the user's configuration is read or acted on: no hook, no filter, no
/// alias, no credential and no address. The machine's own configuration,
/// such as `/etc/gitconfig`, is not read, and no variable of the process
/// is read here: the program that composes hands the user over. Where
/// the repository's own configuration states an exclude file, that one is
/// read and the user's is not, as git reads the two.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct User {
    /// The user's home.
    home: Option<PathBuf>,
    /// The user's configuration folder, where it is not `.config` under
    /// the home.
    config_home: Option<PathBuf>,
    /// The one file that holds the user's configuration, where one is
    /// named in place of git's two.
    global: Option<PathBuf>,
}

impl User {
    /// Returns the user that git finds by three variables of a process,
    /// whose values the program reads and hands over: `home`, of `HOME`,
    /// or of `USERPROFILE` where that is unset; `config_home`, of
    /// `XDG_CONFIG_HOME`; and `global`, of `GIT_CONFIG_GLOBAL`, the one
    /// file that holds the user's configuration in place of git's two. A
    /// variable that is unset or empty is given as nothing.
    #[must_use]
    pub const fn found_by(
        home: Option<PathBuf>,
        config_home: Option<PathBuf>,
        global: Option<PathBuf>,
    ) -> Self {
        Self {
            home,
            config_home,
            global,
        }
    }

    /// Returns a user whose home is `home`, with the configuration in
    /// git's own places under it: `.gitconfig`, and the folder `.config`.
    #[must_use]
    pub fn at(home: impl Into<PathBuf>) -> Self {
        Self {
            home: Some(home.into()),
            config_home: None,
            global: None,
        }
    }

    /// Returns no user: a repository's own files alone say what is ignored.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// Returns the user's home, where one is known: what a `~` at the
    /// start of a path that a configuration states stands for.
    pub(super) fn home(&self) -> Option<&Path> {
        self.home.as_deref()
    }

    /// Returns the user's exclude file, whether or not it is there: the
    /// one that the user's configuration states, the later file's word
    /// over the earlier's as git reads them, or the default place where
    /// none states one; and nothing, where the configuration states an
    /// empty one, which is the user's word that there is none, as git
    /// reads it. What can be read of the configuration is
    /// honoured: a file that cannot be read states nothing, and an include
    /// that is missing, cannot be expanded or leads back to itself is
    /// passed over.
    pub(super) fn exclude_file(&self) -> Option<PathBuf> {
        let folder = self
            .config_home
            .clone()
            .or_else(|| self.home.as_ref().map(|home| home.join(".config")));
        let files: Vec<PathBuf> = match &self.global {
            Some(global) => vec![global.clone()],
            None => [
                folder
                    .as_ref()
                    .map(|folder| folder.join("git").join("config")),
                self.home.as_ref().map(|home| home.join(".gitconfig")),
            ]
            .into_iter()
            .flatten()
            .collect(),
        };
        let context = Context {
            home_dir: self.home.as_deref(),
            ..Context::default()
        };
        // A file that a configuration file includes outright is read with
        // it, ten deep as git reads them, and one that is missing is
        // passed over; an include under a condition is not followed.
        let options = init::Options {
            includes: includes::Options {
                max_depth: 10,
                err_on_max_depth_exceeded: false,
                err_on_interpolation_failure: false,
                err_on_missing_config_path: false,
                interpolate: context,
                conditional: includes::conditional::Context::default(),
            },
            lossy: true,
            ignore_io_errors: true,
        };
        let read = files
            .into_iter()
            .filter(|file| file.is_file())
            .map(|file| Metadata::from(gix::config::Source::User).at(file));
        let stated = gix::config::File::from_paths_metadata(read, options)
            .ok()
            .flatten()
            .and_then(|configuration| configuration.path(EXCLUDES));
        // A setting that states no file, an empty one, is the user's word
        // that there is none: the default place is not read then.
        if stated.as_ref().is_some_and(|stated| stated.is_empty()) {
            return None;
        }
        stated
            .and_then(|stated| stated.interpolate(context).ok())
            .or_else(|| folder.map(|folder| folder.join("git").join("ignore")))
    }
}
