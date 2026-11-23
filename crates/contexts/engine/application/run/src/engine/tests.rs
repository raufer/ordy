// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine in memory, the engine that builds the graph asked over the in-memory forms of the ports, and what a question is asked of.

use std::num::NonZeroU32;

use facts::{
    Body, ContentId, Defined, Definition, Extractor, Facts, Header, Import, Imported, Origin,
    ParseStatus, Place, Unparsed, Within,
};
use ports::{MemoryFolders, MemoryParser, MemoryTree, Revision, TreeError, TreePath, WorkingTrees};

use super::{Asked, Building, Engine, InMemory, Outside, Unanswered};
use crate::profile::{Cycle, Files, LeftOut, Profile, Unread};

/// Returns a profile of `source` source files and nothing else.
fn of(source: u64) -> Profile {
    Profile::working(Files { source, test: 0 }, Vec::new(), Unread::default())
}

/// The engine in memory answers the profile that it was given for a folder, and the last one given.
///
/// Scenario: an engine in memory is given a profile for `.` and one for `src`, and then another for `src`; the profile of each folder is asked.
///
/// Expected behavior:
/// - the profile of `.` is the one given for it;
/// - the profile of `src` is the second one given for it.
#[test]
fn the_engine_in_memory_answers_the_profile_that_it_was_given_for_a_folder() {
    let engine = InMemory::new()
        .with_profile(".", of(1))
        .with_profile("src", of(2))
        .with_profile("src", of(3));

    assert_eq!(engine.profile(&Asked::at(".")), Ok(of(1)));
    assert_eq!(engine.profile(&Asked::at("src")), Ok(of(3)));
}

/// A folder that the engine in memory was given no answer for is not there.
///
/// Scenario: an engine in memory that holds `src` alone is asked the profile of `nope`, and one that holds nothing the profile of the current folder.
///
/// Expected behavior:
/// - each is unanswered for no such folder, with the folder as it was asked;
/// - the text of the first says that `nope` names no folder, and what to do.
#[test]
fn a_folder_that_the_engine_in_memory_was_given_no_answer_for_is_not_there() {
    let engine = InMemory::new().with_profile("src", of(1));

    let unanswered = engine.profile(&Asked::at("nope")).unwrap_err();

    assert_eq!(
        unanswered,
        Unanswered::NoSuchFolder {
            folder: "nope".to_owned()
        }
    );
    assert_eq!(
        InMemory::new().profile(&Asked::here()),
        Err(Unanswered::NoSuchFolder {
            folder: ".".to_owned()
        })
    );
    assert_eq!(
        unanswered.to_string(),
        "`nope` names no folder. Ask of a folder that is there."
    );
}

/// A question that names no folder is asked of the current one, and one that names a folder of that folder, whole and as it was given.
///
/// Scenario: the graph asked is made with no folder, with a path of 300 characters, and with a path that opens and ends with a space.
///
/// Expected behavior:
/// - the first is asked of `.`;
/// - the second is asked of the path as it was given, all 300 characters of it;
/// - the third is asked of the path with both its spaces.
#[test]
fn a_question_that_names_no_folder_is_asked_of_the_current_one() {
    let long = "a".repeat(300);

    assert_eq!(Asked::here().folder(), ".");
    assert_eq!(Asked::here(), Asked::at("."));
    assert_eq!(Asked::at(long.clone()).folder(), long);
    assert_eq!(Asked::at(" src ").folder(), " src ");
}

