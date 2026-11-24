// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each refusal of a working tree, in the engine's own words: a folder that gives none, and a working tree that cannot be read.

use ports::{
    Entry, MemoryParser, MemoryProjects, MemoryTree, Revision, Stands, Token, Tree, TreeError,
    TreePath, WorkingTrees,
};

use super::{importing, shop};
use crate::engine::{Asked, Building, Engine, Outside, Unanswered};

/// Gives no working tree at any folder, refusing each as it holds.
struct Refusing(TreeError);

impl WorkingTrees for Refusing {
    type Tree = MemoryTree;

    fn working_tree(&self, _: &std::path::Path) -> Result<MemoryTree, TreeError> {
        Err(self.0.clone())
    }
}

/// The engine says why a folder has no working tree in its own words, with the folder as it was asked.
///
/// Scenario: the engine over the outside of a shop is asked of `nope`, where nothing stands, of `notes.txt`, a file, and of `locked`, which cannot be read. Engines whose working trees refuse every folder are asked of `here`: one as in no repository, one as inside the repository whose top is `/w`, which the system resolved, one as inside the one whose top is `/link`, which it could not resolve, one as a repository with no working tree, and one as no file at `a.py`.
///
/// Expected behavior:
/// - `nope` and `notes.txt` are each no such folder;
/// - `locked` could not be read, with what refused and why;
/// - `here` is in no repository, inside the repository whose top is `/w`, resolved, inside the one whose top is `/link`, not resolved, and a repository with no working tree, each with the folder `here`;
/// - a refusal of a tree that names no folder is read as a folder that could not be read, with the tree's own text.
#[test]
fn the_engine_says_why_a_folder_has_no_working_tree_in_its_own_words() {
    let engine = Building::new(shop());
    let refusing = |refused: TreeError| {
        Building::new(Outside {
            trees: Refusing(refused),
            parser: MemoryParser::new(importing(&[])),
            projects: MemoryProjects::new(),
        })
        .profile(&Asked::at("here"))
    };
    let here = || "here".to_owned();
    let elsewhere = || "/w/here".to_owned();
    let missing = TreeError::NoSuchFile {
        path: TreePath::new("a.py").unwrap(),
    };
    let missing_text = missing.to_string();

    assert_eq!(
        engine.profile(&Asked::at("nope")),
        Err(Unanswered::NoSuchFolder {
            folder: "nope".to_owned()
        })
    );
    assert_eq!(
        engine.profile(&Asked::at("notes.txt")),
        Err(Unanswered::NoSuchFolder {
            folder: "notes.txt".to_owned()
        })
    );
    assert_eq!(
        engine.profile(&Asked::at("locked")),
        Err(Unanswered::Unreadable {
            folder: "locked".to_owned(),
            why: "The folder `locked`: the disk in memory holds it as unreadable".to_owned()
        })
    );
    assert_eq!(
        refusing(TreeError::NoRepository {
            folder: elsewhere()
        }),
        Err(Unanswered::NoRepository { folder: here() })
    );
    assert_eq!(
        refusing(TreeError::InsideRepository {
            folder: elsewhere(),
            top: "/w".to_owned(),
            resolved: true,
        }),
        Err(Unanswered::InsideRepository {
            folder: here(),
            top: "/w".to_owned(),
            resolved: true,
        })
    );
    assert_eq!(
        refusing(TreeError::InsideRepository {
            folder: elsewhere(),
            top: "/link".to_owned(),
            resolved: false,
        }),
        Err(Unanswered::InsideRepository {
            folder: here(),
            top: "/link".to_owned(),
            resolved: false,
        })
    );
    assert_eq!(
        refusing(TreeError::NoWorkingTree {
            folder: elsewhere()
        }),
        Err(Unanswered::BareRepository { folder: here() })
    );
    assert_eq!(
        refusing(missing),
        Err(Unanswered::Unreadable {
            folder: here(),
            why: missing_text
        })
    );
}

/// Gives at every folder a tree of the one file `app.py` that refuses, as the folder `.` that could not be read, to list its entries where `entries` is set, and else, as the file, to give that file's bytes.
struct Failing {
    entries: bool,
}

/// Returns the refusal of a tree that could not read `what`.
fn denied(what: &str) -> TreeError {
    TreeError::Unreadable {
        what: what.to_owned(),
        why: "permission denied".to_owned(),
    }
}

impl Tree for Failing {
    fn revision(&self) -> Revision {
        Revision::Working
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        if self.entries {
            return Err(denied("The folder `.`"));
        }
        Ok(vec![Entry {
            path: TreePath::new("app.py").unwrap(),
            stands: Stands::File,
        }])
    }

    fn tokens(&self, _: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        Ok(Vec::new())
    }

    fn bytes(&self, _: &TreePath) -> Result<Vec<u8>, TreeError> {
        Err(denied("The file `app.py`"))
    }
}

impl WorkingTrees for Failing {
    type Tree = Self;

    fn working_tree(&self, _: &std::path::Path) -> Result<Self, TreeError> {
        Ok(Self {
            entries: self.entries,
        })
    }
}

/// A working tree whose entries, or whose file's bytes, cannot be read is a folder that could not be read, with what refused and why.
///
/// Scenario: two engines are asked of `here`: one whose working tree refuses to list its entries, the folder `.` denied; and one whose working tree lists `app.py` and refuses to give its bytes, the file denied.
///
/// Expected behavior:
/// - the first is unanswered as `here` that could not be read, for `The folder `.`: permission denied`;
/// - the second is unanswered so, for `The file `app.py`: permission denied`.
#[test]
fn a_working_tree_whose_entries_or_bytes_cannot_be_read_is_a_folder_that_could_not_be_read() {
    let asked = |entries: bool| {
        Building::new(Outside {
            trees: Failing { entries },
            parser: MemoryParser::new(importing(&[])),
            projects: MemoryProjects::new(),
        })
        .profile(&Asked::at("here"))
    };
    let unreadable = |why: &str| {
        Err(Unanswered::Unreadable {
            folder: "here".to_owned(),
            why: why.to_owned(),
        })
    };

    assert_eq!(asked(true), unreadable("The folder `.`: permission denied"));
    assert_eq!(
        asked(false),
        unreadable("The file `app.py`: permission denied")
    );
}
