// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase read through its tree's links: a file at a path through a link, the bytes that are read for it, a nested tree there, a reading cut at the bound, entries that are no tree's, and a `pyproject.toml` that founds no project (1.67 to 1.69 and 1.72 to 1.77 of `docs/spec/graph.md`).

use std::sync::Mutex;

use ports::{
    Entry, MemoryParser, MemoryProjects, MemoryTree, NotATree, Parser, Reading, Revision, Stands,
    Token, Tree, TreeError, TreePath,
};

use super::{NO_CACHE, Recording, at, blank, importing, profile_of};
use crate::build::{NotRead, Threads, read};
use crate::profile::{Files, NotThrough, Passed, Project, Root, Source, Why};

/// A tree that keeps each path whose bytes it is asked for.
struct Asked {
    /// The tree that answers.
    tree: MemoryTree,
    /// Each path asked, in the order asked.
    bytes: Mutex<Vec<String>>,
}

impl Tree for Asked {
    fn revision(&self) -> Revision {
        self.tree.revision()
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        self.tree.entries()
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        self.tree.tokens(paths)
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        self.bytes.lock().unwrap().push(path.to_string());
        self.tree.bytes(path)
    }
}

/// A listing that is given as it is, whether or not it is a tree's.
struct Listed(Vec<Entry>);

impl Tree for Listed {
    fn revision(&self) -> Revision {
        Revision::Working
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        Ok(self.0.clone())
    }

    fn tokens(&self, _: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        Ok(Vec::new())
    }

    fn bytes(&self, _: &TreePath) -> Result<Vec<u8>, TreeError> {
        Ok(Vec::new())
    }
}

/// Returns the tree of `files`, each with its text, and of `links`, each with its target, and the parser that reads a line `import <module>` of a text as an import of that module.
fn linked_tree(files: &[(&str, &str)], links: &[(&str, &str)]) -> (MemoryTree, MemoryParser) {
    let mut tree = MemoryTree::new(Revision::Working);
    let mut parser = MemoryParser::new(blank());
    for (path, text) in files {
        tree = tree.with_file(at(path.as_bytes()), *text).unwrap();
        let mut facts = blank();
        for module in text.lines().filter_map(|line| line.strip_prefix("import ")) {
            facts.imports.extend(importing(module).imports);
        }
        parser = parser.with(text.as_bytes(), facts);
    }
    for (path, target) in links {
        tree = tree.with_link(at(path.as_bytes()), *target).unwrap();
    }
    (tree, parser)
}