/// Returns the facts of a file that the grammar admits whole and that imports each of `modules`, at its top level.
fn importing(modules: &[&str]) -> Facts {
    let place = Place {
        line: NonZeroU32::MIN,
        column: NonZeroU32::MIN,
    };
    Facts {
        header: Header {
            extractor: Extractor::new(1),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        definitions: Vec::new(),
        imports: modules
            .iter()
            .map(|module| Import {
                imported: Imported::Module {
                    module: (*module).to_owned(),
                    alias: None,
                },
                place,
                within: Vec::new(),
                lazy: false,
                used_while_loading: None,
            })
            .collect(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
    }
}

/// Returns the facts of the shop's four files that say more than their imports at the top level: the package's `__init__.py`, which imports `billing.invoice` and binds `rates`; `tax.py`, which takes `rates` from `billing`; `totals.py`, which imports `billing.invoice` in the body of its function `total`; and `broken.py`, which the grammar refuses.
fn said() -> [Facts; 4] {
    let place = Place {
        line: NonZeroU32::MIN,
        column: NonZeroU32::MIN,
    };
    let mut package = importing(&["billing.invoice"]);
    package.definitions = vec![Definition {
        defined: Defined::Assignment,
        name: "rates".to_owned(),
        place,
        within: Vec::new(),
    }];
    let mut tax = importing(&[]);
    tax.imports = vec![Import {
        imported: Imported::Name {
            origin: Origin::Absolute {
                module: "billing".to_owned(),
            },
            name: "rates".to_owned(),
            alias: None,
        },
        place,
        within: Vec::new(),
        lazy: false,
        used_while_loading: None,
    }];
    let mut later = importing(&["billing.invoice"]);
    if let Some(import) = later.imports.first_mut() {
        import.within = vec![Within::Body(Body::Function {
            name: "total".to_owned(),
        })];
    }
    let mut refused = importing(&[]);
    refused.header.parse = ParseStatus::Invalid(vec![Unparsed {
        line: NonZeroU32::MIN,
        message: "expected an expression".to_owned(),
    }]);
    [package, tax, later, refused]
}

/// Returns the outside of a shop: at `shop`, a working tree of a package `billing` whose `invoice.py` and `ledger.py` import each other; whose `invoice.py` also imports `billing.totals`, and whose `totals.py` imports `billing.invoice` in the body of its function `total`, which loads later; and whose `__init__.py` imports `billing.invoice`, which loads the package on the way, and binds the name `rates`, so that `tax.py`'s `from billing import rates` may take the name and never load `rates.py`, which imports `billing.tax`. Beside it, `app.py` imports `billing.missing` and `tests.test_app`; `tests/test_app.py` imports `app`; `broken.py` is refused by the grammar; and a link `venv`. Each file's bytes are its own, and the parser reads each as its facts say.
fn shop() -> Outside<MemoryFolders, MemoryParser> {
    let [package, tax, later, refused] = said();
    let files: [(&str, &str, Facts); 9] = [
        (
            "billing/__init__.py",
            "import billing.invoice\nrates = 1\n",
            package,
        ),
        ("billing/tax.py", "from billing import rates\n", tax),
        (
            "billing/rates.py",
            "import billing.tax\n",
            importing(&["billing.tax"]),
        ),
        (
            "billing/invoice.py",
            "import billing.ledger, billing.totals\n",
            importing(&["billing.ledger", "billing.totals"]),
        ),
        (
            "billing/ledger.py",
            "import billing.invoice\n",
            importing(&["billing.invoice"]),
        ),
        (
            "billing/totals.py",
            "def total():\n    import billing.invoice\n",
            later,
        ),
        (
            "app.py",
            "import billing.missing, tests.test_app\n",
            importing(&["billing.missing", "tests.test_app"]),
        ),
        ("tests/test_app.py", "import app\n", importing(&["app"])),
        ("broken.py", "def (\n", refused),
    ];
    let mut tree = MemoryTree::new(Revision::Working)
        .with_link(TreePath::new("venv").unwrap(), "/opt/env")
        .unwrap();
    let mut parser = MemoryParser::new(importing(&[]));
    for (path, bytes, facts) in files {
        tree = tree.with_file(TreePath::new(path).unwrap(), bytes).unwrap();
        parser = parser.with(bytes.as_bytes(), facts);
    }
    Outside {
        trees: MemoryFolders::new()
            .with("shop", tree)
            .with_file("notes.txt")
            .with_unreadable("locked"),
        parser,
    }
}

/// The engine builds the profile of the working tree at the folder asked: its files of each kind, its one cycle at import, and what was not read and was left out.
///
/// Scenario: the engine over the outside of a shop is asked the profile of `shop`.
///
/// Expected behavior:
/// - the profile is of the files as they stand;
/// - it holds 8 source files and 1 test file, `tests/test_app.py`;
/// - its one cycle holds `billing/invoice.py` and `billing/ledger.py`, and neither the package's `__init__.py`, joined by the package that loads on the way, nor `totals.py`, joined by an import that loads later, nor `app.py`, joined to a test file, nor `tax.py` and `rates.py`, joined only on the possible graph;
/// - the file not admitted is `broken.py`, no file is capped, and the one missing import is `app.py`'s `billing.missing`;
/// - the one link left out is `venv`, and nothing else is left out.
#[test]
fn the_engine_builds_the_profile_of_the_working_tree_at_the_folder_asked() {
    let engine = Building::new(shop());

    let profile = engine.profile(&Asked::at("shop")).unwrap();

    assert_eq!(profile.revision(), &Revision::Working);
    assert_eq!(profile.files(), Files { source: 8, test: 1 });
    let cycles: Vec<&[String]> = profile.cycles().iter().map(Cycle::files).collect();
    assert_eq!(cycles, [["billing/invoice.py", "billing/ledger.py"]]);
    assert_eq!(profile.unread().not_admitted(), ["broken.py"]);
    assert_eq!(profile.unread().capped(), Vec::<String>::new());
    assert_eq!(profile.unread().missing_imports(), 1);
    assert_eq!(
        profile.unread().left_out(),
        &LeftOut::new(vec!["venv".to_owned()], Vec::new(), Vec::new())
    );
}

/// The engine refuses a given root under which no file of the codebase stands.
///
/// Scenario: the engine over the outside of a shop is asked the profile of `shop` with the roots `billing` and `lib`, given in that order, and then with the root `billing` alone.
///
/// Expected behavior:
/// - the first is unanswered for the root `lib`, which was given;
/// - the second is answered, with the same 9 files.
#[test]
fn the_engine_refuses_a_given_root_under_which_no_file_stands() {
    let engine = Building::new(shop());
    let roots =
        |roots: &[&str]| Asked::at("shop").with_roots(roots.iter().map(|root| (*root).to_owned()));

    let lib = engine.profile(&roots(&["billing", "lib"]));
    let billing = engine.profile(&roots(&["billing"])).unwrap();

    assert_eq!(
        lib,
        Err(Unanswered::UnknownRoot {
            root: "lib".to_owned(),
            source: "given".to_owned()
        })
    );
    assert_eq!(billing.files(), Files { source: 8, test: 1 });
}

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
/// Scenario: the engine over the outside of a shop is asked of `nope`, where nothing stands, of `notes.txt`, a file, and of `locked`, which cannot be read. Engines whose working trees refuse every folder are asked of `here`: one as in no repository, one as inside the repository whose top is `/w`, one as a repository with no working tree, and one as no file at `a.py`.
///
/// Expected behavior:
/// - `nope` and `notes.txt` are each no such folder;
/// - `locked` could not be read, with what refused and why;
/// - `here` is in no repository, inside the repository whose top is `/w`, and a repository with no working tree, each with the folder `here`;
/// - a refusal of a tree that names no folder is read as a folder that could not be read, with the tree's own text.
#[test]
fn the_engine_says_why_a_folder_has_no_working_tree_in_its_own_words() {
    let engine = Building::new(shop());
    let refusing = |refused: TreeError| {
        Building::new(Outside {
            trees: Refusing(refused),
            parser: MemoryParser::new(importing(&[])),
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
            top: "/w".to_owned()
        }),
        Err(Unanswered::InsideRepository {
            folder: here(),
            top: "/w".to_owned()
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
