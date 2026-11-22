// SPDX-License-Identifier: MIT OR Apache-2.0
//! The machines of a release's tests: what `cargo metadata` describes of
//! the workspace, a machine that keeps each file that it is asked to write
//! or to remove, and a run of the command on it.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use xtask::system::{Invocation, Output, RunError, System};

use crate::fake::{Fake, Run, metadata};

/// What `cargo metadata --no-deps` prints of a tree that holds the
/// workspace's crates: the clean machine's own description, with the
/// program, the extension module and the two crates that are no host beside
/// `xtask`. A stand-in that holds no manifest for one of them states no
/// number there.
pub(super) fn described() -> String {
    metadata("0.13.6").replacen(
        "\"packages\":[",
        "\"packages\":[{\"name\":\"importa\",\"manifest_path\":\"/r/crates/hosts/importa/Cargo.toml\",\"dependencies\":[],\"targets\":[{\"name\":\"importa\",\"kind\":[\"bin\"]}]},{\"name\":\"importa-pymodule\",\"manifest_path\":\"/r/crates/hosts/pymodule/Cargo.toml\",\"dependencies\":[],\"targets\":[]},{\"name\":\"importa-cli\",\"manifest_path\":\"/r/crates/faces/cli/Cargo.toml\",\"dependencies\":[],\"targets\":[]},{\"name\":\"importa-formats\",\"manifest_path\":\"/r/crates/formats/Cargo.toml\",\"dependencies\":[],\"targets\":[]},",
        1,
    )
}

/// A machine that answers as a fake does, and keeps each file that it was
/// asked to write, with its text, and each that it was asked to remove, in
/// order.
pub(super) struct Watched<'a> {
    fake: &'a Fake,
    wrote: Mutex<Vec<(String, String)>>,
    removed: Mutex<Vec<String>>,
}

impl<'a> Watched<'a> {
    /// A machine that answers as `fake` does.
    pub(super) fn over(fake: &'a Fake) -> Self {
        Self {
            fake,
            wrote: Mutex::new(Vec::new()),
            removed: Mutex::new(Vec::new()),
        }
    }

    /// Each file written, with its text, in order.
    pub(super) fn wrote(&self) -> Vec<(String, String)> {
        self.wrote
            .lock()
            .map_or_else(|_| Vec::new(), |wrote| wrote.clone())
    }

    /// Each file removed, in order.
    pub(super) fn removed(&self) -> Vec<String> {
        self.removed
            .lock()
            .map_or_else(|_| Vec::new(), |removed| removed.clone())
    }
}

impl System for Watched<'_> {
    fn run(&self, invocation: &Invocation) -> Result<Output, RunError> {
        self.fake.run(invocation)
    }

    fn read(&self, path: &Path) -> Result<String, String> {
        self.fake.read(path)
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        self.fake.remove(path)?;
        if let Ok(mut removed) = self.removed.lock() {
            removed.push(path.to_string_lossy().into_owned());
        }
        Ok(())
    }

    fn write(&self, path: &Path, text: &str) -> Result<(), String> {
        self.fake.write(path, text)?;
        if let Ok(mut wrote) = self.wrote.lock() {
            wrote.push((path.to_string_lossy().into_owned(), text.to_owned()));
        }
        Ok(())
    }

    fn list(&self, directory: &Path) -> Vec<PathBuf> {
        self.fake.list(directory)
    }

    fn is_link(&self, path: &Path) -> bool {
        self.fake.is_link(path)
    }

    fn var(&self, name: &str) -> Option<String> {
        self.fake.var(name)
    }

    fn now(&self) -> Instant {
        self.fake.now()
    }
}

/// Runs `cargo xtask` with the words of `line` on `machine`, and returns
/// what it printed and the exit that it earned.
pub(super) fn ran(line: &str, machine: &dyn System) -> Run {
    let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = xtask::run(&args, machine, &mut out, &mut err);
    let lines = |bytes: Vec<u8>| {
        String::from_utf8_lossy(&bytes)
            .lines()
            .map(str::to_owned)
            .collect()
    };
    Run {
        exit,
        out: lines(out),
        err: lines(err),
    }
}

/// Holds that `machine` was asked to write no file and to remove none.
pub(super) fn assert_nothing_was_written(machine: &Watched<'_>) {
    assert_eq!(machine.wrote(), Vec::new());
    assert_eq!(machine.removed(), Vec::<String>::new());
}