/// A file at a path through a link is a file of the codebase by that path, with the kind and the module name that this path gives, kept with the path of the file whose bytes it holds; and those bytes are read once, by the path at which the tree lists them.
///
/// Scenario: a tree holds `pkg/a.py`, which imports `pkg.b`, `pkg/b.py`, which imports `pkg.a`, `use.py`, which imports `shared.a`, and `data.txt`; and the links `shared`, to the folder `pkg`, `tests/test_a.py`, to `../pkg/a.py`, `notes.py`, to `data.txt`, and `text`, to `pkg/a.py`. It is read by a tree that keeps each path whose bytes it is asked for, and profiled under the root inferred.
///
/// Expected behavior:
/// - the codebase's files are `notes.py`, `pkg/a.py`, `pkg/b.py`, `shared/a.py`, `shared/b.py`, `tests/test_a.py` and `use.py`: a link's path that ends in `.py` whatever its file is named, and not `text`;
/// - each is kept with the path of the file whose bytes it holds, its own for a file that the tree lists, and has the facts of those bytes;
/// - the bytes asked for are those of `data.txt`, `pkg/a.py`, `pkg/b.py` and `use.py`, each once, and of no path through a link;
/// - the graph holds 6 source files and 1 test file, `tests/test_a.py` by its own path, 4 of the 7 at paths through links;
/// - the one cycle holds `pkg/a.py` and `pkg/b.py` alone, and `shared.a`, which `use.py` names, is the module name of `shared/a.py`: no statement names an external package, and none writes a missing import.
#[test]
fn a_file_at_a_path_through_a_link_is_a_file_by_that_path_and_its_bytes_are_read_once() {
    let files = [
        ("pkg/a.py", "import pkg.b\n"),
        ("pkg/b.py", "import pkg.a\n"),
        ("use.py", "import shared.a\n"),
        ("data.txt", "plain\n"),
    ];
    let links = [
        ("shared", "pkg"),
        ("tests/test_a.py", "../pkg/a.py"),
        ("notes.py", "data.txt"),
        ("text", "pkg/a.py"),
    ];
    let (tree, parser) = linked_tree(&files, &links);
    let tree = Asked {
        tree,
        bytes: Mutex::new(Vec::new()),
    };

    let read = read(
        &tree,
        &parser,
        &MemoryProjects::new(),
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();
    let profile = profile_of(&read, &[]).unwrap();

    let held = |path: &str, of: &str| (path.to_owned(), at(of.as_bytes()));
    assert_eq!(
        read.bytes_of,
        [
            held("notes.py", "data.txt"),
            held("pkg/a.py", "pkg/a.py"),
            held("pkg/b.py", "pkg/b.py"),
            held("shared/a.py", "pkg/a.py"),
            held("shared/b.py", "pkg/b.py"),
            held("tests/test_a.py", "pkg/a.py"),
            held("use.py", "use.py"),
        ]
    );
    let said = |path: &str, text: &str| (path.to_owned(), parser.facts(text.as_bytes()));
    assert_eq!(
        read.files,
        [
            said("notes.py", "plain\n"),
            said("pkg/a.py", "import pkg.b\n"),
            said("pkg/b.py", "import pkg.a\n"),
            said("shared/a.py", "import pkg.b\n"),
            said("shared/b.py", "import pkg.a\n"),
            said("tests/test_a.py", "import pkg.b\n"),
            said("use.py", "import shared.a\n"),
        ]
    );
    assert_eq!(
        tree.bytes.into_inner().unwrap(),
        ["data.txt", "pkg/a.py", "pkg/b.py", "use.py"]
    );
    let counted = Files {
        source: 6,
        test: 1,
        through_links: 4,
    };
    assert_eq!(profile.files(), counted);
    let cycles: Vec<&[String]> = profile
        .cycles()
        .iter()
        .map(crate::profile::Cycle::files)
        .collect();
    assert_eq!(cycles, [["pkg/a.py", "pkg/b.py"]]);
    let imports = profile.imports();
    assert_eq!((imports.external(), imports.missing_statements()), (0, 0));
}

/// A nested tree at a path through a link is left out at that path, as a nested tree, and nothing under it is read.
///
/// Scenario: a tree holds `app.py`, the nested tree `vendor/lib`, and the link `mirror`, to the folder `vendor`.
///
/// Expected behavior:
/// - the nested trees left out are `mirror/lib` and `vendor/lib`;
/// - the one file of the codebase is `app.py`, and no link is left out.
#[test]
fn a_nested_tree_at_a_path_through_a_link_is_left_out_there() {
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"app.py"), "x = 1\n")
        .and_then(|tree| tree.with_nested(at(b"vendor/lib")))
        .and_then(|tree| tree.with_link(at(b"mirror"), "vendor"))
        .unwrap();

    let read = read(
        &tree,
        &MemoryParser::new(blank()),
        &MemoryProjects::new(),
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();

    assert_eq!(read.left_out.nested(), ["mirror/lib", "vendor/lib"]);
    let files: Vec<&str> = read.files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(files, ["app.py"]);
    assert_eq!(read.left_out.links(), []);
}

/// Returns the tree of the folder `d`, of 101 files, `d/f000.py` to `d/f100.py`, and of `links` links to it, `l000` onwards.
fn many_links(links: usize) -> MemoryTree {
    let mut tree = MemoryTree::new(Revision::Working);
    for file in 0..101 {
        let path = format!("d/f{file:03}.py");
        tree = tree.with_file(at(path.as_bytes()), "x = 1\n").unwrap();
    }
    for link in 0..links {
        let path = format!("l{link:03}");
        tree = tree.with_link(at(path.as_bytes()), "d").unwrap();
    }
    tree
}

