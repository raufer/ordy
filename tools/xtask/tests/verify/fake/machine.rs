// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the fake machine gives a hook: its standard input, the lock of a
//! stop, and where a path leads.

use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use super::Fake;

/// What the fake machine answers to a lock that the tool asks for.
#[derive(Clone, Copy)]
pub(super) enum Lock {
    /// The tool has it at once.
    Free,
    /// Another holder keeps it for all of the wait.
    Held,
    /// The file cannot be made.
    Fails,
}

impl Fake {
    /// The same machine, with `text` on the tool's standard input.
    pub(crate) fn with_input(mut self, text: &str) -> Self {
        self.input = Some(text.to_owned());
        self
    }

    /// The same machine, on which another holder keeps every lock for all of
    /// the wait.
    pub(crate) fn with_lock_held(mut self) -> Self {
        self.lock = Lock::Held;
        self
    }

    /// The same machine, on which the folder `from` leads to `to`: a link, or
    /// a second spelling of it on a volume that ignores case.
    pub(crate) fn with_link(mut self, from: &str, to: &str) -> Self {
        if let Some(leads) = &mut self.leads {
            leads.push((PathBuf::from(from), PathBuf::from(to)));
        }
        self
    }

    /// The same machine, which cannot say where a path leads.
    pub(crate) fn with_no_way_to_follow_a_path(mut self) -> Self {
        self.leads = None;
        self
    }

    /// The same machine, on which no lock's file can be made.
    pub(crate) fn with_lock_failing(mut self) -> Self {
        self.lock = Lock::Fails;
        self
    }

    /// What the tool is given for the lock on `path`, which the machine
    /// records with its wait.
    pub(super) fn locked(
        &self,
        path: &Path,
        wait: Duration,
    ) -> Result<Option<Box<dyn Send>>, String> {
        if let Ok(mut ran) = self.ran.lock() {
            ran.push(format!("lock {} {}s", path.display(), wait.as_secs()));
        }
        match self.lock {
            Lock::Free => Ok(Some(Box::new(()))),
            Lock::Held => Ok(None),
            Lock::Fails => Err("Permission denied".to_owned()),
        }
    }

    /// Where `path` leads: from `/r` when it is not absolute, with its
    /// links followed and `.` and `..` taken out.
    pub(super) fn led(&self, path: &Path) -> Result<PathBuf, String> {
        let leads = self
            .leads
            .as_ref()
            .ok_or_else(|| "Operation not permitted".to_owned())?;
        let mut real = PathBuf::new();
        for part in Path::new("/r").join(path).components() {
            match part {
                Component::ParentDir => {
                    real.pop();
                }
                Component::CurDir => {}
                Component::RootDir | Component::Prefix(_) | Component::Normal(_) => {
                    real.push(part);
                }
            }
            if let Some((_, to)) = leads.iter().find(|(from, _)| *from == real) {
                real.clone_from(to);
            }
        }
        Ok(real)
    }
}