/// The codebase as read says that the reading of its tree is cut at the bound exactly where a link is left out as past the bound, and the profile carries it.
///
/// Scenario: a tree lists 101 files in the folder `d` and links to that folder, each of which adds 101 paths: 99 links, which add 9,999 paths, within the bound of 10,000; and 100 links, the last of which, `l099`, would pass it.
///
/// Expected behavior:
/// - with 99 links, the reading is not cut, no link is left out, and 9,999 files stand at paths through links;
/// - with 100, the reading is cut at the bound, the one link left out is `l099`, as past the bound, and 9,999 files stand at paths through links still;
/// - the profile of the second says that the reading is cut at the bound, and that of the first that it is not.
#[test]
fn a_reading_past_the_bound_is_said_to_be_cut_at_the_bound() {
    let parser = MemoryParser::new(blank());
    let reading = |links: usize| {
        read(
            &many_links(links),
            &parser,
            &MemoryProjects::new(),
            Threads::ONE,
            NO_CACHE,
        )
        .unwrap()
    };

    let (within, past) = (reading(99), reading(100));

    assert!(!within.cut);
    assert_eq!(within.left_out.links(), []);
    assert_eq!(within.said(Vec::new()).through_links(), 9_999);
    assert!(past.cut);
    assert_eq!(
        past.left_out.links(),
        [("l099".to_owned(), NotThrough::Bound)]
    );
    assert_eq!(past.said(Vec::new()).through_links(), 9_999);
    let cut = |read| profile_of(read, &[]).unwrap().unread().cut_at_bound();
    assert_eq!((cut(&within), cut(&past)), (false, true));
}

/// Entries that are no tree's give no codebase: the reading is refused with the path that is listed twice, or beneath a path at which an entry stands.
///
/// Scenario: a listing gives `app.py` twice; and another gives the file `pkg` and, beneath it, `pkg/core.py`. Each is read.
///
/// Expected behavior:
/// - the first is refused as no tree's, with `app.py` as listed twice;
/// - the second is refused as no tree's, with `pkg/core.py` as listed beneath an entry.
#[test]
fn entries_that_are_no_tree_s_give_no_codebase() {
    let file = |path: &str| Entry {
        path: at(path.as_bytes()),
        stands: Stands::File,
    };
    let reading = |entries: Vec<Entry>| {
        read(
            &Listed(entries),
            &MemoryParser::new(blank()),
            &MemoryProjects::new(),
            Threads::ONE,
            NO_CACHE,
        )
    };

    let twice = reading(vec![file("app.py"), file("app.py")]);
    let beneath = reading(vec![file("pkg"), file("pkg/core.py")]);

    assert_eq!(
        twice,
        Err(NotRead::NotATree(NotATree::Twice(at(b"app.py"))))
    );
    assert_eq!(
        beneath,
        Err(NotRead::NotATree(NotATree::Beneath(at(b"pkg/core.py"))))
    );
}

/// Of entries that are no tree's, the path named is the first byte by byte, whatever the order of the paths as they are written, and a path that is listed twice and beneath an entry is named as listed twice.
///
/// Scenario: a listing gives the file `a\xff`, named by a byte that is no UTF-8, twice and then `a~` twice: byte by byte `a~` comes first, and as the tree writes a path, `a\xff` does. Another gives the file `pkg` and, beneath it, `pkg/core.py` twice. Each is read.
///
/// Expected behavior:
/// - the first is refused as no tree's, with `a~` as listed twice;
/// - the second is refused as no tree's, with `pkg/core.py` as listed twice.
#[test]
fn the_path_named_of_entries_that_are_no_tree_s_is_the_first_byte_by_byte() {
    let file = |path: &[u8]| Entry {
        path: at(path),
        stands: Stands::File,
    };
    let reading = |entries: Vec<Entry>| {
        read(
            &Listed(entries),
            &MemoryParser::new(blank()),
            &MemoryProjects::new(),
            Threads::ONE,
            NO_CACHE,
        )
    };

    let ordered = reading(vec![
        file(b"a\xff"),
        file(b"a\xff"),
        file(b"a~"),
        file(b"a~"),
    ]);
    let both = reading(vec![
        file(b"pkg"),
        file(b"pkg/core.py"),
        file(b"pkg/core.py"),
    ]);

    assert_eq!(ordered, Err(NotRead::NotATree(NotATree::Twice(at(b"a~")))));
    assert_eq!(
        both,
        Err(NotRead::NotATree(NotATree::Twice(at(b"pkg/core.py"))))
    );
}

/// A `pyproject.toml` at a path through a link founds no project and is not read: it is kept as passed over, with the path at which the tree lists the file whose bytes it holds, and the files under the link are of the project that their own path gives.
///
/// Scenario: a tree holds the project `lib`, of `lib/pyproject.toml`, which states nothing, with `lib/kit/__init__.py`, and `use.py`, which imports `vendor.kit`; and the links `vendor`, to the folder `lib`, `conf/pyproject.toml`, to `../lib/pyproject.toml`, and `old/pyproject.toml`, to `nowhere.toml`, which the tree does not hold. It is read with a reader that keeps what it is asked, and profiled with no root given, and then under the root `.`, given.
///
/// Expected behavior:
/// - the reader is asked of `lib` alone, and `lib` is the one project read;
/// - `conf/pyproject.toml` and `vendor/pyproject.toml` are each kept with `lib/pyproject.toml`, and `old/pyproject.toml` is left out as a link that leads to nothing, and is not kept so;
/// - the profile's files passed over are those two, each for standing at a path through a link, with `lib/pyproject.toml`;
/// - its list by project holds the top, with no file and the top for its inferred root, `conf/pyproject.toml`, with no root, `lib/pyproject.toml`, rooted at `lib`, inferred, and `vendor/pyproject.toml`, with no root, in that order;
/// - `vendor/kit/__init__.py` is of the top's project, named `vendor.kit` under the top: no statement names an external package;
/// - under a root given, no project is read: nothing is passed over, and the list by project is empty.
#[test]
fn a_pyproject_toml_at_a_path_through_a_link_founds_no_project_and_is_kept_as_passed_over() {
    let files = [
        ("lib/pyproject.toml", "[lib]\n"),
        ("lib/kit/__init__.py", "x = 1\n"),
        ("use.py", "import vendor.kit\n"),
    ];
    let links = [
        ("vendor", "lib"),
        ("conf/pyproject.toml", "../lib/pyproject.toml"),
        ("old/pyproject.toml", "nowhere.toml"),
    ];
    let (tree, parser) = linked_tree(&files, &links);
    let recording = Recording::of(MemoryProjects::new().with(b"[lib]\n", Reading::Nothing));

    let read = read(&tree, &parser, &recording, Threads::ONE, NO_CACHE).unwrap();
    let profile = profile_of(&read, &[]).unwrap();
    let given = profile_of(&read, &["."]).unwrap();

    let asked: Vec<String> = recording
        .asked
        .into_inner()
        .into_iter()
        .map(|(folder, _)| folder)
        .collect();
    assert_eq!(asked, ["lib"]);
    let folders: Vec<&str> = read
        .projects
        .iter()
        .map(|project| project.folder.as_str())
        .collect();
    assert_eq!(folders, ["lib"]);
    let listed = at(b"lib/pyproject.toml");
    assert_eq!(
        read.unfounded,
        [
            (at(b"conf/pyproject.toml"), listed.clone()),
            (at(b"vendor/pyproject.toml"), listed)
        ]
    );
    assert_eq!(
        read.left_out.links(),
        [("old/pyproject.toml".to_owned(), NotThrough::Nothing)]
    );
    let link = || Why::Link("lib/pyproject.toml".to_owned());
    let passed = |file: &str| Passed {
        file: file.to_owned(),
        why: link(),
    };
    assert_eq!(
        profile.roots().passed(),
        [
            passed("conf/pyproject.toml"),
            passed("vendor/pyproject.toml")
        ]
    );
    let inferred = |folder: &str| {
        vec![Root {
            folder: folder.to_owned(),
            source: Source::Inferred,
        }]
    };
    let entry = |file: Option<&str>, used: Vec<Root>, why: Option<Why>| Project {
        file: file.map(str::to_owned),
        used,
        dropped: Vec::new(),
        why,
    };
    assert_eq!(
        profile.roots().by_project(),
        [
            entry(None, inferred("."), None),
            entry(Some("conf/pyproject.toml"), Vec::new(), Some(link())),
            entry(Some("lib/pyproject.toml"), inferred("lib"), None),
            entry(Some("vendor/pyproject.toml"), Vec::new(), Some(link())),
        ]
    );
    assert_eq!(profile.imports().external(), 0);
    assert_eq!(given.roots().passed(), []);
    assert_eq!(given.roots().by_project(), []);
}
